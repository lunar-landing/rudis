use anyhow::Error;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{store::db::Db, frame::Frame};

pub struct ExpireAt {
    key: String,
    timestamp: i64,
}

impl ExpireAt {

    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {
        let args = frame.get_args();

        if args.len() < 3 {
            return Err(Error::msg("ERR wrong number of arguments for 'expireat' command"));
        }

        let key = args[1].to_string();
        let timestamp = match args[2].parse::<i64>() {
            Ok(val) => val,
            Err(_) => {
                return Err(Error::msg("ERR value is not an integer or out of range"));
            }
        };
        Ok(ExpireAt { key, timestamp })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        // 对齐 Redis：键不存在回 :0；时间戳<=现在 立即删键回 :1；否则登记并回 :1
        let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards").as_secs() as i64;
        if db.get(&self.key).is_none() {
            return Ok(Frame::Integer(0));
        }
        if self.timestamp <= now {
            db.remove(&self.key);
            return Ok(Frame::Integer(1));
        }
        db.expire(self.key.clone(), ((self.timestamp - now) as u64) * 1000);
        Ok(Frame::Integer(1))
    }
}