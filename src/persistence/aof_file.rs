use std::{fs, path::PathBuf, time::Duration};

use anyhow::Result;
use tokio::{fs::OpenOptions, io::AsyncWriteExt, sync::mpsc::{self, Receiver, Sender}, time::{interval, Interval}};

use crate::frame::Frame;

#[derive(Debug, Clone)]
pub enum SyncStrategy {
    Always,
    EverySec,
    No,
}

impl SyncStrategy {
    pub fn from_str(strategy: &str) -> Self {
        match strategy {
            "always" => SyncStrategy::Always,
            "everysec" => SyncStrategy::EverySec,
            "no" => SyncStrategy::No,
            _ => SyncStrategy::Always, // 默认为 always
        }
    }
}

pub struct AofFile {
    sender: Sender<(usize, Frame)>,
    file_path: PathBuf
}

impl AofFile {
    
    /// 创建 AOF 处理实例
    pub fn new(file_path: PathBuf, sync_strategy: SyncStrategy) -> Self {
        let (sender, receiver) = mpsc::channel(1024);
        let aof_file = AofFile {
            sender,
            file_path: file_path.clone()
        };
        tokio::spawn(Self::persist_loop(file_path, receiver, sync_strategy));
        aof_file
    }

    /// 获取 AOF 发送通道
    pub fn get_sender(&self) -> Sender<(usize, Frame)> {
        self.sender.clone()
    }

    pub async fn read_all_frames(&self) -> Result<Vec<Frame>> {
        if !self.file_path.exists() {
            return Ok(Vec::new());
        }

        let content = tokio::fs::read(&self.file_path).await?;
        let mut frames = Vec::new();
        let mut start = 0;
        let separator = b"\r\n\r\n";

        // 遍历内容查找分隔符
        while let Some(pos) =&content[start..].windows(separator.len()).position(|window| window == separator) {
            let end = start + pos;
            let frame_data = &content[start..end + separator.len() / 2];
            if !frame_data.is_empty() {
                if let Ok(frame) = Frame::parse_from_bytes(frame_data) {
                    frames.push(frame);
                }
            }
            // 跳过分隔符（4字节）
            start = end + separator.len();
        }
        Ok(frames)
    }
    
    /// 扫描 AOF 文件中最后一个 SELECT 帧的库索引
    ///
    /// actor 内存状态会随进程重置，但文件里已写的历史 SELECT 不会，
    /// 两者失同步会导致后续写命令在切换回某库时漏写 SELECT 帧，
    /// replay 时数据错落库。
    async fn scan_last_db_index(file_path: &PathBuf) -> usize {
        let content = match tokio::fs::read(file_path).await {
            Ok(c) => c,
            Err(_) => return 0,                    // 文件不存在/读失败 → 新实例，默认 0 号库
        };
        let separator = b"\r\n\r\n";               // 与 read_all_frames 相同的帧分隔符
        let mut last_index = 0;
        let mut start = 0usize;
        while start < content.len() {
            let pos = match content[start..].windows(separator.len()).position(|w| w == separator) {
                Some(p) => p,
                None => break,
            };
            let end = start + pos;
            let frame_data = &content[start..end + separator.len() / 2];
            if let Ok(frame) = Frame::parse_from_bytes(frame_data) {
                if frame.get_arg(0).map(|s| s.to_uppercase() == "SELECT").unwrap_or(false) {
                    if let Some(idx) = frame.get_arg(1).and_then(|s| s.parse::<usize>().ok()) {
                        last_index = idx;          // 不断覆盖 → 循环结束即"最后一个 SELECT"
                    }
                }
            }
            start = end + separator.len();
        }
        last_index
    }

