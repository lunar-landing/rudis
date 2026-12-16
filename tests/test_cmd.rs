#[cfg(test)]
mod tests {

    use std::process::{Child, Command};
    use std::sync::Mutex;
    use std::{thread::sleep, time::Duration};

    use redis::{Client, Commands, Connection};

    const TEST_PORT: &str = "16379";
    // B12: WebUI 端口也要隔离——rudis 启动连带 WebUI，默认 7379 会撞本机已运行的实例
    const TEST_WEBPORT: &str = "17379";
    static SERVER: Mutex<Option<Child>> = Mutex::new(None);

    /// 自动启动测试专用的 rudis-server 子进程（RESP 16379 / WebUI 17379），仅首次调用时启动
    fn ensure_server_started() {
        let mut guard = SERVER.lock().unwrap();
        if guard.is_some() {
            return;
        }

        // 优先通过 cargo 环境变量获取二进制路径，否则回退到默认路径
        let server_path = std::env::var("CARGO_BIN_EXE_rudis-server").unwrap_or_else(|_| {
                let mut p = std::env::current_dir().unwrap();
                p.push("target");
                p.push("debug");
                p.push("rudis-server.exe");
                p.to_string_lossy().to_string()
            });

        // stderr 落文件而非吞掉：服务起不来时日志里直接可见真因
        let stderr_log = std::fs::OpenOptions::new()
            .create(true).write(true).truncate(true)
            .open("target/test-server-stderr.log")
            .expect("failed to open target/test-server-stderr.log");

        let mut child = Command::new(&server_path)
            .arg("--port").arg(TEST_PORT)
            .arg("--webport").arg(TEST_WEBPORT)
            // #3b: 非默认 hz/config 值——INFO 断言据此钉死真实配置管道（防硬编码巧合通过）
            .arg("--hz").arg("13")
            .arg("--config").arg("test-rudis.conf")
            .arg("--loglevel").arg("error")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::from(stderr_log))
            .spawn()
            .unwrap_or_else(|e| panic!("Failed to start test server at {}: {}", server_path, e));

