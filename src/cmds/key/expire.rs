use anyhow::Error;

use crate::{store::db::Db, frame::Frame};

pub struct Expire {
    key: String,
    ttl: i64
}

impl Expire {

    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {

        let args = frame.get_args(); 

        if args.len() < 3 {
            return Err(Error::msg("ERR wrong number of arguments for 'expire' command"));
        }

        let key = args[1].to_string();

        let ttl = match args[2].parse::<i64>() {
            Ok(val) => val * 1000, // 秒 -> 毫秒（负值合法，语义=立即过期）
            Err(_) => {
                return Err(Error::msg("ERR value is not an integer or out of range"));
            }
        };

        Ok(Expire { 
            key: key, 
            ttl: ttl 
        })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        // 对齐 Redis：键不存在回 :0；ttl<=0 立即删键回 :1；否则登记并回 :1
        if db.get(&self.key).is_none() {
            return Ok(Frame::Integer(0));
        }
        if self.ttl <= 0 {
            db.remove(&self.key);
            return Ok(Frame::Integer(1));
        }
        db.expire(self.key.clone(), self.ttl as u64);
        Ok(Frame::Integer(1))
    }
}