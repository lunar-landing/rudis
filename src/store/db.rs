use std::{
    collections::{HashMap, HashSet}, sync::{atomic::{AtomicU64, Ordering}}
};

use anyhow::Error;
use bincode::{Decode, Encode};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::{
    mpsc::{channel, Receiver, Sender},
    oneshot,
};

use crate::{command::Command, frame::Frame, tools::pattern};
use crate::store::hyperloglog::HyperLogLog;
use crate::store::sorted_set::SortedSet;
use crate::store::geo::Geo;

// 数据库快照数据结构
#[derive(Clone, Encode, Decode)]
pub struct DatabaseSnapshot {
    pub expire_records: HashMap<String, SystemTime>,
    pub records: HashMap<String, Structure>,
}

/**
 * 消息
 *
 * @param sender 发送者
 * @param command 命令
 */
pub enum DatabaseMessage {
    Changes(oneshot::Sender<u64>),
    Command { sender: oneshot::Sender<Frame>, command: Command},
    Snapshot(oneshot::Sender<DatabaseSnapshot>),
    Restore(DatabaseSnapshot),
    CleanExpired, 
    ResetChanges,
}

impl Default for DatabaseSnapshot {
    fn default() -> Self {
        Self {
            expire_records: HashMap::with_capacity(100000),
            records: HashMap::with_capacity(100000),
        }
    }
}



#[derive(Clone, Encode, Decode)]
pub enum Structure {
    String(String),
    Hash(HashMap<String, String>),
    SortedSet(SortedSet),
    VectorCollection(Vector),
    Set(HashSet<String>),
    List(Vec<String>),
    Json(String),  // 使用字符串存储JSON数据
    HyperLogLog(HyperLogLog),
    Geo(Geo),
}

#[derive(Clone, Encode, Decode)]
pub struct Vector {
    pub dimension: usize,
    pub vectors: HashMap<String, Vec<f32>>,
    pub norms: HashMap<String, f32>,
}

/**
 * 数据库
 * 
 * @param receiver
 * @param sender
 * @param expire_records
 * @param records
 * @param modify_count
 */
pub struct Db {
    receiver: Receiver<DatabaseMessage>,
    pub sender: Sender<DatabaseMessage>,
    pub expire_records: HashMap<String, SystemTime>,
    pub records: HashMap<String, Structure>,
    pub changes: AtomicU64,
}

impl Db {

    /**
     * 创建数据库
     * 
     * @param args 数据库配置
     */
    pub fn new(snapshot: DatabaseSnapshot) -> Self {

        let (sender, receiver) = channel(1024);
        let expire_records = snapshot.expire_records;
        let records = snapshot.records;

        Db {
            records,
            expire_records,
            changes: AtomicU64::new(0),
            receiver,
            sender,
        }
    }

    /**
     * 运行数据库
     * 
     * 1. 命令执行
     * 
     * @param self 本身
     */
    pub async fn run(&mut self) {
        loop {
            match self.receiver.recv().await {
                Some(DatabaseMessage::Command { sender, command }) => {
                    match self.handle_command(command) {
                        Ok(f) => {
                            let _ = sender.send(f);
                        },
                        // apply 返回 Err 时，把错误文案作为 -ERR 回复帧正常回传（对齐 Redis）
                        Err(e) => { let _ = sender.send(Frame::Error(format!("{}", e))); },
                    }
                },
                Some(DatabaseMessage::CleanExpired) => {
                    self.clean_expired_keys();
                },
                Some(DatabaseMessage::Changes(sender)) => {
                    let count = self.changes.load(Ordering::Relaxed);
                    let _ = sender.send(count);
                },
                Some(DatabaseMessage::Restore(snapshot)) => {
                    self.records = snapshot.records;
                    self.expire_records = snapshot.expire_records;
                    // 重置所有 HyperLogLog 的缓存
                    for (_, structure) in self.records.iter_mut() {
                        if let Structure::HyperLogLog(hll) = structure {
                            hll.reset_cache();
                        }
                    }
                },
                Some(DatabaseMessage::ResetChanges) => {
                    self.changes.store(0, Ordering::Relaxed);
                },
                Some(DatabaseMessage::Snapshot(sender)) => {
                    let snapshot = DatabaseSnapshot {
                        records: self.records.clone(),
                        expire_records: self.expire_records.clone(),
                    };
                    let _ = sender.send(snapshot);
                },
                None => {}
            }
        }
    }

