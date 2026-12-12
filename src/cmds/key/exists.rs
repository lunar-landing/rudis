use anyhow::Error;
use crate::{store::db::Db, frame::Frame};

pub struct Exists {
    pub keys: Vec<String>,
}

impl Exists {

    /**
     * 解析命令帧：EXISTS key [key ...]（可变参数，对齐 Redis：返回存在的键个数）
     *
     * @param frame 命令帧
     */
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {
        let keys = frame.get_args_from_index(1);
        if keys.is_empty() {
            return Err(Error::msg("ERR wrong number of arguments for 'exists' command"));
        }
        Ok(Exists { keys })
    }

    pub fn new(keys: Vec<String>) -> Self {
        Exists { keys }
    }

    /**
     * 执行命令逻辑：逐个统计存在的键个数
     *
     * @param db 数据库
     */
    pub fn apply(self, db: &Db) -> Result<Frame, Error> {
        let counter = self.keys.iter().filter(|k| db.exists(k)).count();
        Ok(Frame::Integer(counter as i64))
    }
}
