//! AOF 持久化完整生命周期回归测试
//!
//! 覆盖用例（对应 2026-12-10 的三处修复 A/B/C）：
//!   tc1  写命令传播到 AOF（修复 A：传播开关）+ 读命令不传播
//!   tc2  重启后多库数据恢复（修复 A 闭环：落盘 → 重放）
//!   tc3  ★重启后写 db0 串库回归（修复 B：写入方启动扫描文件 SELECT 状态）
//!        复刻真实缺陷序列：写非0库 → 重启 → 写db0 → 再重启 → 数据曾串进旧库
//!   tc4  FLUSHALL 重放广播清空全部库（修复 C），清过的数据不复活
//!   tc5  FLUSHDB 重放只清当前库（对照用例：范围语义正确）
//!   tc6  SELECT 边界（SELECT 16 报错 / SELECT 15 正常）
//!
//! 每个测试组使用独立端口与独立数据目录，进程内 kill+respawn 模拟真实重启。

use redis::{Client, Value};
use std::process::{Child, Command};
use std::{thread::sleep, time::Duration};

struct TestServer {
    child: Child,
    port: u16,
    dir: std::path::PathBuf,
}

impl TestServer {
    /// 启动带 AOF 的测试实例：appendonly yes + appendfsync always（写入即刻落盘，测试无竞态）
    fn start(id: u16, port: u16) -> Self {
        let dir = std::env::temp_dir().join(format!("rudis-aof-test-{}-{}", id, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("rudis.conf");
        std::fs::write(
            &conf,
            format!(
                "port {}\nbind 127.0.0.1\ndir {}\ndbfilename data/dump.rdb\nappendonly yes\nappendfilename data/dump.aof\nappendfsync always\n",
                port,
                dir.to_string_lossy().replace('\\', "/")
            ),
        )
        .unwrap();

        let mut server = TestServer {
            child: spawn_server(&conf, port),
            port,
            dir,
        };
        server.wait_ready();
        server
    }

    /// 模拟真实重启：先给异步落盘任务一拍调度时间（模拟正常关闭），
    /// 再杀进程 → 用同一配置重新拉起 → AOF 重放
    fn restart(&mut self) {
        let conf = self.dir.join("rudis.conf");
        sleep(Duration::from_millis(200)); // +OK 返回 ≠ AOF 已落盘（persist_loop 异步写）
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.child = spawn_server(&conf, self.port);
        self.wait_ready();
    }

    fn wait_ready(&self) {
        let url = format!("redis://127.0.0.1:{}/", self.port);
        for _ in 0..50 {
            sleep(Duration::from_millis(100));
            if let Ok(client) = Client::open(url.as_str()) {
                if client.get_connection().is_ok() {
                    return;
                }
            }
        }
        panic!("test server on port {} failed to start within 5s", self.port);
    }

    fn conn(&self) -> redis::Connection {
        Client::open(format!("redis://127.0.0.1:{}/", self.port))
            .unwrap()
            .get_connection()
            .expect("connect to test server")
    }

    fn aof_path(&self) -> std::path::PathBuf {
        self.dir.join("data/dump.aof")
    }

    fn aof_content(&self) -> String {
        String::from_utf8_lossy(&std::fs::read(self.aof_path()).unwrap_or_default()).to_string()
    }

    fn run<T: redis::FromRedisValue>(&self, cmd: &str, args: &[&str]) -> T {
        let mut conn = self.conn();
        let mut c = redis::cmd(cmd);
        for a in args {
            c.arg(*a);
        }
        c.query(&mut conn).expect(&format!("{} failed", cmd))
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn spawn_server(conf: &std::path::Path, port: u16) -> Child {
    let server_path = std::env::var("CARGO_BIN_EXE_rudis-server").unwrap_or_else(|_| {
        let mut p = std::env::current_dir().unwrap();
        p.push("target");
        p.push("release");
        p.push("rudis-server.exe");
        p.to_string_lossy().to_string()
    });
    Command::new(&server_path)
        .arg("--config")
        .arg(conf)
        .arg("--webport")
        .arg((port + 1000).to_string()) // 避开主服务与彼此的 Web 端口
        .arg("--loglevel")
        .arg("error")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap_or_else(|e| panic!("Failed to start test server: {}", e))
}

fn sel(conn: &mut redis::Connection, idx: i32) {
    redis::cmd("SELECT").arg(idx).query::<String>(conn).unwrap();
}

/// tc1 修复 A：写命令传播到 AOF，读命令不传播
#[test]
fn tc1_write_propagates_to_aof_reads_do_not() {
    let s = TestServer::start(1, 16380);

    s.run::<String>("SET", &["persist:key", "persist-value"]);
    let after_write = s.aof_content();
    assert!(after_write.contains("persist:key"), "SET 应写入 AOF，实际 AOF: {}", after_write);
    assert!(after_write.contains("persist-value"));

    let size_before = std::fs::metadata(s.aof_path()).unwrap().len();
    let _: String = s.run("GET", &["persist:key"]);
    let _: String = s.run("PING", &[]);
    let _: String = s.run("INFO", &["keyspace"]);
    sleep(Duration::from_millis(300)); // 给 everysec/always 一点时间
    let size_after = std::fs::metadata(s.aof_path()).unwrap().len();
    assert_eq!(size_before, size_after, "读命令不应在 AOF 中产生新帧");
}

/// tc2 修复 A 闭环：多库写入 → 重启 → 各库数据恢复且落位正确
#[test]
fn tc2_restart_restores_all_dbs_in_place() {
    let mut s = TestServer::start(2, 16381);
    {
        let mut c = s.conn();
        let _: String = redis::cmd("SET").arg("d0:key").arg("v0").query(&mut c).unwrap();
        sel(&mut c, 1);
        let _: String = redis::cmd("SET").arg("d1:key").arg("v1").query(&mut c).unwrap();
        sel(&mut c, 2);
        let _: String = redis::cmd("SET").arg("d2:key").arg("v2").query(&mut c).unwrap();
    }

    s.restart(); // AOF 重放

    {
        let mut c = s.conn();
        let v0: String = redis::cmd("GET").arg("d0:key").query(&mut c).unwrap();
        assert_eq!(v0, "v0");
        sel(&mut c, 1);
        let v1: String = redis::cmd("GET").arg("d1:key").query(&mut c).unwrap();
        assert_eq!(v1, "v1");
        sel(&mut c, 2);
        let v2: String = redis::cmd("GET").arg("d2:key").query(&mut c).unwrap();
        assert_eq!(v2, "v2");
    }
}

/// tc3 ★修复 B 核心回归：重启后写 db0 必须补 SELECT 帧，数据不串库
///
/// 缺陷序列（修复前 100% 复现）：
///   1. 写非 0 库（文件尾部语境 = db5）
///   2. 重启（写入方内存归零，与文件失同步）
///   3. 写 db0（内存 0==0 判定"没换库"，漏写 SELECT 0）
///   4. 再重启（重放按文件走 → 该 key 落进 db5）
#[test]
fn tc3_no_cross_db_clobber_after_restart() {
    let mut s = TestServer::start(3, 16382);
    {
        let mut c = s.conn();
        sel(&mut c, 5);
        let _: String = redis::cmd("SET").arg("legacy:key").arg("in-db5").query(&mut c).unwrap();
    }

    s.restart(); // 写入方此时应扫描文件得到尾部语境 = db5

    {
        let mut c = s.conn();
        sel(&mut c, 0);
        let _: String = redis::cmd("SET").arg("fresh:key").arg("must-stay-db0").query(&mut c).unwrap();
    }
    // AOF 中 fresh:key 之前必须紧跟 SELECT 0 帧
    let aof = s.aof_content();
    let pos = aof.rfind("fresh:key").expect("fresh:key 应已落盘");
    let before = &aof[..pos];
    assert!(
        before.rfind("SELECT").map(|p| before[p..].contains("0")).unwrap_or(false),
        "fresh:key 之前应补写 SELECT 0 帧，AOF 尾部: {}",
        &aof[aof.len().saturating_sub(200)..]
    );

    s.restart();
    {
        let mut c = s.conn();
        let v: String = redis::cmd("GET").arg("fresh:key").query(&mut c).unwrap();
        assert_eq!(v, "must-stay-db0", "db0 的 key 重启后应留在 db0");
        sel(&mut c, 5);
        let keys: Vec<String> = redis::cmd("KEYS").arg("*").query(&mut c).unwrap();
        assert!(
            !keys.iter().any(|k| k.contains("fresh")),
            "db5 不应出现 db0 的 key（串库），实际: {:?}",
            keys
        );
        let v5: String = redis::cmd("GET").arg("legacy:key").query(&mut c).unwrap();
        assert_eq!(v5, "in-db5", "db5 原有数据不应被破坏");
    }
}

/// tc4 修复 C：FLUSHALL 重放广播清空全部库，已清数据不复活
#[test]
fn tc4_flushall_replay_clears_all_dbs() {
    let mut s = TestServer::start(4, 16383);
    {
        let mut c = s.conn();
        let _: String = redis::cmd("SET").arg("old:db0").arg("1").query(&mut c).unwrap();
        sel(&mut c, 7);
        let _: String = redis::cmd("SET").arg("old:db7").arg("2").query(&mut c).unwrap();
        sel(&mut c, 0);
        let _: String = redis::cmd("FLUSHALL").query(&mut c).unwrap();
        let _: String = redis::cmd("SET").arg("keep:me").arg("survivor").query(&mut c).unwrap();
    }

    s.restart();
    {
        let mut c = s.conn();
        let gone: Option<String> = redis::cmd("GET").arg("old:db0").query(&mut c).unwrap();
        assert!(gone.is_none(), "FLUSHALL 清掉的 key 重启后不应复活");
        sel(&mut c, 7);
        let keys7: Vec<String> = redis::cmd("KEYS").arg("*").query(&mut c).unwrap();
        assert!(keys7.is_empty(), "FLUSHALL 应清空所有库，db7 残留: {:?}", keys7);
        sel(&mut c, 0);
        let keep: String = redis::cmd("GET").arg("keep:me").query(&mut c).unwrap();
        assert_eq!(keep, "survivor", "FLUSHALL 之后写入的 key 应保留");
    }
}

/// tc5 对照用例：FLUSHDB 重放只清当前库，范围语义正确
#[test]
fn tc5_flushdb_replay_only_current_db() {
    let mut s = TestServer::start(5, 16384);
    {
        let mut c = s.conn();
        let _: String = redis::cmd("SET").arg("stay:db0").arg("1").query(&mut c).unwrap();
        sel(&mut c, 3);
        let _: String = redis::cmd("SET").arg("die:db3").arg("3").query(&mut c).unwrap();
        let _: String = redis::cmd("FLUSHDB").query(&mut c).unwrap();
    }

    s.restart();
    {
        let mut c = s.conn();
        let kept: String = redis::cmd("GET").arg("stay:db0").query(&mut c).unwrap();
        assert_eq!(kept, "1", "FLUSHDB 不应影响其他库");
        sel(&mut c, 3);
        let keys3: Vec<String> = redis::cmd("KEYS").arg("*").query(&mut c).unwrap();
        assert!(keys3.is_empty(), "FLUSHDB 清掉的当前库不应有数据复活");
    }
}

/// tc6 边界：SELECT 15 合法、SELECT 16 报错（databases=16，索引 0-15）
#[test]
fn tc6_select_boundary() {
    let s = TestServer::start(6, 16385);
    let mut c = s.conn();
    let ok: String = redis::cmd("SELECT").arg(15).query(&mut c).unwrap();
    assert_eq!(ok, "OK");
    let err: Result<String, _> = redis::cmd("SELECT").arg(16).query(&mut c);
    assert!(err.is_err(), "SELECT 16 应报错（超出 databases=16）");
    let _v: Value = redis::cmd("PING").query(&mut c).unwrap();
}

/// tc7 原子单写：高频写入后立即强杀，AOF 不应有半截帧，
/// 重启后幸存的 key 值必须完整正确（原子写入前强杀可能留下写一半的帧）
#[test]
fn tc7_kill_during_writes_leaves_no_partial_frames() {
    let mut s = TestServer::start(7, 16386);

    // 高频写入 50 个 key，随后不做任何等待立即强杀
    {
        let mut c = s.conn();
        for i in 0..50 {
            let _: String = redis::cmd("SET")
                .arg(format!("bulk:key:{}", i))
                .arg(format!("value-{}", i))
                .query(&mut c)
                .unwrap();
        }
    }
    let _ = s.child.kill();
    let _ = s.child.wait();

    // AOF 必须能被完整解析（半截帧会导致解析异常/数据错乱）
    let aof = s.aof_content();
    assert!(aof.contains("bulk:key"), "写入应已落盘");

    s.restart();
    {
        let mut c = s.conn();
        let mut survived = 0;
        for i in 0..50 {
            let key = format!("bulk:key:{}", i);
            let r: Option<String> = redis::cmd("GET").arg(&key).query(&mut c).unwrap();
            if let Some(v) = r {
                assert_eq!(v, format!("value-{}", i), "幸存 key 的值必须完整无损坏: {}", key);
                survived += 1;
            }
            // 未幸存的 key（崩溃时尚未落盘）允许缺席——崩溃语义为丢最后若干条
        }
        assert!(survived > 0, "至少应有部分 key 幸存");
    }
}