    fn handle_command(&mut self, command: Command) -> Result<Frame, Error> {
        match command {
            Command::Set(set) => set.apply(self),
            Command::Get(get) => get.apply(self),
            Command::Del(del) => del.apply(self),
            Command::GetRange(getrange) => getrange.apply(self),
            Command::Flushdb(flushdb) => flushdb.apply(self),
            Command::RandomKey(randomkey) => randomkey.apply(self),
            Command::Renamenx(renamenx) => renamenx.apply(self),
            Command::Rename(rename) => rename.apply(self),
            Command::Exists(exists) => exists.apply(self),
            Command::Expire(expire) => expire.apply(self),
            Command::Ttl(ttl) => ttl.apply(self),
            Command::Type(r#type) => r#type.apply(self),
            Command::Pttl(pttl) => pttl.apply(self),
            Command::Mset(mset) => mset.apply(self),
            Command::Mget(mget) => mget.apply(self),
            Command::Strlen(strlen) => strlen.apply(self),
            Command::SetRange(setrange) => setrange.apply(self),
            Command::Setex(setex) => setex.apply(self),
            Command::Psetex(psetex) => psetex.apply(self),
            Command::Setnx(setnx) => setnx.apply(self),
            Command::Setbit(setbit) => setbit.apply(self),
            Command::Getbit(getbit) => getbit.apply(self),
            Command::Bitcount(bitcount) => bitcount.apply(self),
            Command::Bitop(bitop) => bitop.apply(self),
            Command::Append(append) => append.apply(self),
            Command::Dbsize(dbsize) => dbsize.apply(self),
            Command::Persist(persist) => persist.apply(self),
            Command::Hexists(hexists) => hexists.apply(self),
            Command::Hstrlen(hstrlen) => hstrlen.apply(self),
            Command::Hgetall(hgetall) => hgetall.apply(self),
            Command::Hsetnx(hsetnx) => hsetnx.apply(self),
            Command::Hmget(hmget) => hmget.apply(self),
            Command::Hmset(hmset) => hmset.apply(self),
            Command::Hset(hset) => hset.apply(self),
            Command::Hget(hget) => hget.apply(self),
            Command::Hdel(hdel) => hdel.apply(self),
            Command::Keys(keys) => keys.apply(self),
            Command::Hlen(hlen) => hlen.apply(self),
            Command::Hkeys(hkeys) => hkeys.apply(self),
            Command::Hvals(hvals) => hvals.apply(self),
            Command::Hscan(hscan) => hscan.apply(self),
            Command::Hincrby(hincrby) => hincrby.apply(self),
            Command::HincrbyFloat(hincrbyfloat) => hincrbyfloat.apply(self),
            Command::Lpush(lpush) => lpush.apply(self),
            Command::Rpush(rpush) => rpush.apply(self),
            Command::Lindex(lindex) => lindex.apply(self),
            Command::Lpop(lpop) => lpop.apply(self),
            Command::Rpop(rpop) => rpop.apply(self),
            Command::Llen(llen) => llen.apply(self),
            Command::Sadd(sadd) => sadd.apply(self),
            Command::Scard(scard) => scard.apply(self),
            Command::Sdiff(sdiff) => sdiff.apply(self),
            Command::Spop(spop) => spop.apply(self),
            Command::Srem(srem) => srem.apply(self),
            Command::Sdiffstore(sdiffstore) => sdiffstore.apply(self),
            Command::Sinterstore(sinterstore) => sinterstore.apply(self),
            Command::Smove(smove) => smove.apply(self),
            Command::Srandmember(srandmember) => srandmember.apply(self),
            Command::Sinter(sinter) => sinter.apply(self),
            Command::Sismember(sismember) => sismember.apply(self),
            Command::Sunionstore(sunionstore) => sunionstore.apply(self),
            Command::Smembers(smembers) => smembers.apply(self),
            Command::Sunion(sunion) => sunion.apply(self),
            Command::Rpushx(rpushx) => rpushx.apply(self),
            Command::Lpushx(lpushx) => lpushx.apply(self),
            Command::IncrbyFloat(incrbyfloat) => incrbyfloat.apply(self),
            Command::Incr(incr) => incr.apply(self),
            Command::Decr(decr) => decr.apply(self),
            Command::Lset(lset) => lset.apply(self),
            Command::Ltrim(ltrim) => ltrim.apply(self),
            Command::Lrem(lrem) => lrem.apply(self),
            Command::Zadd(zadd) => zadd.apply(self),
            Command::Zcount(zcount) => zcount.apply(self),
            Command::Zincrby(zincrby) => zincrby.apply(self),
            Command::Zscore(zscore) => zscore.apply(self),
            Command::Zcard(zcard) => zcard.apply(self),
            Command::Zrank(zrank) => zrank.apply(self),
            Command::Zrem(zrem) => zrem.apply(self),
            Command::Zlexcount(zlexcount) => zlexcount.apply(self),
            Command::Incrby(incrby) => incrby.apply(self),
            Command::Decrby(decrby) => decrby.apply(self),
            Command::ExpireAt(expireat) => expireat.apply(self),
            Command::PexpireAt(pexpireat) => pexpireat.apply(self),
            Command::Pexpire(pexpire) => pexpire.apply(self),
            Command::Lrange(lrange) => lrange.apply(self),
            Command::GetSet(getset) => getset.apply(self),
            Command::Info(info) => info.apply(self),
            Command::Scan(scan) => scan.apply(self),
            Command::Sscan(sscan) => sscan.apply(self),
            Command::Msetnx(msetnx) => msetnx.apply(self),
            Command::Zrange(zrange) => zrange.apply(self),
            Command::Zrevrange(zrevrange) => zrevrange.apply(self),
            Command::Zrevrank(zrevrank) => zrevrank.apply(self),
            Command::Zrangebyscore(zrangebyscore) => zrangebyscore.apply(self),
            Command::Zrevrangebyscore(zrevrangebyscore) => zrevrangebyscore.apply(self),
            Command::Zrangebylex(zrangebylex) => zrangebylex.apply(self),
            Command::Zrevrangebylex(zrevrangebylex) => zrevrangebylex.apply(self),
            Command::Zremrangebyrank(zremrangebyrank) => zremrangebyrank.apply(self),
            Command::Zremrangebyscore(zremrangebyscore) => zremrangebyscore.apply(self),
            Command::Zremrangebylex(zremrangebylex) => zremrangebylex.apply(self),
            Command::Zpopmin(zpopmin) => zpopmin.apply(self),
            Command::Zpopmax(zpopmax) => zpopmax.apply(self),
            Command::Zscan(zscan) => zscan.apply(self),
            Command::Zunionstore(zunionstore) => zunionstore.apply(self),
            Command::Zinterstore(zinterstore) => zinterstore.apply(self),
            Command::Pfadd(pfadd) => pfadd.apply(self),
            Command::Pfcount(pfcount) => pfcount.apply(self),
            Command::Pfmerge(pfmerge) => pfmerge.apply(self),
            Command::Geoadd(geoadd) => geoadd.apply(self),
            Command::GeoaddJson(geoadd_json) => geoadd_json.apply(self),
            Command::Geopos(geopos) => geopos.apply(self),
            Command::Geodist(geodist) => geodist.apply(self),
            Command::Geohash(geohash) => geohash.apply(self),
            Command::Georadius(georadius) => georadius.apply(self),
            Command::Georadiusbymember(georadiusbymember) => georadiusbymember.apply(self),
            _ => Err(Error::msg("Unknown command")),
        }
    }
    /**
     * 保存键值
     *
     * @param key 键名
     * @param value 值
     */
    pub fn insert(&mut self, key: String, value: Structure) {
        self.changes.fetch_add(1, Ordering::Relaxed);
        self.records.insert(key, value);
    }

    /**
     * 获取键值
     *
     * @param key 键名
     */
    pub fn get(&mut self, key: &str) -> Option<&Structure> {
        self.expire_if_needed(key);
        self.records.get(key)
    }

    /**
     * 获取键值【引用】
     *
     * @param key 键名
     */
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Structure> {
        self.expire_if_needed(key);
        self.records.get_mut(key)
    }

    /**
     * 设置过期
     *
     * @param key 键名
     * @param ttl 距离现在多少【毫秒】后过期
     */
    pub fn expire(&mut self, key: String, ttl: u64) {
        let expire_time = SystemTime::now() + std::time::Duration::from_millis(ttl);
        self.expire_records.insert(key, expire_time);
    }

    /// 清除键的过期登记（SET/MSET/GETSET 等整体覆盖语义使用，对齐 Redis：覆盖后旧 TTL 失效）
    pub fn clear_expire(&mut self, key: &str) {
        self.expire_records.remove(key);
    }

    /**
     * 删除键值
     *
     * @param key 键名
     * @return 如果删除成功，返回被删除的值；如果删除失败，返回 None
     */
    pub fn remove(&mut self, key: &str) -> Option<Structure> {
        if self.records.contains_key(key) {
            self.changes.fetch_add(1, Ordering::Relaxed);
            self.expire_records.remove(key);
            self.records.remove(key)
        } else {
            None
        }
    }

    /**
     * 清理过期键
     */
    pub fn clean_expired_keys(&mut self) {

        let now = SystemTime::now();
        let mut expired_keys = Vec::new();

        // 收集过期键
        for (key, expire_time) in &self.expire_records {
            if now >= *expire_time {
                expired_keys.push(key.clone());
            }
        }

        // 删除过期键
        for key in expired_keys {
            self.remove(&key); // 调用 remove 方法
        }
    }

    /**
     * 过期检测【惰性】
     *
     * @param key 键名
     */
    pub fn expire_if_needed(&mut self, key: &str) {
        if let Some(expire_time) = self.expire_records.get(key) {
            if SystemTime::now() > *expire_time {
                self.remove(key);
            }
        }
    }

    /**
     * 获取过期毫秒数
     *
     * @param key 键名
     * @return 过期毫秒数，如果键不存在则返回 -2，如果键存在但没有设置过期时间则返回 -1
     */
    pub fn ttl_millis(&mut self, key: &str) -> i64 {
        if let Some(expire_time) = self.expire_records.get(key) {
            let now = SystemTime::now();
            if now >= *expire_time {
                self.remove(key);
                -1
            } else {
                match expire_time.duration_since(now) {
                    Ok(duration) => {
                        duration.as_secs() as i64 * 1000 + duration.subsec_millis() as i64
                    },  // 时间计算错误视为已过期
                    Err(_) => -1,
                }
            }
        } else if self.records.contains_key(key) {
            -1
        } else {
            -2
        }
    }

    /**
     * 检查键是否存在
     *
     * @param key 键名
     * @return 如果键存在返回 true，否则返回 false
     */
    pub fn exists(&self, key: &str) -> bool {
        self.records.contains_key(key)
    }

    /**
     * 获取符合给定模式的所有键
     *
     * @param pattern 模式
     * @return 符合模式的所有键的列表
     */
    pub fn keys(&self, pattern: &str) -> Result<Vec<String>, ()> {
        // 特殊情况优化：如果模式是 "*"，直接返回所有键
        if pattern == "*" {
            return Ok(self.records.keys().cloned().collect());
        }

        // 对于其他模式，使用过滤器；模式非法 → Err 由命令层转错误帧（B14：禁 panic 进 DB actor）
        let matcher = pattern::glob_matcher(pattern)?;
        Ok(self.records.keys().filter(|key| matcher(key)).cloned().collect())
    }

    /**
     * 随机返回一个键
     * 
     * @param 
     */
    pub fn random_key(&self) -> Option<String> {
        let keys: Vec<String> = self.records.keys().cloned().collect();
        if keys.is_empty() {
            return None;
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let random_index = (now as usize) % keys.len();
        Some(keys[random_index].clone())
    }
}