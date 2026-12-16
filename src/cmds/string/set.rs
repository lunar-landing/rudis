use anyhow::Error;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Set {
    pub key: String,
    pub val: String,
    pub ttl: Option<u64>,
    pub nx: bool,
    pub xx: bool,
}

impl Set {

    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error>{

        let key = frame.get_arg(1);
        let val = frame.get_arg(2);

        if key.is_none() {
            return Err(Error::msg("ERR wrong number of arguments for 'set' command"));
        }

        if val.is_none() {
            return Err(Error::msg("ERR wrong number of arguments for 'set' command"));
        }

        let fianl_key = key.unwrap().to_string(); // 键
        let final_val = val.unwrap().to_string(); // 值

        let args = frame.get_args();

        let now_ms = SystemTime::now().duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0);
        // 检测 EX 和 PX 是否存在
        let mut ttl: Option<u64> = None; // 默认 ttl 为 0
        let mut nx = false;
        let mut xx = false;
        for (idx, item) in args.iter().enumerate() {
            if idx > 2 { // 从第三个参数开始检查，因为前两个是 key 和 val
                match item.as_str() {
                    "EX" | "PX" => {
                        if let Some(ttl_value) = args.get(idx + 1) {
                            let v = ttl_value.parse::<u64>()?;
                            if v == 0 {
                                // 对齐 Redis：0 秒/毫秒过期视为调用方错误，拒绝写入
                                return Err(Error::msg("ERR invalid expire time in set"));
                            }
                            ttl = match item.as_str() {
                                "EX" => Some(v * 1000), // EX 秒
                                "PX" => Some(v),        // PX 毫秒
                                _ => None,
                            };
                            break; // 找到 ttl 后退出循环
                        }
                    },
                    "EXAT" | "PXAT" => {
                        if let Some(ttl_value) = args.get(idx + 1) {
                            ttl = match item.as_str() {
                                "EXAT" => Some(ttl_value.parse::<u64>()?.saturating_mul(1000).saturating_sub(now_ms)), // 绝对秒→剩余毫秒
                                "PXAT" => Some(ttl_value.parse::<u64>()?.saturating_sub(now_ms)), // 绝对毫秒→剩余毫秒
                                _ => None,
                            };
                            break; // 找到 ttl 后退出循环
                        }
                    },
                    "NX" => { nx = true; },
                    "XX" => { xx = true; },
                    _ => continue,
                }
            }
        }

        if nx && xx {
            return Err(Error::msg("ERR syntax error"));
        }

        Ok(Set {
            key: fianl_key,
            val: final_val,
            ttl: ttl,
            nx,
            xx,
        })
    }

    pub fn new(key: String, val: String, ttl: Option<u64>) -> Self {
        Set { key, val, ttl, nx: false, xx: false }
    }

    pub fn apply(self,db: &mut Db) -> Result<Frame, Error> {
        // NX/XX 语义（对齐 Redis）：NX=仅键不存在时写入，XX=仅键存在时写入，
        // 条件不满足回 nil bulk（$-1）且不写入
        let exists = db.get(&self.key).is_some();
        if (self.nx && exists) || (self.xx && !exists) {
            return Ok(Frame::Null);
        }
        db.insert(self.key.clone(), Structure::String(self.val));
        db.clear_expire(&self.key); // SET 整体覆盖清除旧 TTL（对齐 Redis）
        if let Some(ttl) = self.ttl {
            db.expire(self.key.clone(), ttl);
        }
        Ok(Frame::Ok)
    }
}