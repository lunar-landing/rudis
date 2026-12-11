use anyhow::Error;
use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Append {
    key: String,
    val: String,
}

impl Append {

    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {

        let key = frame.get_arg(1);
        let val = frame.get_arg(2);

        if key.is_none() || val.is_none() {
            return Err(Error::msg("ERR wrong number of arguments for 'append' command"));
        }

        let key_str = key.unwrap().to_string(); // 键
        let val_str = val.unwrap().to_string(); // 值

        Ok(Append {
            key: key_str,
            val: val_str,
        })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        let empty_value = String::new(); 
        let existing_value = match db.get(&self.key) {
            Some(Structure::String(s)) => s,
            // 对齐 Redis：类型冲突统一 WRONGTYPE 类别（补 82 处统一时漏掉的本文件分支）
            Some(_) => return Ok(Frame::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string())),
            None => &empty_value,
        };
        let new_value = format!("{}{}", existing_value, self.val);
        let new_len = new_value.len() as i64; // 拼接后的字节长度（对齐 Redis 返回口径）
        db.insert(self.key, Structure::String(new_value));
        Ok(Frame::Integer(new_len))
    }
}