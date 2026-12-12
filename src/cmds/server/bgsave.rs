use std::sync::Arc;

use anyhow::Error;
use tokio::sync::oneshot;
use crate::{args::Args, store::db::DatabaseMessage, store::db_manager::DatabaseManager, frame::Frame, persistence::rdb_file::RdbFile};

pub struct Bgsave {}

impl Bgsave {

    pub fn parse_from_frame(_frame: Frame) -> Result<Self, Error> {
        Ok(Bgsave { })
    }

    pub async fn apply(self, db_manager: Arc<DatabaseManager>, args: Arc<Args>) -> Result<Frame, Error> {
        let rdb_file_path = args.dbfilename.clone();
        let mut rdb_file = RdbFile::new(rdb_file_path);
        let senders = db_manager.get_senders();
        let mut changes = 0;
        for (index, target_sender) in senders.iter().enumerate() {
            let (sender, receiver) = oneshot::channel();
            match target_sender.send(DatabaseMessage::Snapshot(sender)).await {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("Failed to write to socket; err = {:?}", e);
                }
            };
            match receiver.await {
                Ok(snapshot) => {
                    rdb_file.set_database(index, snapshot);
                },
                Err(_) => {}
            };

            let (tx, rx) = oneshot::channel();
            if target_sender.send(DatabaseMessage::Changes(tx)).await.is_ok() {
                if let Ok(count) = rx.await {
                    changes += count;
                }
            }
        }
        rdb_file.last_save_changes = changes;
        let _ = rdb_file.save();
        // 对齐 Redis：BGSAVE 成功回状态文案（server.c bgSaveCommand → addReplyStatus）
        Ok(Frame::SimpleString("Background saving started".to_string()))
    }
}