use anyhow::Error;
use crate::{store::db::Db, frame::Frame};

pub struct Rename {
    old_key: String,
    new_key: String,
}

impl Rename {

    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {

        let old_key = frame.get_arg(1);
        let new_key = frame.get_arg(2);

        if old_key.is_none() || new_key.is_none() {
            return Err(Error::msg("ERR wrong number of arguments for 'rename' command"));
        }

        let old_key_str = old_key.unwrap().to_string(); // 旧键
        let new_key_str = new_key.unwrap().to_string(); // 新键

        Ok(Rename {
            old_key: old_key_str,
            new_key: new_key_str,
        })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {

        if !db.exists(&self.old_key) {
            return Err(Error::msg("ERR no such key"));
        }

        // B18 对齐 redis renameGenericCommand：TTL 随键整体搬家
        // ① 先摘下旧键的过期登记（db.remove 内部会清 expire_records，必须先取）
        let old_expire = db.expire_records.remove(&self.old_key);
        // ② 目标键被整体替换：旧过期登记清除（源无 TTL 时，新键不得残留旧 TTL）
        db.clear_expire(&self.new_key);

        if let Some(value) = db.remove(&self.old_key) {
            db.insert(self.new_key.clone(), value);
        }

        // ③ 旧键的过期时间挂到新键名下（同键 RENAME 亦由此保持 TTL 不变）
        if let Some(expire_time) = old_expire {
            db.expire_records.insert(self.new_key.clone(), expire_time);
        }

        Ok(Frame::Ok)
    }
}