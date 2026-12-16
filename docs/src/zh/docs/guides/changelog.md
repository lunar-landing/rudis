---
title: Changelogs
description: Rudis release changelog.
lastUpdated: false
editLink: false
prev: false
next: false
---

# 更新日志

所有Rudis稳定版本的更新日志，也可以在[GitHub](https://github.com/sleeprite/rudis/releases)上获得。预览版可以在[GitHub](https://github.com/sleeprite/rudis/releases)上看到。

## 本仓库维护更新

以下为本仓库（lunarlanding/rudis）在 v0.4.0 基础上的维护性修复与调整，按时间倒序。2026-12-16 批次随 **0.5.0** 一并发布。

### 2026-12-16 · 随 0.5.0 发布

- **相对 TTL 保有毫秒精度** —— 相对过期绝对化预处理曾以整秒精度锚定「现在」（`as_secs()*1000`），静默削掉每个相对 TTL 的 0–999ms：`PEXPIRE k 300` 常态当场死（PTTL −2）、`EXPIRE k 1` 到手 TTL=0——SETEX / PSETEX / SET EX|PX 全走同一层，锁租约、限流窗口、短 TTL 缓存随机提前消失且任何日志都无痕。现锚点直读真实毫秒，EXPIRE 出口改产 PEXPIREAT 绝对毫秒（整秒 EXPIREAT 会二次 floor 截断：x+1.997s 截止 floor 成 x+1 只剩 3ms 寿命）。EXPIREAT/PEXPIREAT 直通、AOF 绝对语义、:1/:0 回复零变化；探针重放断言 PEXPIRE 300 → PTTL 299ms，test_pttl 用例（修前每次 ~1% 翻车、正是本缺陷可见症状）修后连跑零翻车（`f073fb4`）
- **KEYS/SCAN 模式引擎不再能击杀服务器** —— 模式翻译此前把裸 glob 直塞 `Regex::new().unwrap()`：无错误路径、元字符零转义、匹配无 `^$` 锚定——`KEYS a{b`、`KEYS (` 一条命令编译出非法正则即 panic 进 DB actor：进程活着、PING 照常回 PONG，所有读写挂死在「Channel closed」上，唯一恢复手段是重启。现翻译器把一切非 glob 元字符按字面量转义（redis 语义：`{ ( + .` 就是普通字符）、整键锚定（`KEYS b14` 不再子串误命中所有含 "b14" 的键）、仅对真正残缺的模式（未闭合的 `[...]`）回带内 `ERR value is not a valid Glob-style pattern` 并缓存编译结果。修前可击杀实例的 10 连崩溃向量轰炸后实例健康，23 条 pattern 与真实 redis-server 差分逐字节一致；SCAN MATCH 同款处理（`4485f18`）
- **SCAN 族游标改回 bulk string** —— SCAN/HSCAN/SSCAN/ZSCAN 的游标此前回 Integer，而 Redis 回 bulk string（`"0"`）：严格按类型解析游标的客户端会在本为取代 KEYS 而生的命令族上崩死或死循环。四处现统一回 bulk string，非零分页游标可正常回投续扫（`4485f18`）
- **SETRANGE/SETBIT/GETBIT 执行 Redis 尺寸上限** —— SETRANGE 此前接受任意偏移并按 offset+长度一次性分配：`SETRANGE k 4294967295 x` 分配 4GB 成功回 `:4294967296`（Redis 512MB 上限秒拒；实测负载相关首跑挂 ~240s）——等于把 OOM 手柄交给了任意客户端输入；SETBIT/GETBIT 同样缺 2^32−1 位偏移上限（512MB 位图约束）。现 SETRANGE 投影长度超 512MB 拒绝并回 `ERR string exceeds maximum allowed size (512MB)`，位偏移越 2^32−1 回标准 bit offset 错误；上限内读写零变化（`229e10d`）
- **INFO 回归真实 uptime/hz/executable/config_file** —— 版本/PID 修复后 Server 节仍有四假值：uptime 被算成自 1970 起的秒数（≈17.9 亿秒 / 20775 天「运行时长」——语义级 bug 而非占位）、hz/configured_hz 硬编码 `10` 而 `--hz` 本就可配、executable 指向虚构 Linux 路径 `/rudis-server`、config_file 硬编码。现 main() 启动即经 OnceLock 发布快照（配置+启动时刻）——刻意避免穿过 DB actor 分发改 apply 签名——INFO 回真实运行时长、所配 hz、`current_exe()` 真实路径与实际配置路径；测试以非默认 `--hz 13 --config test-rudis.conf` 钉死管道，硬编码巧合无法蒙混（`d1ad2fe`）

### 2026-12-14

- **INFO 回归真实版本号与进程 PID** —— `INFO server` 一直报硬编码的 `redis_version:0.1.0`（早期占位被冻结，而启动横幅一直正确读 `CARGO_PKG_VERSION`——同一个二进制自报两个版本）和硬编码的 `process_id:0`（PID 0 在 Windows 是系统空闲进程、Linux 是内核调度器，定义上不可能是 rudis 进程）。现 redis_version 改用编译期 `env!(CARGO_PKG_VERSION)`（此后版本 bump 自动跟进），process_id 读真实 OS pid；运行时探针断言 INFO 输出与 Cargo.toml 版本、进程实际 PID 逐字一致；全量回归 47/47 绿（`342fb73`）
- **发行包补齐 WebUI static 目录** —— build-release.ps1 此前只复制二进制与 rudis.conf，而 WebUI 页面从工作目录下的 `static/` 文件夹现读（`ServeDir::new("static")`）——历次发行 zip 的管理界面打开即 404，且无任何报错提示原因（仓库内提交的 0.4.0 包正带此缺陷；Docker 未中招是因为 Dockerfile 单独 COPY 了 static）。三个平台段（MSVC/GNU/musl）现统一递归复制 static；以真实二进制/配置/静态文件做打包模拟，断言产物 zip 含 exe + conf + static 三件齐全（`a907eff`）
- **命令执行 Err 回帧兜底** —— 命令执行返回 Err 时 handler 只往 stdout `println!` 一行——文案还是错的「Failed to receive」——从不给客户端回任何帧，同步 RESP 客户端会为一条永远不来的回复永久挂死；而紧邻上方的解析错误路径本就正确回帧，且今日所有命令面都到不了这个分支（各错误门都转带内帧），这也是那行敷衍 println 能存活至今的原因。现 Err 分支改 `log::error!` 记录细节并回通用 `ERR internal error`——细节留日志，调试串不漏进协议（`c2779c6`）
- **ZADD / ZINCRBY / ZUNIONSTORE 拒绝 nan 分数** —— `parse::<f64>` 能直接解析 "nan"，而 NaN 分数与任何值比较均为 false（IEEE754 无序性），入跳表即毒化：`ZADD z nan g` 投毒看似无害（`:1`、ZSCORE 回 "NaN"），随后向同一集合任意一笔插入即击杀 DB actor、实例僵尸化直到重启（修前实测复现：`-RecvError(())` 以 RESP 错误帧泄漏）。三扇入口门现于解析期拒绝 NaN，复用 redis 自家错误文案——ZADD score、ZINCRBY increment、ZUNION/ZINTER 权重；±inf 仍是合法分数（探针实测安全）。修后探针重放：三门全部干净回错、投毒不可构造、实例全程健康（`e3f9077`）

### 2026-12-13

- **cargo test 测试服 web 端口隔离** —— cargo test 拉起测试服只传 --port，内嵌 Web UI 恒绑默认端口 7379：本机有实例在跑即冲突（os error 10048），bind panic 又被 Stdio::null() 吞掉，测试框架只报「5 秒内启动失败」——整套 26/26 全红，看起来像产品级回归。现测试服补隔离 --webport 17379，stderr 落 target/test-server-stderr.log 便于诊断；全套件在有实例并行的机器上恢复全绿
- **RENAME/RENAMENX 随键搬迁 TTL** —— 过期时间独立成表，RENAME 只搬值：源键 TTL 静默丢失（不随键转移）、目标键残留旧 TTL（Redis 语义=目标被整体替换）、RENAME k k 甚至把 TTL 清成 -1 使键变永久——三个方向都与 Redis 键生命周期语义相反。现改为搬移前先摘源键过期记录、清除目标旧记录、再把记录挂到新键名下（对齐 renameGenericCommand）；RENAMENX 同构处理
- **容器删空即删键（幽灵空键清除）** —— Redis 对聚合类型（hash/set/zset/geo/list）删空即删键；rudis 把空容器留在键空间成为幽灵键：HDEL 删最后字段 / SREM 删最后成员 / ZREM / LPOP/RPOP 弹空 / SPOP 弹空 / SMOVE 搬空源 / LREM 清空 / LTRIM 裁到空区间后 EXISTS 仍=1——「键存在」不再等于「键有数据」，名字被占（同名重设吃 WRONGTYPE）、内存不回收。九处命令点现统一在容器删空后删键（走 db.remove 同步清过期登记）；回复语义（计数/弹出值）不变
- **事务队列期校验 + EXECABORT 脏闸** —— MULTI 此前对入队帧盲目照单全收（不解析）：参数个数错误的命令乃至未知命令都回 +QUEUED，EXEC 时照常执行剩余命令、回 [错误, OK] 混杂数组且好命令照常写入——破坏 Redis 事务「全或无」契约（按 Redis 语义写的转账事务，在 rudis 上可能出现一方扣款失败、另一方照常入账的部分写入）。嵌套 MULTI 同样入队成功、到 EXEC 才在结果数组里报错。现对齐真实 Redis 5.0.14 实测行为：入队期先解析——解析失败与未知命令当场报错（不再 QUEUED）并置会话脏标记；嵌套 MULTI 入队口拒绝且不置脏（事务继续）；脏标记下 EXEC 整体丢弃队列回 `-EXECABORT Transaction discarded because of previous errors.` 并清除事务态（随后再 EXEC 回 ERR EXEC without MULTI，与 Redis 一致）；WRONGTYPE 类键级错误保持执行期逐条报错、不置脏。六类场景对照真实 redis-server 逐字验证通过（`f71bb5e`）
- **HGETALL 缺键回复形状修复** —— `HGETALL nope` 此前回 nil（$-1）；Redis 把缺键当空哈希回空数组（*0）——集合读语义下缺键与空容器不可区分。现改回空数组，按 RESP 严格反序列化为 map 的客户端不再踩 null 路径；WebUI 哈希详情接口在「列表后键过期」竞态下也不再 500（`f71bb5e`）
- **GETRANGE 缺键回复形状修复** —— `GETRANGE nope 0 -1` 此前回 nil（$-1）；Redis 回空串（$0）——范围读里缺键与空值不可区分（不同于 GET 这类 nil 有意义的标量读）。现改回空 bulk 串（`f71bb5e`）
- **MGET 参数个数校验补齐** —— 裸 `MGET`（零键）此前回空数组，读起来像「这些键都不存在」，会掩盖调用方 bug（如意外为空的键列表）。现对齐 Redis 回 `ERR wrong number of arguments for 'mget' command`；MULTI 内的非法调用被新事务闸在入队期拒绝（EXECABORT），与 Redis 一致（`f71bb5e`）

### 2026-12-12

- **ZADD 支持 NX/XX/CH/INCR 选项** —— ZADD 此前不支持任何选项：解析层把选项当 score 位置解析，`ZADD z NX 1 a` 报 wrong number of arguments。现对齐 Redis 5 zaddGenericCommand：选项段大小写不敏感，NX=仅新增（已存在跳过）、XX=仅更新（不存在跳过）、CH=返回值口径改为新增+修改数（同分更新不计）、INCR=增量模式（返回加后的新分数，NX+已存在/XX+不存在回 null bulk）；NX 与 XX 同用报错，INCR 仅支持单对（`3ad6c5c`）
- **BGSAVE 回复文案对齐** —— BGSAVE 成功回复由 +OK 改为 +Background saving started（对齐 Redis server.c bgSaveCommand 的状态回复）（`3ad6c5c`）
- **EXISTS 多键计数修复** —— EXISTS 此前为单键实现：解析只取第一个参数，多键调用（`EXISTS k1 k2`）的后续参数被静默丢弃、恒按首键回 1/0，与 Redis 可变参数语义（返回存在的键个数）不符，依赖多键计数的锁检测/批量预判全部走错分支。现改为收全部参数逐键计数（对齐 Redis 2.8+ 可变参数语义）；MOVE 命令内部两处 Exists 构造点连带适配（`e20ce22`）
- **HSET 多字段语义升级（修复数据静默丢失）** —— HSET 此前停留在 Redis 4.0 之前的单字段版：只解析一对 field/value，多字段调用的后半被静默丢弃——实测 `HSET h f1 v1 f2 v2` 后 f2/v2 未写入（HLEN=1，数据丢失无任何报错）且恒回 :1。现升级为 Redis 4.0+ 可变参数语义：field/value 成对解析、奇偶校验拒绝缺参，返回新建字段个数（覆盖不计）；HMSET 保持多字段回 +OK 不变（`e20ce22`）
- **PING 带消息回显** —— PING 此前为无参实现恒回 +PONG。现对齐 Redis 两态语义：无参回 +PONG，带消息时原样回显 bulk（`PING hello` → `"hello"`），并补多参数校验（`PING a b` 报 wrong number）；redis-cli --latency 等「发送-回显比对」类健康探测恢复可用（`e20ce22`）
- **INCR 家族溢出报错** —— INCR/DECR/INCRBY/DECRBY/HINCRBY 五个计数命令此前用裸 i64 加减：计数器到 i64 边界（±9223372036854775807）再加减会静默回绕成负数（release 构建整数溢出不报错），计数器从最大正数瞬移到最小负数且无任何提示，依赖计数器的业务全被污染。现改用 checked_add/checked_sub，溢出时报 `-ERR increment or decrement would overflow` 并保留原值（对齐 Redis 5.0.14 t_string.c 的同号溢出显式预判）；DECRBY 缺键分支的取负溢出一并修复（`0e9891d`）
- **APPEND 回复长度 + WRONGTYPE 类别补漏** —— APPEND 此前一律回 +OK（追加后的长度信息丢失，按返回值做拼接/截断判断的客户端无从计算），现按 Redis 语义回追加后的字节长度（:N，Unicode 按字节计）；类型冲突分支的自造文案 `ERR wrong type for 'append' command` 补齐为标准 `-WRONGTYPE Operation against a key holding the wrong kind of value`（82 处统一时因文案不同被精确串替换漏掉的漏网点）（`0e9891d`）
- **SET/SETEX/PSETEX 零过期时间校验** —— `SET k v EX 0`、`SETEX k 0 v`、`PSETEX k 0 v` 此前被接受并回 +OK，键写入后在毫秒内静默蒸发（0 秒过期几乎必然是调用方 TTL 算错，报成功等于掩盖 bug）；现对齐 Redis 拒绝并回 `-ERR invalid expire time in set|setex|psetex`。根因有两层：命令解析层缺零值校验，且会话层的相对过期绝对化预处理（absolutize_relative_expiry）会把 `EX 0` 提前改写成 PXAT 绕过解析校验——两层都已修复（解析层补零值校验，预处理对 ttl≤0 不再改写）；EXPIRE 家族的 0/负值删键语义不受影响（`2c75784`）
- **RENAME 错误回复修复** —— 对不存在的键执行 RENAME 时，客户端会收到内部调试字符串 `-RecvError(())`：apply 层返回的 `Result::Err`（文案本为正确的 "ERR no such key"）在数据库任务消费点被直接丢弃，会话侧等不到回复，把 oneshot 通道失败的调试信息当作回复发出，内部实现细节泄漏且无语义信息。现统一在消费点把 apply 的 Err 转为标准 `-ERR` 回复帧正常回传，一处修复覆盖所有 apply 返回 `Result::Err` 的命令（与会话级合批 CommandBatch 分支处理一致）（`2c75784`）
- **SET NX/XX 选项修复** —— 该功能在 0.0.1 版实现过（`054fa2b`），restructure 重写时丢失；重写后的 SET 对 NX/XX 静默忽略：键已存在仍覆盖写入、键不存在仍创建，分布式锁等依赖 NX 的场景互斥语义失效。现按 Redis 语义恢复：NX=仅键不存在时写入、XX=仅键存在时写入，条件不满足回 nil bulk 不写入，NX 与 XX 同时给报 `ERR syntax error`（`2c75784`）
- **EXPIRE 家族回复类型与语义修复** —— EXPIRE/PEXPIRE/EXPIREAT/PEXPIREAT 此前一律回 +OK（键不存在也"成功"），客户端无法判断设置是否命中；现对齐 Redis 回 :1（成功）/ :0（键不存在）；负值过期与过去时间戳从报 -ERR 改为立即删键回 :1。同批修复两个衍生缺陷：给不存在的键设 EXPIRE 后，残留过期记录会误杀后续重建的同名键（幽灵键误杀）；SETEX 后普通 SET 不清除 TTL，键到旧期限凭空消失（GETSET 遗留的 TODO 一并落地）（`2c75784`）
- **WRONGTYPE 错误类别统一** —— 全库 82 处键类型冲突错误此前以 -ERR 前缀甚至自造的 "Type parsing error" 返回，现按 Redis 5.0.14 源码（server.c `shared.wrongtypeerr`）统一为 `-WRONGTYPE Operation against a key holding the wrong kind of value`，覆盖 string/list/hash/set/zset/geo/hyperloglog 全部类型域；类型冲突操作依旧拒绝且零副作用，仅错误类别与文案对齐（`2c75784`）
- **基准测试体系建立** —— 新增零依赖压测客户端 `tools/bench.js`（14 场景 × pipeline 1/16 两档，50 连接 / 10 万键 / 64B 值），建立维护版性能基线：pipeline=1 全场景 4.2万~6.2万 ops/s（p99 < 2.5ms），pipeline=16 峰值 30.7万 ops/s；定位主要卡点为每库单任务串行消费（每命令 ≈0.47µs 队列往返 + 每回复一次写系统调用），方法与数据见[性能基准](/zh/docs/perf/benchmark)文档
- **会话级合批（已撤回）** —— 存储命令按读轮打包进队、DB 任务逐条按序执行、回复合并单次写出；隔离副本 10 项语义冒烟全过（事务同包/认证同批/阻塞唤醒/AOF 顺序），pipeline=16 GET 26.9万→52.2万（+94%）、HGET +103%、LRANGE +94%，pipeline=1 无回退。**经决策撤回**——复杂度/行为面权衡后放弃，原型留档仓库根（`rudis-batch-code.html`），不应用主仓库

### 2026-12-11

- **SAVE / BGSAVE 命令接入分发表** —— 两个命令的实现早已存在，但未接入命令解析表，客户端发送时一直返回 unknown command；接线后 SAVE 立即落盘（走原子替换），BGSAVE 语义与 SAVE 相同（`47dcb7d`）
- **maxclients 默认值调整为 1024** —— 原值 3 日常使用即满员；1000 并发连接压测通过（0.5s 全部接入、全量 PING 1000/1000 响应、内存增加约 3.7MB），满员时拒绝帧与释放后恢复均验证正常（`7a5e9a0`）
- **RDB save 原子替换** —— 原实现先截断 dump.rdb 再序列化，任何一步崩溃都会导致新旧数据双份皆失；改为内存序列化 → 写同目录临时文件 → sync_all → rename 原子覆盖，任何时刻崩溃文件要么旧完整要么新完整（`4539922`）
- **maxclients 拒绝路径优雅关闭** —— 原实现写完拒绝帧直接关闭 socket，接收缓冲区残留的未读命令字节触发内核 RST，导致错误帧从未到达客户端；改为排干输入 → 写错误帧 → shutdown 发 FIN → 再排干，客户端先读到提示再见到连接关闭（`5a211f5`）
- **EXEC 事务传播修复** —— MULTI/EXEC 提交的写命令此前不进 AOF、也不同步从库，重启后事务数据静默丢失且客户端当时收到的是成功回执；现在事务内每条成功执行的写命令在 EXEC 后补传播（AOF + 从库），重启后完整恢复（`229d170`）
- **过期时间绝对化** —— EXPIRE/PEXPIRE/SETEX/PSETEX/SET EX|PX 此前以相对 TTL 原样写入 AOF，重启重放时重新计时：已过期的 key 复活、未过期的 TTL 被顺延停机时长；解析层现统一转换为绝对时间戳（EXPIREAT/PEXPIREAT/SET..PXAT），重放语义只取决于时刻本身——已过期不复活、未过期 TTL 精确（`229d170`）

### 2026-12-10

- **AOF 传播修复** —— 修复写命令不进 AOF 导致的重启数据丢失，以及多库重放串库问题（`2a69a7f`）
- **write_frame 原子单写** —— AOF 帧由多次 write_all 拼接改为缓冲后单次写入，消除进程崩溃可能留下的半截帧（`6cc88b1`）

---

<script setup>
import ChangelogsList from "@theme/components/ChangelogsList.vue";
</script>

<ChangelogsList />