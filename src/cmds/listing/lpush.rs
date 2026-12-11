use anyhow::Error;
use crate::{store::db::{Db, Structure}, frame::Frame};

#[derive(Clone)]
pub struct Lpush {
    key: String,
    values: Vec<String>,
}

impl Lpush {
    
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {

        let args = frame.get_args();

        if args.len() < 3 {
            return Err(Error::msg("ERR wrong number of arguments for 'lpush' command"));
        }

        let key = args[1].to_string(); // 键
        let values: Vec<String> = args.iter().skip(2).map(|v| v.to_string()).collect(); // 值

        Ok(Lpush { key, values })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        match db.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::List(list) => {
                        for value in self.values.into_iter().rev() {
                            list.insert(0, value); // 向引用 mut 中添加数据
                        }
                        Ok(Frame::Integer(list.len() as i64))
                    },
                    _ => {
                        let f = "WRONGTYPE Operation against a key holding the wrong kind of value";
                        Ok(Frame::Error(f.to_string()))
                    }
                }
            },
            None => {
                let mut list = Vec::new(); 
                for value in self.values.into_iter().rev() {
                    list.insert(0, value); // 倒序遍历
                }
                db.insert(self.key.clone(), Structure::List(list.clone()));
                Ok(Frame::Integer(list.len() as i64))
            }
        }
    }

    /// 获取键名
    pub fn key(&self) -> &str {
        &self.key
    }

    /// 获取值列表
    pub fn values(&self) -> &[String] {
        &self.values
    }
}