use anyhow::Error;
use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Lpop {
    key: String,
}

impl Lpop {
    
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {

        let args = frame.get_args();

        if args.len() != 2 {
            return Err(Error::msg("ERR wrong number of arguments for 'lpop' command"));
        }

        let key = args[1].to_string(); // 键
        
        Ok(Lpop { key })
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        let mut popped = None;
        let mut now_empty = false;
        match db.get_mut(&self.key) {
            Some(structure) => {
                match structure {
                    Structure::List(list) => {
                        if !list.is_empty() {
                            popped = Some(list.remove(0));
                            now_empty = list.is_empty();
                        }
                    },
                    _ => {
                        let f = "WRONGTYPE Operation against a key holding the wrong kind of value";
                        return Ok(Frame::Error(f.to_string()));
                    }
                }
            },
            None => {}
        }
        // B19 对齐 redis：列表弹空后键消亡
        if now_empty {
            db.remove(&self.key);
        }
        match popped {
            Some(v) => Ok(Frame::BulkString(v)),
            None => Ok(Frame::Null),
        }
    }
}