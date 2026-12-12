use std::collections::HashMap;

use anyhow::Error;
use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Hset {
    key: String,
    field_values: Vec<(String, String)>,
}

impl Hset {

    /**
     * 解析命令帧：HSET key field value [field value ...]
     * （Redis 4.0+ 可变参数，返回新建字段个数）
     *
     * @param frame 命令帧
     */
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {

        let key = frame.get_arg(1);

        if key.is_none() {
            return Err(Error::msg("ERR wrong number of arguments for 'hset' command"));
        }

        let pairs = frame.get_args_from_index(2);
        if pairs.is_empty() || pairs.len() % 2 != 0 {
            return Err(Error::msg("ERR wrong number of arguments for 'hset' command"));
        }

        let mut field_values = Vec::with_capacity(pairs.len() / 2);
        let mut i = 0;
        while i < pairs.len() {
            field_values.push((pairs[i].clone(), pairs[i + 1].clone()));
            i += 2;
        }

        Ok(Hset {
            key: key.unwrap().to_string(),
            field_values,
        })
    }

    /**
     * 执行命令逻辑：逐对写入，统计新建（非覆盖）字段个数
     *
     * @param db 数据库
     */
    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        match db.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::Hash(hash) => {
                        let mut new_fields: usize = 0;
                        for (field, value) in &self.field_values {
                            if !hash.contains_key(field) {
                                new_fields += 1;
                            }
                            hash.insert(field.clone(), value.clone());
                        }
                        Ok(Frame::Integer(new_fields as i64))
                    },
                    _ => {
                        let f = "WRONGTYPE Operation against a key holding the wrong kind of value";
                        Ok(Frame::Error(f.to_string()))
                    }
                }
            },
            None => {
                let mut hash = HashMap::new();
                for (field, value) in &self.field_values {
                    hash.insert(field.clone(), value.clone());
                }
                let created = hash.len() as i64;
                db.insert(self.key, Structure::Hash(hash));
                Ok(Frame::Integer(created))
            }
        }
    }
}