    /// 后台 AOF 写入任务
    pub async fn persist_loop(file_path: PathBuf, mut receiver: Receiver<(usize, Frame)>, sync_strategy: SyncStrategy) {

        // 确保目录存在
        if let Some(parent) = file_path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                log::error!("Failed to create AOF directory: {}", e);
                return;  // 目录创建失败时退出任务
            }
        }

        let mut open_options = OpenOptions::new();
        open_options.create(true);
        open_options.append(true);

        // 确保文件存在
        let mut file = match open_options.open(&file_path).await {
            Ok(file) => file,
            Err(e) => {
                log::error!("Failed to open AOF file: {}", e);
                return;  // 文件打开失败时退出任务
            }
        };

        // 跟踪数据库索引：启动时扫描文件里最后一条 SELECT 帧，
        // 使写入方的记忆与文件已写内容对齐，避免重启后漏补 SELECT 帧导致重放串库
        let mut current_db_index = Self::scan_last_db_index(&file_path).await;
        
        // 为 everysec 策略创建定时器
        let mut interval_timer: Option<Interval> = match sync_strategy {
            SyncStrategy::EverySec => {
                let mut interval = interval(Duration::from_secs(1));
                interval.tick().await; // 消耗第一次 tick
                Some(interval)
            },
            _ => None,
        };
        
        // 用于跟踪是否需要 flush
        let mut need_flush = false;
        
        loop {
            // 对于 everysec 策略，我们既要处理消息也要处理定时器
            if let SyncStrategy::EverySec = sync_strategy {
                tokio::select! {
                    // 处理接收的消息
                    msg = receiver.recv() => {
                        if let Some((idx, frame)) = msg {
                            if let Err(e) = Self::write_frame(&mut file, &mut current_db_index, idx, &frame, &mut need_flush).await {
                                log::error!("Failed to write command to AOF file: {}", e);
                                continue;
                            }
                        } else {
                            // 通道关闭，退出循环
                            break;
                        }
                    },
                    // 处理定时 flush
                    _ = interval_timer.as_mut().unwrap().tick() => {
                        if need_flush {
                            if let Err(e) = file.flush().await {
                                log::error!("Failed to flush AOF file: {}", e);
                            } else {
                                need_flush = false;
                            }
                        }
                    }
                }
            } else {
                // 对于 always 和 no 策略，只需要处理消息
                if let Some((idx, frame)) = receiver.recv().await {
                    if let Err(e) = Self::write_frame(&mut file, &mut current_db_index, idx, &frame, &mut need_flush).await {
                        log::error!("Failed to write command to AOF file: {}", e);
                        continue;
                    }
                    
                    // 根据策略决定是否 flush
                    match sync_strategy {
                        SyncStrategy::Always => {
                            if let Err(e) = file.flush().await {
                                log::error!("Failed to flush AOF file: {}", e);
                            }
                        },
                        SyncStrategy::EverySec => unreachable!(), 
                        SyncStrategy::No => {},
                    }
                } else {
                    // 通道关闭，退出循环
                    break;
                }
            }
        }
    }
    
    /// 写入帧数据的辅助函数
    ///
    /// 将"SELECT 切换帧(如需) + 命令帧 + 分隔符"拼进同一缓冲后单次 write_all：
    /// 几 KB 内的单次写入对进程强杀是原子的——要么整块在盘上，要么整块不在，
    /// 崩溃（kill -9）不会在文件尾部留下写了一半的帧。
    async fn write_frame(
        file: &mut tokio::fs::File,
        current_db_index: &mut usize,
        idx: usize,
        frame: &Frame,
        need_flush: &mut bool,
    ) -> Result<()> {
        let mut buf: Vec<u8> = Vec::new();

        if idx != *current_db_index {
            let select_frame = Frame::Array(vec![
                Frame::BulkString("SELECT".to_string()),
                Frame::BulkString(idx.to_string()),
            ]);

            buf.extend_from_slice(&select_frame.as_bytes());
            buf.extend_from_slice(b"\r\n");

            *current_db_index = idx;
            *need_flush = true;
        }

        buf.extend_from_slice(&frame.as_bytes());
        buf.extend_from_slice(b"\r\n");
        *need_flush = true;

        file.write_all(&buf).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 原子单写单元测试：切换库时写出 SELECT 帧 + 命令帧的完整序列；
    /// 同库连续写入时不再重复 SELECT 帧
    #[tokio::test]
    async fn write_frame_emits_exact_bytes() {
        let path = std::env::temp_dir().join(format!("rudis-wf-test-{}.aof", std::process::id()));
        let _ = std::fs::remove_file(&path);

        // 场景1：切换库（0 → 5）
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .open(&path)
            .await
            .unwrap();
        let mut current_db_index = 0usize;
        let mut need_flush = false;

        let set_frame = Frame::Array(vec![
            Frame::BulkString("SET".to_string()),
            Frame::BulkString("k".to_string()),
            Frame::BulkString("v".to_string()),
        ]);
        AofFile::write_frame(&mut file, &mut current_db_index, 5, &set_frame, &mut need_flush)
            .await
            .unwrap();
        file.flush().await.unwrap();
        drop(file);

        let select_frame = Frame::Array(vec![
            Frame::BulkString("SELECT".to_string()),
            Frame::BulkString("5".to_string()),
        ]);
        let mut expected = select_frame.as_bytes().to_vec();
        expected.extend_from_slice(b"\r\n");
        expected.extend_from_slice(&set_frame.as_bytes());
        expected.extend_from_slice(b"\r\n");

        let actual = std::fs::read(&path).unwrap();
        assert_eq!(actual, expected, "切换库时应写出 SELECT 帧 + 命令帧的完整序列");
        assert_eq!(current_db_index, 5);
        assert!(need_flush);

        // 场景2：同库（5）连续写入，不应再写 SELECT 帧
        let mut file = tokio::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .await
            .unwrap();
        let del_frame = Frame::Array(vec![
            Frame::BulkString("DEL".to_string()),
            Frame::BulkString("k".to_string()),
        ]);
        let mut need_flush2 = false;
        let expected_before = std::fs::read(&path).unwrap();
        AofFile::write_frame(&mut file, &mut current_db_index, 5, &del_frame, &mut need_flush2)
            .await
            .unwrap();
        file.flush().await.unwrap();
        drop(file);

        let mut expected_after = expected_before.clone();
        expected_after.extend_from_slice(&del_frame.as_bytes());
        expected_after.extend_from_slice(b"\r\n");

        let actual2 = std::fs::read(&path).unwrap();
        assert_eq!(actual2, expected_after, "同库写入不应再写 SELECT 帧");
        assert!(need_flush2);

        let _ = std::fs::remove_file(&path);
    }
}