        // 轮询等待服务就绪（最多 5 秒）
        let url = format!("redis://127.0.0.1:{}/", TEST_PORT);
        for i in 0..50 {
            sleep(Duration::from_millis(100));
            if let Ok(client) = Client::open(url.as_str()) {
                if client.get_connection().is_ok() {
                    // 防挂错实例：孤儿测试服占着端口时，本轮子进程会 bind 失败而退出，
                    // 连接却依然成功（连到的是孤儿）。子进程已死=测的是别人的实例，结果会被污染
                    if let Ok(Some(_)) = child.try_wait() {
                        panic!("端口 {} 已被其他 rudis 实例（很可能是上一轮孤儿）占用，测试将跑在错误实例上；请清理孤儿进程后重跑", TEST_PORT);
                    }
                    *guard = Some(child);
                    return;
                }
            }
            if i == 49 {
                let _ = child.kill();
                panic!("Test server failed to start within 5 seconds");
            }
        }
    }

    fn setup() -> Connection {
        ensure_server_started();
        let url = format!("redis://127.0.0.1:{}/", TEST_PORT);
        let client = Client::open(url.as_str()).unwrap();
        match client.get_connection() {
            Ok(conn) => conn,
            Err(e) => {
                eprintln!("Failed to get connection: {}", e);
                panic!("Failed to get connection: {}", e);
            }
        }
    }

    #[test]
    fn test_set() {
        let mut con = setup();
        let _: () = con.set("test", "Helloword").unwrap();
        let get_set_result: String = con.get("test").unwrap();
        assert_eq!(get_set_result, "Helloword");
    }

    #[test]
    fn test_set_batch() {
        let mut con = setup();
        for i in 0..1000 {
            let _: () = con.set(i.to_string(), i.to_string()).unwrap();
        }
    }

    #[test]
    fn test_get_batch() {
        let mut con = setup();
        for _i in 0..1000 {
            let _: () = con.get("user").unwrap();
        }
    }

    #[test]
    fn test_del() {
        
        let mut con = setup();
        let _: () = con.set("del-test", "Helloword").unwrap();

        let get_set_result: String = con.get("del-test").unwrap();
        assert_eq!(get_set_result, "Helloword");

        let _: () = con.del("del-test").unwrap();
        let get_del_result: Option<String> = con.get("del-test").unwrap();
        assert_eq!(get_del_result, None);
    }

    #[test]
    fn test_append() {
        let mut con = setup();

        let _: () = con.set("append-test", "Hello").unwrap();
        let _: () = con.append("append-test", "word").unwrap();
        let get_result: String = con.get("append-test").unwrap();
        assert_eq!(get_result, "Helloword");
    }

    #[test]
    fn test_setrange() {
        let mut con = setup();

        // 测试基本的 setrange 功能
        let _: () = con.set("setrange-test", "Hello World").unwrap();
        let result: usize = con.setrange("setrange-test", 6, "Redis").unwrap();
        assert_eq!(result, 11);
        
        let get_result: String = con.get("setrange-test").unwrap();
        assert_eq!(get_result, "Hello Redis");

        // 测试扩展字符串长度的情况
        let _: () = con.set("setrange-extend", "Hello").unwrap();
        let result: usize = con.setrange("setrange-extend", 10, "World").unwrap();
        assert_eq!(result, 15);
        
        let get_result: String = con.get("setrange-extend").unwrap();
        // 注意：中间会有空字节，所以结果可能不是直观的 "Hello     World"
        assert_eq!(get_result.len(), 15);
    }

    #[test]
    fn test_exists() {
        let mut con = setup();

        let _: () = con.set("exists-test", "Helloworld").unwrap();
        let key_exists: bool = con.exists("exists-test").unwrap();
        assert_eq!(key_exists, true);
    }

    #[test]
    fn test_rename() {
        let mut con = setup();
        let _: () = con.set("rename-test", "Helloworld").unwrap();
        let _: () = con.rename("rename-test", "rename-new-test").unwrap();
        let key_exists: bool = con.exists("rename-new-test").unwrap();
        println!("是否存在：{}", key_exists);
        assert_eq!(key_exists, true);
    }

    #[test]
    fn test_keys() {
        
        let mut con = setup();

        let _: () = con.set("keys-1-test", "Helloworld").unwrap();
        let _: () = con.set("keys-2-test", "Helloworld").unwrap();
        let _: () = con.set("keys-3-test", "Helloworld").unwrap();

        let result: Vec<String> = con.keys("keys*").unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_llen() {
        
        let mut con = setup();

        let _: () = con.del("llen-test").unwrap();
        let _: () = con.rpush("llen-test", "Helloworld").unwrap();
        let _: () = con.rpush("llen-test", "Helloworld").unwrap();
        let _: () = con.rpush("llen-test", "Helloworld").unwrap();

        let count: usize = con.llen("llen-test").unwrap();
        assert_eq!(count, 3);
    }

    #[test]
    fn test_rpush() {
        
        let mut con = setup();

        let _: () = con.del("rpush-test").unwrap();
        let _: () = con.rpush("rpush-test", "Helloworld1").unwrap();
        let _: () = con.rpush("rpush-test", "Helloworld2").unwrap();
        let _: () = con.rpush("rpush-test", "Helloworld3").unwrap();

        let value: String = con.lindex("rpush-test",0).unwrap();

        assert_eq!(value, "Helloworld1");
    }
    
    #[test]
    fn test_lpush() {
        
        let mut con = setup();

        let _: () = con.del("lpush-test").unwrap();
        let _: () = con.lpush("lpush-test", "Helloworld1").unwrap();
        let _: () = con.lpush("lpush-test", "Helloworld2").unwrap();
        let _: () = con.lpush("lpush-test", "Helloworld3").unwrap();

        let value: String = con.lindex("lpush-test",0).unwrap();
        
        assert_eq!(value, "Helloworld3");
    }

    #[test]
    fn test_sadd() {

        let mut con = setup();

        let _: () = con.del("sadd-test").unwrap();
        let _: () = con.sadd("sadd-test", "admin1").unwrap(); 
        let _: () = con.sadd("sadd-test", "admin2").unwrap(); 
        let _: () = con.sadd("sadd-test", "admin3").unwrap(); 
    
        let count: usize = con.scard("sadd-test").unwrap();
        assert_eq!(count, 3);

        let members: Vec<String> =  con.smembers("sadd-test").unwrap();
        assert_eq!(members.len(), 3);
    }

    #[test]
    fn test_expire () {

        let mut con = setup();
        let _: () = con.set("test-expire", "Helloword").unwrap();
        let _: () = con.expire("test-expire", 3).unwrap();
        
        sleep(Duration::from_secs(2));

        let value1: Option<String> = con.get("test-expire").unwrap();
        assert_eq!(value1, Some("Helloword".to_string()));

        sleep(Duration::from_secs(2));

        let value2: Option<String> = con.get("test-expire").unwrap();
        assert_eq!(value2, None);
    }

    #[test]
    fn test_hmset() {

        let mut con = setup();

        let data: [(String, String); 3] = [
            ("name".to_string(), "Alice".to_string()),
            ("age".to_string(), "30".to_string()),
            ("email".to_string(), "alice@example.com".to_string()),
        ];

        let _: () = con.del("test-hmset").unwrap();
        let _: () = con.hset_multiple("test-hmset", &data).unwrap();

        let name: String = con.hget("test-hmset", "name").unwrap();
        assert_eq!(name, "Alice");
    
        let _: () = con.hdel("test-hmset", "email").unwrap();

        let email: Option<String> = con.hget("test-hmset", "email").unwrap();
        assert_eq!(email, None);

        let _:() = con.hset("test-hmset", "sex", "boy").unwrap();

        let sex: String = con.hget("test-hmset", "sex").unwrap();
        assert_eq!(sex, "boy");

        let exists: usize = con.hexists("test-hmset", "city").unwrap();
        assert_eq!(exists, 0);
    }

    #[test]
    fn test_ltrim() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-test").unwrap();
        let _: () = con.rpush("ltrim-test", "hello").unwrap();
        let _: () = con.rpush("ltrim-test", "hello").unwrap();
        let _: () = con.rpush("ltrim-test", "foo").unwrap();
        let _: () = con.rpush("ltrim-test", "bar").unwrap();

        // 执行 LTRIM 命令
        let result: String = con.ltrim("ltrim-test", 1, -1).unwrap();
        assert_eq!(result, "OK");

        // 验证结果
        let range: Vec<String> = con.lrange("ltrim-test", 0, -1).unwrap();
        assert_eq!(range.len(), 3);
        assert_eq!(range[0], "hello");
        assert_eq!(range[1], "foo");
        assert_eq!(range[2], "bar");
    }

    #[test]
    fn test_ltrim_out_of_range() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-out-of-range-test").unwrap();
        let _: () = con.rpush("ltrim-out-of-range-test", "hello").unwrap();
        let _: () = con.rpush("ltrim-out-of-range-test", "world").unwrap();

        // 执行 LTRIM 命令，使用超出范围的索引
        let result: String = con.ltrim("ltrim-out-of-range-test", 5, 10).unwrap();
        assert_eq!(result, "OK");

        // 验证结果 - 列表应该为空
        let range: Vec<String> = con.lrange("ltrim-out-of-range-test", 0, -1).unwrap();
        assert_eq!(range.len(), 0);
    }

    #[test]
    fn test_ltrim_with_negative_indices() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-negative-indices-test").unwrap();
        let _: () = con.rpush("ltrim-negative-indices-test", "one").unwrap();
        let _: () = con.rpush("ltrim-negative-indices-test", "two").unwrap();
        let _: () = con.rpush("ltrim-negative-indices-test", "three").unwrap();
        let _: () = con.rpush("ltrim-negative-indices-test", "four").unwrap();
        let _: () = con.rpush("ltrim-negative-indices-test", "five").unwrap();

        // 执行 LTRIM 命令，使用负数索引
        let result: String = con.ltrim("ltrim-negative-indices-test", -3, -1).unwrap();
        assert_eq!(result, "OK");

        // 验证结果 - 应该保留最后3个元素
        let range: Vec<String> = con.lrange("ltrim-negative-indices-test", 0, -1).unwrap();
        assert_eq!(range.len(), 3);
        assert_eq!(range[0], "three");
        assert_eq!(range[1], "four");
        assert_eq!(range[2], "five");
    }

    #[test]
    fn test_ltrim_entire_list() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-entire-list-test").unwrap();
        let _: () = con.rpush("ltrim-entire-list-test", "a").unwrap();
        let _: () = con.rpush("ltrim-entire-list-test", "b").unwrap();
        let _: () = con.rpush("ltrim-entire-list-test", "c").unwrap();

        // 执行 LTRIM 命令，保留整个列表
        let result: String = con.ltrim("ltrim-entire-list-test", 0, -1).unwrap();
        assert_eq!(result, "OK");

        // 验证结果 - 列表应该保持不变
        let range: Vec<String> = con.lrange("ltrim-entire-list-test", 0, -1).unwrap();
        assert_eq!(range.len(), 3);
        assert_eq!(range[0], "a");
        assert_eq!(range[1], "b");
        assert_eq!(range[2], "c");
    }

    #[test]
    fn test_ltrim_empty_list() {
        let mut con = setup();

        // 准备空列表
        let _: () = con.del("ltrim-empty-list-test").unwrap();

        // 执行 LTRIM 命令在空列表上
        let result: String = con.ltrim("ltrim-empty-list-test", 0, -1).unwrap();
        assert_eq!(result, "OK");

        // 验证结果 - 列表应该仍然为空
        let range: Vec<String> = con.lrange("ltrim-empty-list-test", 0, -1).unwrap();
        assert_eq!(range.len(), 0);
    }

    #[test]
    fn test_ltrim_start_greater_than_end() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-start-greater-test").unwrap();
        let _: () = con.rpush("ltrim-start-greater-test", "x").unwrap();
        let _: () = con.rpush("ltrim-start-greater-test", "y").unwrap();
        let _: () = con.rpush("ltrim-start-greater-test", "z").unwrap();

        // 执行 LTRIM 命令，start 大于 end
        let result: String = con.ltrim("ltrim-start-greater-test", 2, 1).unwrap();
        assert_eq!(result, "OK");

        // 验证结果 - 列表应该为空
        let range: Vec<String> = con.lrange("ltrim-start-greater-test", 0, -1).unwrap();
        assert_eq!(range.len(), 0);
    }

    #[test]
    fn test_ltrim_large_negative_start() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-large-negative-start-test").unwrap();
        let _: () = con.rpush("ltrim-large-negative-start-test", "a").unwrap();
        let _: () = con.rpush("ltrim-large-negative-start-test", "b").unwrap();
        let _: () = con.rpush("ltrim-large-negative-start-test", "c").unwrap();

        // 执行 LTRIM 命令，使用很大的负数作为起始索引
        let result: String = con.ltrim("ltrim-large-negative-start-test", -10, -1).unwrap();
        assert_eq!(result, "OK");

        // 验证结果 - 应该保留整个列表（因为负数索引超出了范围，会被调整为0）
        let range: Vec<String> = con.lrange("ltrim-large-negative-start-test", 0, -1).unwrap();
        assert_eq!(range.len(), 3);
        assert_eq!(range[0], "a");
        assert_eq!(range[1], "b");
        assert_eq!(range[2], "c");
    }

    #[test]
    fn test_ltrim_single_element() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-single-element-test").unwrap();
        let _: () = con.rpush("ltrim-single-element-test", "only").unwrap();

        // 执行 LTRIM 命令，只保留一个元素
        let result: String = con.ltrim("ltrim-single-element-test", 0, 0).unwrap();
        assert_eq!(result, "OK");

        // 验证结果
        let range: Vec<String> = con.lrange("ltrim-single-element-test", 0, -1).unwrap();
        assert_eq!(range.len(), 1);
        assert_eq!(range[0], "only");
    }

    #[test]
    fn test_ltrim_stop_exceeds_length() {
        let mut con = setup();

        // 准备测试数据
        let _: () = con.del("ltrim-stop-exceeds-test").unwrap();
        let _: () = con.rpush("ltrim-stop-exceeds-test", "first").unwrap();
        let _: () = con.rpush("ltrim-stop-exceeds-test", "second").unwrap();
        let _: () = con.rpush("ltrim-stop-exceeds-test", "third").unwrap();

        // 执行 LTRIM 命令，停止索引超过列表长度
        let result: String = con.ltrim("ltrim-stop-exceeds-test", 1, 100).unwrap();
        assert_eq!(result, "OK");

        // 验证结果 - 应该保留从索引1开始到列表末尾的所有元素
        let range: Vec<String> = con.lrange("ltrim-stop-exceeds-test", 0, -1).unwrap();
        assert_eq!(range.len(), 2);
        assert_eq!(range[0], "second");
        assert_eq!(range[1], "third");
    }

    #[test]
    fn test_ttl_command() {
        let mut con = setup();

        // 测试键不存在的情况
        let ttl_result: i32 = con.ttl("non-existent-key").unwrap();
        assert_eq!(ttl_result, -2);

        // 测试键存在但没有设置过期时间的情况
        let _: () = con.set("no-expire-key", "value").unwrap();
        let ttl_result: i32 = con.ttl("no-expire-key").unwrap();
        assert_eq!(ttl_result, -1);

        // 测试键存在且设置了过期时间的情况
        let _: () = con.set("expire-key", "value").unwrap();
        let _: () = con.expire("expire-key", 10).unwrap();
        let ttl_result: i32 = con.ttl("expire-key").unwrap();
        // TTL 应该在 9 到 10 秒之间
        assert!(ttl_result >= 9 && ttl_result <= 10);
    }

    #[test]
    fn test_pttl_command() {
        let mut con = setup();

        // 测试键不存在的情况
        let pttl_result: i32 = con.pttl("non-existent-key").unwrap();
        assert_eq!(pttl_result, -2);

        // 测试键存在但没有设置过期时间的情况
        let _: () = con.set("no-expire-key", "value").unwrap();
        let pttl_result: i32 = con.pttl("no-expire-key").unwrap();
        assert_eq!(pttl_result, -1);

        // 测试键存在且设置了过期时间的情况
        let _: () = con.set("expire-key", "value").unwrap();
        let _: () = con.pexpire("expire-key", 10000).unwrap(); // 10秒 = 10000毫秒
        let pttl_result: i32 = con.pttl("expire-key").unwrap();
        // PTTL 应该在 9000 到 10000 毫秒之间
        assert!(pttl_result >= 9000 && pttl_result <= 10000);
    }

    // ============ 以下用例对应 changelog「维护更新」各日期节的修复项 ============

    /// changelog 2026-12-16：B14 模式引擎——修前 Regex::new().unwrap() 无错误路径+翻译表漏
    /// { ( + 等元字符转义+无 ^$ 锚定：KEYS 'a{' 一条命令让正则编译 panic 进 DB actor，
    /// 全实例僵尸（进程活 PING 仍 PONG，GET 回 Channel closed，仅重启能救）。
    /// 修后：元字符按字面量转义（redis glob 同语义），未闭合的 [...] 回带内错误帧，实例存活。
    #[test]
    fn test_glob_pattern_invalid_returns_error_not_crash() {
        let mut con = setup();
        let _: () = con.set("chg-b14-k", "v").unwrap();
        let _: () = con.set("chg-b14-ab", "v").unwrap();

        // ① 未闭合的字符类 → 带内错误帧（修前=编译 panic → 实例死）
        for bad in ["[abc", "a[", "[^"] {
            let r: Result<Vec<String>, _> = redis::cmd("KEYS").arg(bad).query(&mut con);
            assert!(r.is_err(), "KEYS {}（未闭合类）应回错误而非崩溃", bad);
        }

        // ② 原崩溃向量在严格转义后=合法字面量匹配（redis 对 { ( + 同样按字面量处理，零差异）
        for lit in ["a{b", "(", "a+b?", "x.y"] {
            let r: Result<Vec<String>, _> = redis::cmd("KEYS").arg(lit).query(&mut con);
            assert!(r.is_ok(), "KEYS {} 应按字面量语义正常返回，不得崩溃", lit);
        }

        // ③ 实例必须存活（修前此处的 GET 会收到 Channel closed 或挂死）
        let v: String = con.get("chg-b14-k").unwrap();
        assert_eq!(v, "v");

        // ④ 锚定语义：整键全匹配——修前无 ^$ 锚定，KEYS 'b14' 会子串误命中
        // chg-b14-k / chg-b14-ab；修后只回键名恰为 'b14' 的键（此处=空）
        let matched: Vec<String> = redis::cmd("KEYS").arg("b14").query(&mut con).unwrap();
        assert!(matched.is_empty(), "锚定后 KEYS b14 不应子串误命中，实测 {:?}", matched);
        // 通配仍正常：? 匹配单字符
        let matched2: Vec<String> = redis::cmd("KEYS").arg("chg-b14-a?").query(&mut con).unwrap();
        assert!(matched2.contains(&"chg-b14-ab".to_string()), "? 通配应命中 chg-b14-ab，实测 {:?}", matched2);
        assert!(!matched2.contains(&"chg-b14-k".to_string()), "无锚定会子串误命中 chg-b14-k");

        // ⑤ SCAN MATCH 坏 pattern 同样安全
        let r2: Result<(String, Vec<String>), _> = redis::cmd("SCAN").arg(0u64).arg("MATCH").arg("[abc").query(&mut con);
        assert!(r2.is_err(), "SCAN MATCH 未闭合类应回错误");

        let _: i64 = redis::cmd("DEL").arg("chg-b14-k").arg("chg-b14-ab").query(&mut con).unwrap();
    }

    /// changelog 2026-12-16：B16 SETRANGE/SETBIT 容量上限——redis 512MB 投影上限 /
    /// 位偏移 2^32-1 上限。修前 SETRANGE offset=2^32-1 直接 resize 一次分配 4GB 内存炸弹
    #[test]
    fn test_setrange_setbit_size_limits() {
        let mut con = setup();

        // SETRANGE 投影长度(offset+value)超 512MB → 拒绝（修前分配 4GB 成功回 :4294967296）
        let r: Result<i64, _> = redis::cmd("SETRANGE").arg("chg-b16-sr").arg(512 * 1024 * 1024i64).arg("x").query(&mut con);
        assert!(r.is_err(), "SETRANGE 投影超 512MB 应报错");
        let err = format!("{}", r.unwrap_err());
        assert!(err.contains("maximum allowed size"), "应回 string exceeds maximum allowed size，实测 {}", err);

        // 上限内正常写
        let len: i64 = redis::cmd("SETRANGE").arg("chg-b16-sr").arg(0).arg("hello").query(&mut con).unwrap();
        assert_eq!(len, 5);

        // SETBIT 位偏移越 2^32-1 → 拒绝（redis 同文案）
        let r2: Result<i64, _> = redis::cmd("SETBIT").arg("chg-b16-sb").arg(4294967296u64).arg(1).query(&mut con);
        assert!(r2.is_err(), "SETBIT 位偏移 2^32 应报错");
        let err2 = format!("{}", r2.unwrap_err());
        assert!(err2.contains("bit offset is not an integer"), "实测 {}", err2);

        // 合法位读写不受影响
        let _: i64 = redis::cmd("SETBIT").arg("chg-b16-sb").arg(7).arg(1).query(&mut con).unwrap();
        let bit: i64 = redis::cmd("GETBIT").arg("chg-b16-sb").arg(7).query(&mut con).unwrap();
        assert_eq!(bit, 1);

        let _: i64 = redis::cmd("DEL").arg("chg-b16-sr").arg("chg-b16-sb").query(&mut con).unwrap();
    }

    /// changelog 2026-12-16：B3 SCAN 族游标协议类型——redis 游标为 bulk string，
    /// 修前回 Integer（严格按类型解析的客户端会崩/死循环）；SCAN/HSCAN 同构同修
    #[test]
    fn test_scan_cursor_is_bulk_string() {
        let mut con = setup();
        let _: () = con.set("chg-b3-k1", "v").unwrap();
        let _: () = con.hset("chg-b3-h", "f", "v").unwrap();

        // 单页尽：游标回 "0"（bulk string 形态；修前 Integer 回复使 String 解析失败）
        let rv: (String, Vec<String>) = redis::cmd("SCAN").arg(0u64).arg("MATCH").arg("chg-b3-*").query(&mut con).unwrap();
        assert_eq!(rv.0, "0");

        // 多页分页：非零游标同样是 bulk string，且可回投续扫至尽
        for i in 0..15 { let _: () = con.set(&format!("chg-b3-p{}", i), "v").unwrap(); }
        let rv2: (String, Vec<String>) = redis::cmd("SCAN").arg(0u64).arg("MATCH").arg("chg-b3-p*").arg("COUNT").arg(10u64).query(&mut con).unwrap();
        assert_eq!(rv2.0, "10", "非零游标应为 bulk string \"10\"");
        let rv3: (String, Vec<String>) = redis::cmd("SCAN").arg(&rv2.0).arg("MATCH").arg("chg-b3-p*").arg("COUNT").arg(10u64).query(&mut con).unwrap();
        assert_eq!(rv3.0, "0");

        // HSCAN 同构
        let rv4: (String, Vec<String>) = redis::cmd("HSCAN").arg("chg-b3-h").arg(0u64).query(&mut con).unwrap();
        assert_eq!(rv4.0, "0");

        let _: i64 = redis::cmd("DEL").arg("chg-b3-k1").arg("chg-b3-h").query(&mut con).unwrap();
        for i in 0..15 { let _: i64 = redis::cmd("DEL").arg(&format!("chg-b3-p{}", i)).query(&mut con).unwrap(); }
    }

    /// changelog 2026-12-16：#3b INFO 四假值——uptime 修前误报自 1970 秒数（≈20775 天）、
    /// hz/config_file 硬编码假值、executable 硬编码假 Linux 路径 /rudis-server。
    /// 测试服以 --hz 13 --config test-rudis.conf 启动，断言据此钉死真实配置管道。
    #[test]
    fn test_info_reports_real_uptime_hz_config_executable() {
        let mut con = setup();
        let info: String = redis::cmd("INFO").arg("server").query(&mut con).unwrap();

        let mut uptime: u64 = 0;
        let mut hz = String::new();
        let mut configured_hz = String::new();
        let mut executable = String::new();
        let mut config_file = String::new();
        for line in info.lines() {
            if let Some(v) = line.strip_prefix("uptime_in_seconds:") { uptime = v.parse().unwrap_or(0); }
            if let Some(v) = line.strip_prefix("hz:") { hz = v.to_string(); }
            if let Some(v) = line.strip_prefix("configured_hz:") { configured_hz = v.to_string(); }
            if let Some(v) = line.strip_prefix("executable:") { executable = v.to_string(); }
            if let Some(v) = line.strip_prefix("config_file:") { config_file = v.to_string(); }
        }

        // uptime：测试服刚起，必远小于 1 小时（修前≈17.9 亿秒）
        assert!(uptime < 3600, "uptime_in_seconds 应为真实运行时长，实测 {}s", uptime);
        // hz：等于启动参数 13（修前恒硬编码 10——此处钉死快照管道）
        assert_eq!(hz, "13", "hz 应等于启动配置 13，实测 {}", hz);
        assert_eq!(configured_hz, "13");
        // executable：真实二进制路径（修前恒 /rudis-server）
        assert!(executable.contains("rudis-server"), "executable 应为真实路径，实测 {}", executable);
        assert_ne!(executable, "/rudis-server");
        // config_file：等于启动参数（修前恒 rudis.conf）
        assert_eq!(config_file, "test-rudis.conf", "config_file 应等于启动配置，实测 {}", config_file);
    }

    /// changelog 2026-12-16：B17 相对 TTL 亚秒精度——锚点 as_secs()*1000 在乘法前截断，
    /// 本秒内已流逝的毫秒被抹掉：PEXPIRE 300 实际寿命 0~300ms 随机（常当场死 PTTL=-2）、
    /// EXPIRE 1 到手 TTL=0 立即被清。修后锚点取 as_millis，且 EXPIRE 出口改产 PEXPIREAT
    /// 绝对毫秒（防 ÷1000 floor 二次截断）。本用例同时是 test_pttl_command ~1% flake 的根因验证。
    #[test]
    fn test_relative_ttl_millisecond_precision() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-b17-pe").arg("chg-b17-ex").arg("chg-b17-setex")
            .arg("chg-b17-setexopt").arg("chg-b17-pexpireat").query(&mut con).unwrap();

        // ① PEXPIRE 300：亚秒 TTL 必须活着且寿命接近标称值（修前常 PTTL=-2 当场死）
        let _: () = con.set("chg-b17-pe", "v").unwrap();
        let _: () = con.pexpire("chg-b17-pe", 300).unwrap();
        let pttl: i64 = con.pttl("chg-b17-pe").unwrap();
        assert!(pttl > 150 && pttl <= 300, "PEXPIRE 300 后 PTTL 应在 (150,300]，实测 {}（B17 修前症状：≈0 或 -2）", pttl);

        // ② EXPIRE 1：秒级 TTL 不得因截断变 0（修前到手 TTL=0 立即被清）
        let _: () = con.set("chg-b17-ex", "v").unwrap();
        let _: () = con.expire("chg-b17-ex", 1).unwrap();
        let pttl: i64 = con.pttl("chg-b17-ex").unwrap();
        assert!(pttl > 500 && pttl <= 1000, "EXPIRE 1 后 PTTL 应在 (500,1000]，实测 {}", pttl);

        // ③ SETEX 与 SET EX：同层入口随锚点修正一并恢复满寿命
        let _: () = redis::cmd("SETEX").arg("chg-b17-setex").arg(2).arg("v").query(&mut con).unwrap();
        let pttl: i64 = con.pttl("chg-b17-setex").unwrap();
        assert!(pttl > 1500 && pttl <= 2000, "SETEX 2 后 PTTL 应在 (1500,2000]，实测 {}", pttl);

        let _: () = redis::cmd("SET").arg("chg-b17-setexopt").arg("v2").arg("EX").arg(2).query(&mut con).unwrap();
        let pttl: i64 = con.pttl("chg-b17-setexopt").unwrap();
        assert!(pttl > 1500 && pttl <= 2000, "SET EX 2 后 PTTL 应在 (1500,2000]，实测 {}", pttl);

        // ④ EXPIREAT/PEXPIREAT 直通路径回归：绝对值不经本层换算，行为零变化
        let _: () = con.set("chg-b17-pexpireat", "v").unwrap();
        let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let _: i64 = redis::cmd("PEXPIREAT").arg("chg-b17-pexpireat").arg(now_ms + 5000).query(&mut con).unwrap();
        let pttl: i64 = con.pttl("chg-b17-pexpireat").unwrap();
        assert!(pttl > 3000 && pttl <= 5000, "PEXPIREAT 直通后 PTTL 应在 (3000,5000]，实测 {}", pttl);
    }

    /// 测试服务器子进程的真实 PID（供 INFO process_id 断言用）
    fn server_pid() -> u32 {
        ensure_server_started();
        SERVER.lock().unwrap().as_ref().map(|c| c.id()).unwrap_or(0)
    }

    /// changelog 2026-12-14：INFO 回归真实版本号与进程 PID
    /// redis_version 必须等于本 crate 版本（env! 编译期注入），process_id 必须等于
    /// 测试服务器子进程的 OS 真实 PID（修复前恒报 0.1.0 / 0）
    #[test]
    fn test_info_reports_real_version_and_pid() {
        let mut con = setup();
        let info: String = redis::cmd("INFO").arg("server").query(&mut con).unwrap();

        let mut version = String::new();
        let mut pid = String::new();
        for line in info.lines() {
            if let Some(v) = line.strip_prefix("redis_version:") {
                version = v.to_string();
            }
            if let Some(p) = line.strip_prefix("process_id:") {
                pid = p.to_string();
            }
        }

        assert_eq!(version, env!("CARGO_PKG_VERSION"), "redis_version 应与 Cargo.toml 版本一致");
        assert_ne!(pid, "0", "process_id 不应再是硬编码 0");
        assert_eq!(pid, server_pid().to_string(), "process_id 应等于服务器子进程的真实 OS PID");
    }

    /// changelog 2026-12-13：RENAME/RENAMENX 随键搬迁 TTL（含 12-12 的 RENAME 错误回复）
    #[test]
    fn test_rename_moves_ttl() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-rn-a").arg("chg-rn-b").arg("chg-rn-c").arg("chg-rn-d").arg("chg-rn-same").query(&mut con).unwrap();

        // ① TTL 随键整体搬家
        let _: () = con.set("chg-rn-a", "v").unwrap();
        let _: () = con.expire("chg-rn-a", 100).unwrap();
        let _: () = con.rename("chg-rn-a", "chg-rn-b").unwrap();
        let ttl_b: i64 = con.ttl("chg-rn-b").unwrap();
        assert!(ttl_b > 90 && ttl_b <= 100, "目标键应继承源键 TTL（实测 {}）", ttl_b);
        let ttl_old: i64 = con.ttl("chg-rn-a").unwrap();
        assert_eq!(ttl_old, -2, "源键应已消亡");

        // ② 同键 RENAME 保持 TTL（修前会被清成 -1 变永久）
        let _: () = con.set("chg-rn-same", "v").unwrap();
        let _: () = con.expire("chg-rn-same", 100).unwrap();
        let _: () = con.rename("chg-rn-same", "chg-rn-same").unwrap();
        let ttl_same: i64 = con.ttl("chg-rn-same").unwrap();
        assert!(ttl_same > 90 && ttl_same <= 100, "同键 RENAME 后 TTL 不应丢失（实测 {}）", ttl_same);

        // ③ RENAMENX 目标已存在：拒绝移动，两侧原样
        let _: () = con.set("chg-rn-c", "v").unwrap();
        let _: () = con.set("chg-rn-d", "w").unwrap();
        let _: () = con.expire("chg-rn-c", 100).unwrap();
        let renamenx: i64 = redis::cmd("RENAMENX").arg("chg-rn-c").arg("chg-rn-d").query(&mut con).unwrap();
        assert_eq!(renamenx, 0, "目标存在时 RENAMENX 应返回 0");
        let ttl_c: i64 = con.ttl("chg-rn-c").unwrap();
        assert!(ttl_c > 90 && ttl_c <= 100, "拒绝移动后源键 TTL 应原样保留");

        // ④ 缺键错误回复（12-12：RENAME error reply fixed）
        let err = redis::cmd("RENAME").arg("chg-rn-nope1").arg("chg-rn-nope2")
            .query::<String>(&mut con).unwrap_err();
        assert!(format!("{}", err).contains("no such key"), "实际错误: {}", err);
    }

    /// changelog 2026-12-13：容器删空即删键（幽灵空键清除）
    /// 覆盖 B19 修复的九处命令点中的全部七个命令族
    #[test]
    fn test_empty_container_deletes_key() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-gh").arg("chg-gs").arg("chg-gl").arg("chg-gz").arg("chg-gs1").arg("chg-gs2").arg("chg-gl2").arg("chg-gl3").query(&mut con).unwrap();

        // hash：HDEL 删最后字段
        let _: () = con.hset("chg-gh", "f", "v").unwrap();
        let hd: i64 = con.hdel("chg-gh", "f").unwrap();
        assert_eq!(hd, 1);
        let ex: bool = con.exists("chg-gh").unwrap();
        assert_eq!(ex, false, "hash 删空后键应消亡");

        // set：SREM 删最后成员
        let _: () = con.sadd("chg-gs", "m").unwrap();
        let sr: i64 = con.srem("chg-gs", "m").unwrap();
        assert_eq!(sr, 1);
        let ex: bool = con.exists("chg-gs").unwrap();
        assert_eq!(ex, false, "set 删空后键应消亡");

        // list：LPOP 弹空
        let _: () = con.rpush("chg-gl", &["a"]).unwrap();
        let lp: Option<String> = con.lpop("chg-gl", None).unwrap();
        assert_eq!(lp, Some("a".to_string()));
        let ex: bool = con.exists("chg-gl").unwrap();
        assert_eq!(ex, false, "list 弹空后键应消亡");

        // zset：ZREM 删最后成员
        let _: () = con.zadd("chg-gz", "m", 1.0).unwrap();
        let zr: i64 = con.zrem("chg-gz", "m").unwrap();
        assert_eq!(zr, 1);
        let ex: bool = con.exists("chg-gz").unwrap();
        assert_eq!(ex, false, "zset 删空后键应消亡");

        // SMOVE 搬空源
        let _: () = con.sadd("chg-gs1", "a").unwrap();
        let _: () = con.sadd("chg-gs2", "b").unwrap();
        let mv: bool = con.smove("chg-gs1", "chg-gs2", "a").unwrap();
        assert!(mv);
        let ex: bool = con.exists("chg-gs1").unwrap();
        assert_eq!(ex, false, "SMOVE 搬空后源键应消亡");

        // LREM 清空
        let _: () = con.rpush("chg-gl2", &["a", "b"]).unwrap();
        let r1: i64 = con.lrem("chg-gl2", 0, "a").unwrap();
        let r2: i64 = con.lrem("chg-gl2", 0, "b").unwrap();
        assert_eq!(r1 + r2, 2);
        let ex: bool = con.exists("chg-gl2").unwrap();
        assert_eq!(ex, false, "LREM 清空后键应消亡");

        // LTRIM 裁到空区间
        let _: () = con.rpush("chg-gl3", &["a", "b"]).unwrap();
        let _: () = con.ltrim("chg-gl3", 5, 10).unwrap();
        let ex: bool = con.exists("chg-gl3").unwrap();
        assert_eq!(ex, false, "LTRIM 裁空后键应消亡");
    }

    /// changelog 2026-12-13：事务队列期校验——坏命令当场报错并置脏，EXEC 整体 EXECABORT
    #[test]
    fn test_transaction_dirty_gate() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-txn-k").query(&mut con).unwrap();

        let _: () = redis::cmd("MULTI").query(&mut con).unwrap();
        // 参数个数错误的命令：入队期当场报错（修前回 +QUEUED）
        let err = redis::cmd("SET").arg("chg-txn-k").query::<String>(&mut con).unwrap_err();
        assert!(format!("{}", err).contains("wrong number of arguments"), "入队期应立即报错: {}", err);
        // 未知命令：同样当场报错
        let err2 = redis::cmd("NOSUCHCMD").arg("x").query::<String>(&mut con).unwrap_err();
        assert!(!format!("{}", err2).is_empty(), "未知命令入队期应立即报错");

        // 脏闸：EXEC 整体 EXECABORT（修前是 [err, OK] 部分执行）
        // redis-rs 会把 EXECABORT 类回复解析为专门的 ExecAbort 错误类型，文案为
        // "ExecAbort: Transaction discarded because of previous errors."
        let err3 = redis::cmd("EXEC").query::<Vec<String>>(&mut con).unwrap_err();
        let msg3 = format!("{}", err3);
        assert!(
            msg3.contains("Transaction discarded because of previous errors") || msg3.contains("EXECABORT"),
            "EXEC 应回 EXECABORT: {}", msg3
        );

        // 全或无：坏事务里的好命令不得偷跑写入
        let val: Option<String> = con.get("chg-txn-k").unwrap();
        assert_eq!(val, None, "EXECABORT 后键不应存在");

        // 事务态已清除：再 EXEC 回 ERR EXEC without MULTI
        let err4 = redis::cmd("EXEC").query::<Vec<String>>(&mut con).unwrap_err();
        assert!(format!("{}", err4).contains("EXEC without MULTI"), "实际错误: {}", err4);
    }

    /// changelog 2026-12-13 + 12-11：嵌套 MULTI 入队口拒绝不置脏，事务继续可用
    #[test]
    fn test_transaction_nested_rejected_then_ok() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-txn-ok").query(&mut con).unwrap();

        let _: () = redis::cmd("MULTI").query(&mut con).unwrap();
        // 嵌套 MULTI：当场拒绝（修前被静默入队）
        let err = redis::cmd("MULTI").query::<String>(&mut con).unwrap_err();
        assert!(!format!("{}", err).is_empty(), "嵌套 MULTI 应当场拒绝");
        // 未置脏：正常命令照常排队
        let queued: String = redis::cmd("SET").arg("chg-txn-ok").arg("v").query(&mut con).unwrap();
        assert_eq!(queued, "QUEUED");
        // EXEC 正常执行
        let exec: Vec<String> = redis::cmd("EXEC").query(&mut con).unwrap();
        assert_eq!(exec, vec!["OK".to_string()], "EXEC 应只含好命令的回复");
        let val: Option<String> = con.get("chg-txn-ok").unwrap();
        assert_eq!(val, Some("v".to_string()));
    }

    /// changelog 2026-12-13：HGETALL 缺键回空数组（修前回 nil）
    #[test]
    fn test_hgetall_missing_key_returns_empty() {
        let mut con = setup();
        let map: std::collections::HashMap<String, String> =
            redis::cmd("HGETALL").arg("chg-missing-hash").query(&mut con).unwrap();
        assert!(map.is_empty(), "缺键 HGETALL 应回空集合而非 nil");
    }

    /// changelog 2026-12-13：GETRANGE 缺键回空串（修前回 nil）
    #[test]
    fn test_getrange_missing_key_returns_empty_string() {
        let mut con = setup();
        let s: String = con.getrange("chg-missing-str", 0, -1).unwrap();
        assert_eq!(s, "", "缺键 GETRANGE 应回空串而非 nil");
    }

    /// changelog 2026-12-13：MGET 零参数应报参数错误（修前返回空数组）
    #[test]
    fn test_mget_requires_at_least_one_key() {
        let mut con = setup();
        let err = redis::cmd("MGET").query::<Vec<String>>(&mut con).unwrap_err();
        assert!(format!("{}", err).contains("wrong number of arguments"), "实际错误: {}", err);
    }

    /// changelog 2026-12-12：ZADD 支持 NX/XX/CH/INCR 选项
    #[test]
    fn test_zadd_options_nx_xx_ch_incr() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-zx").arg("chg-zn").arg("chg-zc").query(&mut con).unwrap();

        // XX：成员不存在时不新增、不建键
        let xx: i64 = redis::cmd("ZADD").arg("chg-zx").arg("XX").arg(1).arg("m").query(&mut con).unwrap();
        assert_eq!(xx, 0, "XX 对不存在的成员应返回 0");
        let ex: bool = con.exists("chg-zx").unwrap();
        assert_eq!(ex, false, "XX 不应创建键");

        // NX：成员已存在时不更新
        let _: () = con.zadd("chg-zn", "a", 1.0).unwrap();
        let nx: i64 = redis::cmd("ZADD").arg("chg-zn").arg("NX").arg(9).arg("a").query(&mut con).unwrap();
        assert_eq!(nx, 0, "NX 对已存在成员应返回 0");
        let score: f64 = con.zscore("chg-zn", "a").unwrap();
        assert_eq!(score, 1.0, "NX 拒绝后分数不应被更新");

        // CH：更新计数
        let _: () = con.zadd("chg-zc", "a", 1.0).unwrap();
        let ch: i64 = redis::cmd("ZADD").arg("chg-zc").arg("CH").arg(3).arg("a").query(&mut con).unwrap();
        assert_eq!(ch, 1, "CH 选项下更新应计数");
        let score2: f64 = con.zscore("chg-zc", "a").unwrap();
        assert_eq!(score2, 3.0);

        // INCR：返回递增后的新分数
        let incr: String = redis::cmd("ZADD").arg("chg-zc").arg("INCR").arg(2.5).arg("a").query(&mut con).unwrap();
        let new_score: f64 = incr.parse().unwrap();
        assert_eq!(new_score, 5.5, "INCR 应回新分数 3+2.5=5.5");
    }

    /// changelog 2026-12-12：EXISTS 多键计数（含缺键与重复键）
    #[test]
    fn test_exists_multiple_keys_count() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-ex-a").arg("chg-ex-b").query(&mut con).unwrap();
        let _: () = con.set("chg-ex-a", "v").unwrap();
        let _: () = con.set("chg-ex-b", "v").unwrap();

        // 存在 2 个、缺 1 个 → 2（修前计数错误）
        let n: i64 = redis::cmd("EXISTS").arg("chg-ex-a").arg("chg-ex-b").arg("chg-ex-none").query(&mut con).unwrap();
        assert_eq!(n, 2);

        // 重复键按出现次数计数（redis 语义）
        let dup: i64 = redis::cmd("EXISTS").arg("chg-ex-a").arg("chg-ex-a").query(&mut con).unwrap();
        assert_eq!(dup, 2);
    }

    /// changelog 2026-12-12：HSET 多字段语义（修复静默丢数据）
    #[test]
    fn test_hset_multiple_fields_no_silent_loss() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-hm").query(&mut con).unwrap();
        // 一次 HSET 写两个字段：返回新增字段数 2，且两个字段都必须真实写入（修前 f2 静默丢失）
        let n: i64 = redis::cmd("HSET").arg("chg-hm").arg("f1").arg("v1").arg("f2").arg("v2").query(&mut con).unwrap();
        assert_eq!(n, 2, "两个新字段的 HSET 应回 2");
        let v2: String = con.hget("chg-hm", "f2").unwrap();
        assert_eq!(v2, "v2", "第二个字段必须真实写入（静默丢数据回归）");

        // 混新旧：只计新增
        let n2: i64 = redis::cmd("HSET").arg("chg-hm").arg("f1").arg("v1b").arg("f3").arg("v3").query(&mut con).unwrap();
        assert_eq!(n2, 1, "仅 f3 是新字段");
        let v1: String = con.hget("chg-hm", "f1").unwrap();
        assert_eq!(v1, "v1b");
    }

    /// changelog 2026-12-12：PING 无参回 PONG、带参原样回显
    #[test]
    fn test_ping_echoes_message() {
        let mut con = setup();
        let pong: String = redis::cmd("PING").query(&mut con).unwrap();
        assert_eq!(pong, "PONG");
        let echo: String = redis::cmd("PING").arg("hello").query(&mut con).unwrap();
        assert_eq!(echo, "hello");
    }

    /// changelog 2026-12-12：INCR 家族溢出报错（修前回绕）
    #[test]
    fn test_incr_overflow_error() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-incr-max").query(&mut con).unwrap();
        let _: () = con.set("chg-incr-max", "9223372036854775807").unwrap();
        let err = redis::cmd("INCR").arg("chg-incr-max").query::<i64>(&mut con).unwrap_err();
        assert!(format!("{}", err).to_lowercase().contains("overflow"), "实际错误: {}", err);
        // 值不得被回绕改写
        let v: String = con.get("chg-incr-max").unwrap();
        assert_eq!(v, "9223372036854775807", "溢出错错后原值应保持");
    }

    /// changelog 2026-12-12：APPEND 对非字符串类型回 WRONGTYPE 类错误
    #[test]
    fn test_append_wrongtype_class() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-wt-list").query(&mut con).unwrap();
        let _: () = con.rpush("chg-wt-list", &["a"]).unwrap();
        let err = redis::cmd("APPEND").arg("chg-wt-list").arg("x").query::<i64>(&mut con).unwrap_err();
        assert!(format!("{}", err).contains("WRONGTYPE"), "实际错误: {}", err);
    }

    /// changelog 2026-12-12：SET/SETEX/PSETEX 拒绝零过期时间
    #[test]
    fn test_zero_expire_rejected() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-ze1").arg("chg-ze2").arg("chg-ze3").query(&mut con).unwrap();

        let e1 = redis::cmd("SET").arg("chg-ze1").arg("v").arg("EX").arg(0).query::<String>(&mut con).unwrap_err();
        assert!(format!("{}", e1).contains("invalid expire time"), "SET EX 0 实际错误: {}", e1);

        let e2 = redis::cmd("SETEX").arg("chg-ze2").arg(0).arg("v").query::<String>(&mut con).unwrap_err();
        assert!(format!("{}", e2).contains("invalid expire time"), "SETEX 0 实际错误: {}", e2);

        let e3 = redis::cmd("PSETEX").arg("chg-ze3").arg(0).arg("v").query::<String>(&mut con).unwrap_err();
        assert!(format!("{}", e3).contains("invalid expire time"), "PSETEX 0 实际错误: {}", e3);
    }

    /// changelog 2026-12-12：SET NX/XX 选项（防止选项被静默吞掉回归）
    #[test]
    fn test_set_nx_xx_options() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-nx-k").arg("chg-nx-k2").arg("chg-xx-missing").arg("chg-xx-k").query(&mut con).unwrap();

        // NX：键已存在 → nil，原值保持
        let _: () = con.set("chg-nx-k", "orig").unwrap();
        let nx: Option<String> = redis::cmd("SET").arg("chg-nx-k").arg("newv").arg("NX").query(&mut con).unwrap();
        assert_eq!(nx, None, "NX 对已存在键应回 nil");
        let v: String = con.get("chg-nx-k").unwrap();
        assert_eq!(v, "orig", "NX 拒绝后原值不得被覆盖（最狠的修前回归）");

        // NX：键不存在 → OK 写入
        let nx2: Option<String> = redis::cmd("SET").arg("chg-nx-k2").arg("v").arg("NX").query(&mut con).unwrap();
        assert_eq!(nx2, Some("OK".to_string()));

        // XX：键不存在 → nil 且不建键
        let xx: Option<String> = redis::cmd("SET").arg("chg-xx-missing").arg("v").arg("XX").query(&mut con).unwrap();
        assert_eq!(xx, None, "XX 对不存在的键应回 nil");
        let ex: bool = con.exists("chg-xx-missing").unwrap();
        assert_eq!(ex, false, "XX 不应创建键");

        // XX：键已存在 → OK 更新
        let _: () = con.set("chg-xx-k", "old").unwrap();
        let xx2: Option<String> = redis::cmd("SET").arg("chg-xx-k").arg("new").arg("XX").query(&mut con).unwrap();
        assert_eq!(xx2, Some("OK".to_string()));
        let v2: String = con.get("chg-xx-k").unwrap();
        assert_eq!(v2, "new");
    }

    /// changelog 2026-12-12：EXPIRE 家族回复类型（存在=1，缺键=0）
    #[test]
    fn test_expire_reply_types() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-exp-k").query(&mut con).unwrap();
        let _: () = con.set("chg-exp-k", "v").unwrap();
        let ok: i64 = con.expire("chg-exp-k", 100).unwrap();
        assert_eq!(ok, 1, "对存在键 EXPIRE 应回 1");
        let missing: i64 = con.expire("chg-exp-missing", 100).unwrap();
        assert_eq!(missing, 0, "对缺键 EXPIRE 应回 0");
    }

    /// B15 修复轮：ZADD 拒绝 nan 分数——投毒-击杀链源头封堵（±inf 合法保留）
    #[test]
    fn test_zadd_nan_rejected() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-nan-z").query(&mut con).unwrap();

        let err = redis::cmd("ZADD").arg("chg-nan-z").arg("nan").arg("g").query::<i64>(&mut con).unwrap_err();
        assert!(format!("{}", err).contains("value is not a valid float"), "实际错误: {}", err);
        let ex: bool = con.exists("chg-nan-z").unwrap();
        assert_eq!(ex, false, "nan 被拒后不应创建键");

        // 同门回归：±inf 是 redis 合法分数，必须保留；inf 入表后正常写入不受影响
        let inf: i64 = redis::cmd("ZADD").arg("chg-nan-z").arg("+inf").arg("i1").query(&mut con).unwrap();
        assert_eq!(inf, 1, "+inf 是 redis 合法分数，必须保留");
        let ninf: i64 = redis::cmd("ZADD").arg("chg-nan-z").arg("-inf").arg("i2").query(&mut con).unwrap();
        assert_eq!(ninf, 1);
        let ok: i64 = redis::cmd("ZADD").arg("chg-nan-z").arg(1).arg("n1").query(&mut con).unwrap();
        assert_eq!(ok, 1);
    }

    /// B15 修复轮：ZINCRBY 拒绝 nan 增量（修前该门表现为连接挂死无回复）
    #[test]
    fn test_zincrby_nan_rejected() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-nan-zi").query(&mut con).unwrap();

        let err = redis::cmd("ZINCRBY").arg("chg-nan-zi").arg("nan").arg("m").query::<f64>(&mut con).unwrap_err();
        assert!(format!("{}", err).contains("value is not a valid float"), "实际错误: {}", err);
        let ex: bool = con.exists("chg-nan-zi").unwrap();
        assert_eq!(ex, false, "nan 增量被拒后不应创建键");

        // 正常增量回归
        let v: f64 = con.zincr("chg-nan-zi", "m", 2.5).unwrap();
        assert_eq!(v, 2.5);
    }

    /// B15 修复轮：ZUNIONSTORE 拒绝 nan 权重（修前 NaN 乘积入目标跳表）
    #[test]
    fn test_zunionstore_nan_weight_rejected() {
        let mut con = setup();
        let _: i64 = redis::cmd("DEL").arg("chg-nan-s1").arg("chg-nan-s2").arg("chg-nan-dest").query(&mut con).unwrap();
        let _: () = con.zadd("chg-nan-s1", "a", 1.0).unwrap();
        let _: () = con.zadd("chg-nan-s2", "b", 2.0).unwrap();

        let err = redis::cmd("ZUNIONSTORE").arg("chg-nan-dest").arg(2)
            .arg("chg-nan-s1").arg("chg-nan-s2")
            .arg("WEIGHTS").arg(1).arg("nan")
            .query::<i64>(&mut con).unwrap_err();
        assert!(format!("{}", err).contains("weight value is not a float"), "实际错误: {}", err);
        let ex: bool = con.exists("chg-nan-dest").unwrap();
        assert_eq!(ex, false, "拒绝后不应创建目标键");
    }
}
