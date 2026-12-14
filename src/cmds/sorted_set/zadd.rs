use anyhow::Error;

use crate::{store::db::{Db, Structure}, frame::Frame};
use crate::store::sorted_set::SortedSet;

pub struct Zadd {
    key: String,
    nx: bool,   // 仅新增：成员已存在则跳过（对齐 Redis NX）
    xx: bool,   // 仅更新：成员不存在则跳过（对齐 Redis XX）
    ch: bool,   // 返回值统计新增+修改（对齐 Redis CH）
    incr: bool, // INCR 模式：分数为增量，回 bulk 新分数（对齐 Redis INCR）
    members: Vec<(f64, String)>, // 成员及其分数
}

impl Zadd {
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {
        let args = frame.get_args();
        if args.len() < 4 {
            return Err(Error::msg("ERR wrong number of arguments for 'zadd' command"));
        }

        let key = args[1].to_string(); // 键

        // 对齐 Redis 5 zaddGenericCommand：先扫选项段（大小写不敏感），
        // 遇到第一个非选项参数即认为进入 score-member 对；GT/LT 为 Redis 6.2+ 不实现
        let mut nx = false;
        let mut xx = false;
        let mut ch = false;
        let mut incr = false;
        let mut scoreidx = 2;
        while scoreidx < args.len() {
            match args[scoreidx].to_uppercase().as_str() {
                "NX" => nx = true,
                "XX" => xx = true,
                "CH" => ch = true,
                "INCR" => incr = true,
                _ => break,
            }
            scoreidx += 1;
        }

        let elements = args.len() - scoreidx;
        if elements == 0 || elements % 2 != 0 {
            return Err(Error::msg("ERR syntax error"));
        }

        // 对齐 Redis：NX 与 XX 互斥
        if nx && xx {
            return Err(Error::msg(
                "ERR XX and NX options at the same time are not compatible",
            ));
        }

        // 对齐 Redis：INCR 只支持单个 increment-score 对
        if incr && elements > 2 {
            return Err(Error::msg(
                "ERR INCR option supports a single increment-element pair",
            ));
        }

        let mut members = Vec::new();
        for chunk in args[scoreidx..].chunks(2) {
            if chunk.len() != 2 {
                return Err(Error::msg("ERR wrong number of arguments for 'zadd' command"));
            }
            let score = chunk[0].parse::<f64>().map_err(|_| Error::msg("ERR value is not a valid float"))?;
            // B15: nan 与任何值比较均为 false（IEEE754 无序性），入表即毒化跳表——
            // 投毒后任意一笔插入实测触发 DB actor 死亡（-RecvError(())）。
            // redis 对 score 同样拒绝 nan（同文案）；±inf 是合法分数且实测安全，保留。
            if score.is_nan() {
                return Err(Error::msg("ERR value is not a valid float"));
            }
            let member = chunk[1].to_string();
            members.push((score, member));
        }

        Ok(Zadd {
            key,
            nx,
            xx,
            ch,
            incr,
            members,
        })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        // INCR 模式走专用路径：分数为增量、回复为 bulk 新分数
        if self.incr {
            return self.apply_incr(db);
        }

        let mut added_count: i64 = 0;   // 新增成员数（默认口径）
        let mut updated_count: i64 = 0; // 分数被修改的成员数（CH 口径追加）

        match db.records.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::SortedSet(set) => {
                        for (score, member) in self.members {
                            let old_score = set.get_score(&member);
                            let exists = old_score.is_some();
                            if self.nx && exists {
                                continue; // NX：成员已存在，跳过不写
                            }
                            if self.xx && !exists {
                                continue; // XX：成员不存在，跳过
                            }
                            let is_new = !exists;
                            // 对齐 Redis：分数相同不算「被修改」，不进 CH 计数
                            let score_changed = match old_score {
                                Some(old) => old != score,
                                None => false,
                            };
                            set.add(member, score);
                            if is_new {
                                added_count += 1;
                            }
                            if score_changed {
                                updated_count += 1;
                            }
                        }
                    },
                    _ => {
                        let f = "WRONGTYPE Operation against a key holding the wrong kind of value";
                        return Ok(Frame::Error(f.to_string()));
                    }
                }
            },
            None => {
                // 键不存在 + XX：无成员可更新，直接回 :0
                if self.xx {
                    return Ok(Frame::Integer(0));
                }
                let mut set = SortedSet::new();
                for (score, member) in self.members {
                    set.add(member, score);
                    added_count += 1;
                }
                db.records.insert(self.key, Structure::SortedSet(set));
            }
        }

        // 对齐 Redis：默认回新增数，CH 回新增+修改数
        let count = if self.ch { added_count + updated_count } else { added_count };
        Ok(Frame::Integer(count))
    }

    /// INCR 模式：分数为增量，做加法后回 bulk 新分数。
    /// NX+成员已存在 / XX+成员不存在 → null bulk（对齐 Redis）。
    fn apply_incr(self, db: &mut Db) -> Result<Frame, Error> {
        let (increment, member) = self.members[0].clone();

        match db.records.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::SortedSet(set) => {
                        match set.get_score(&member) {
                            Some(old_score) => {
                                if self.nx {
                                    return Ok(Frame::Null);
                                }
                                let new_score = old_score + increment;
                                set.add(member, new_score);
                                Ok(Frame::BulkString(new_score.to_string()))
                            },
                            None => {
                                if self.xx {
                                    return Ok(Frame::Null);
                                }
                                set.add(member, increment);
                                Ok(Frame::BulkString(increment.to_string()))
                            }
                        }
                    },
                    _ => {
                        let f = "WRONGTYPE Operation against a key holding the wrong kind of value";
                        Ok(Frame::Error(f.to_string()))
                    }
                }
            },
            None => {
                if self.xx {
                    return Ok(Frame::Null);
                }
                let mut set = SortedSet::new();
                set.add(member, increment);
                db.records.insert(self.key, Structure::SortedSet(set));
                Ok(Frame::BulkString(increment.to_string()))
            }
        }
    }
}
