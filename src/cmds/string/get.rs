use anyhow::Error;

use crate::{store::db::{Db, Structure}, frame::Frame};

pub struct Get {
    pub key: String,
}

impl Get {

    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {

        let key = frame.get_arg(1);
        if key.is_none() {
            return Err(Error::msg("ERR wrong number of arguments for 'get' command"));
        }

        let fianl_key = key.unwrap().to_string();
        
        Ok(Get { 
            key: fianl_key 
        })
    }

    pub fn new(key: String) -> Self {
        Get { key }
    }

    pub fn apply(self, db: &mut Db) -> Result<Frame, Error> {
        let result_structure = db.get(&self.key);
        match result_structure {
            Some(structure) => {
                match structure {
                    Structure::String(value) => {
                        Ok(Frame::BulkString(value.to_string()))
                    },
                    _ => {
                        Ok(Frame::Error("WRONGTYPE Operation against a key holding the wrong kind of value".to_string()))
                    }
                }
            },
            None => {
                Ok(Frame::Null)
            }
        }
    }
}