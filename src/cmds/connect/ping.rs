use anyhow::Error;

use crate::frame::Frame;

pub struct Ping {
    message: Option<String>,
}

impl Ping {

    /**
     * 解析命令帧：PING [message]
     * （无参回 +PONG；带消息时原样回显 bulk，对齐 Redis 两态语义）
     *
     * @param frame 命令帧
     */
    pub fn parse_from_frame(frame: Frame) -> Result<Self, Error> {
        if frame.get_arg(2).is_some() {
            return Err(Error::msg("ERR wrong number of arguments for 'ping' command"));
        }
        Ok(Ping { message: frame.get_arg(1) })
    }

    pub fn apply(self) -> Result<Frame, Error> {
        match self.message {
            Some(msg) => Ok(Frame::BulkString(msg)),
            None => Ok(Frame::SimpleString("PONG".to_string())),
        }
    }
}
