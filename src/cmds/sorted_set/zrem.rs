use anyhow::Error;
use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Zrem {
    key: String,
    members: Vec<String>,
}

impl Zrem {
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {
        let args = frame.get_args();
        if args.len() < 3 {
            return Err(Error::msg("ERR wrong number of arguments for 'zrem' command"));
        }
        let key = args[1].to_string(); // 键
        let members = args[2..].iter().map(|arg| arg.to_string()).collect(); // 要移除的成员
        Ok(Zrem { key, members })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        let mut removed_count = 0;
        let mut now_empty = false;
        match db.records.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::SortedSet(set) => {
                        for member in &self.members {
                            if set.remove(member) {
                                removed_count += 1;
                            }
                        }
                        now_empty = set.is_empty();
                    }
                    Structure::Geo(geo) => {
                        // 命令兼容：ZREM 可用于删除 Geo 成员（与 Redis 行为一致）
                        for member in &self.members {
                            removed_count += geo.rem(member);
                        }
                        now_empty = geo.is_empty();
                    }
                    _ => {
                        let f = "WRONGTYPE Operation against a key holding the wrong kind of value";
                        return Ok(Frame::Error(f.to_string()));
                    }
                }
            }
            None => {}
        }
        // B19 对齐 redis：容器删空即删键（zset 与 geo 同语义）
        if now_empty {
            db.remove(&self.key);
        }
        Ok(Frame::Integer(removed_count as i64))
    }
}