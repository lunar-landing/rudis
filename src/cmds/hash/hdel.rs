use anyhow::Error;
use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Hdel {
    key: String,
    fields: Vec<String>,
}

impl Hdel {

    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {
        let args = frame.get_args();

        if args.len() < 3 {
            return Err(Error::msg("ERR wrong number of arguments for 'hdel' command"));
        }

        let key = args[1].to_string();
        let fields = args[2..].iter().map(|arg| arg.to_string()).collect();

        Ok(Hdel {
            key,
            fields,
        })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        let mut deleted_count = 0;
        let mut now_empty = false;
        match db.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::Hash(hash) => {
                        for field in &self.fields {
                            if hash.remove(field).is_some() {
                                deleted_count += 1;
                            }
                        }
                        now_empty = hash.is_empty();
                    },
                    _ => {
                        let f = "WRONGTYPE Operation against a key holding the wrong kind of value";
                        return Ok(Frame::Error(f.to_string()));
                    }
                }
            },
            None => {}
        }
        // B19 对齐 redis：容器删空即删键（db.remove 会顺带清过期登记）
        if now_empty {
            db.remove(&self.key);
        }
        Ok(Frame::Integer(deleted_count as i64))
    }
}