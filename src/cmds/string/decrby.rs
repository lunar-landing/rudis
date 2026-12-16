use anyhow::Error;
use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Decrby {
    key: String,
    decrement: i64,
}

impl Decrby {
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {
        let args = frame.get_args();
        if args.len() != 3 {
            return Err(Error::msg("ERR wrong number of arguments for 'decrby' command"));
        }
        let key = args[1].to_string(); // 键
        let decrement = args[2].parse::<i64>().map_err(|_| {
            Error::msg("ERR value is not an integer or out of range")
        })?;
        Ok(Decrby { key, decrement })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        match db.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::String(str) => {
                        match str.parse::<i64>() {
                            Ok(num) => {
                                // 对齐 Redis：i64 边界报错并保留原值
                                let new_value = num.checked_sub(self.decrement).ok_or_else(|| {
                                    Error::msg("ERR increment or decrement would overflow")
                                })?;
                                *str = new_value.to_string();
                                Ok(Frame::Integer(new_value))
                            },
                            Err(_) => {
                                let f = "ERR value is not an integer or out of range";
                                Ok(Frame::Error(f.to_string()))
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
                // 对齐 Redis：i64 边界报错（decrement = i64::MIN 时取负本身也溢出）
                let new_value = 0i64.checked_sub(self.decrement).ok_or_else(|| {
                    Error::msg("ERR increment or decrement would overflow")
                })?;
                db.insert(self.key.clone(), Structure::String(new_value.to_string()));
                Ok(Frame::Integer(new_value))
            }
        }
    }
}