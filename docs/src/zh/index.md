---
title: 首页
layout: home

hero:
  name: Rudis
  text: 高性能内存数据库
  tagline: 基于 Rust 打造的 Redis 兼容键值数据库，无缝对接现有 Redis 客户端，内置持久化、事务与主从同步。
  image:
    light: /imgs/logo.png
    dark: /imgs/logo.png
    alt: Rudis
  actions:
    - theme: brand
      text: 快速开始
      link: /zh/docs/guides/install
    - theme: alt
      text: 为什么选择 Rudis
      link: /zh/docs/guides/introduce
    - theme: alt
      text: GitHub 仓库
      link: https://github.com/sleeprite/rudis


features:
  - title: 跨平台支持
    details: 兼容 Windows、Linux、macOS 系统，支持二进制、Docker 与源码编译多种部署方式。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-green-2)" xmlns="http://www.w3.org/2000/svg"><path d="M160-160v-80h110l-16-14q-52-46-73-105t-21-119q0-111 66.5-197.5T400-790v84q-72 26-116 88.5T240-478q0 45 17 87.5t53 78.5l10 10v-98h80v240H160Zm400-10v-84q72-26 116-88.5T720-482q0-45-17-87.5T650-648l-10-10v98h-80v-240h240v80H690l16 14q49 49 71.5 106.5T800-482q0 111-66.5 197.5T560-170Z"/></svg>
    link: /zh/docs/guides/install
    linkText: 安装指南
  - title: 多种数据结构
    details: 兼容字符串、列表、哈希、集合、有序集合、HyperLogLog、Geo 等数据结构，满足不同业务场景需求。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-yellow-2)" xmlns="http://www.w3.org/2000/svg"><path d="M352-120H200q-33 0-56.5-23.5T120-200v-152q48 0 84-30.5t36-77.5q0-47-36-77.5T120-568v-152q0-33 23.5-56.5T200-800h160q0-42 29-71t71-29q42 0 71 29t29 71h160q33 0 56.5 23.5T800-720v160q42 0 71 29t29 71q0 42-29 71t-71 29v160q0 33-23.5 56.5T720-120H568q0-50-31.5-85T460-240q-45 0-76.5 35T352-120Zm-152-80h85q24-66 77-93t98-27q45 0 98 27t77 93h85v-240h80q8 0 14-6t6-14q0-8-6-14t-14-6h-80v-240H480v-80q0-8-6-14t-14-6q-8 0-14 6t-6 14v80H200v88q54 20 87 67t33 105q0 57-33 104t-87 68v88Zm310-310Z"/></svg>
    link: /zh/docs/commands/key
    linkText: 浏览命令
  - title: 数据持久化
    details: 提供 RDB 快照与 AOF 追加日志双重机制，保障重启与故障后的数据安全。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-indigo-2)" xmlns="http://www.w3.org/2000/svg"><path d="M440-120v-240h80v80h320v80H520v80h-80Zm-320-80v-80h240v80H120Zm160-160v-80H120v-80h160v-80h80v240h-80Zm160-80v-80h400v80H440Zm160-160v-240h80v80h160v80H680v80h-80Zm-480-80v-80h400v80H120Z"/></svg>
    link: /zh/docs/advance/persistence
    linkText: 了解更多
  - title: 高性能
    details: 基于 Tokio 异步 I/O 与多线程存储，pipeline 模式最高可达 25 万 ops/s，p99 延迟低于 2.8 ms。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-purple-2)" xmlns="http://www.w3.org/2000/svg"><path d="M480-80q-83 0-156-31.5T197-197q-54-54-85.5-127T80-480q0-83 31.5-156T197-763q54-54 127-85.5T480-880q83 0 156 31.5T763-763q54 54 85.5 127T880-480q0 83-31.5 156T763-197q-54 54-127 85.5T480-80Zm0-400Zm-40 200q17 0 28.5-11.5T480-320v-80q0-17 11.5-28.5T520-440h80q17 0 28.5 11.5T640-400v80q0 17-11.5 28.5T600-280h-80Zm40-280q17 0 28.5-11.5T520-600v-80q0-17-11.5-28.5T480-720h-80q-17 0-28.5 11.5T360-680v80q0 17 11.5 28.5T400-560h80Z"/></svg>
    link: /zh/docs/perf/benchmark
    linkText: 性能基准
  - title: Docker 部署
    details: 提供容器化部署方式，一条命令启动 Rudis 实例，简化部署与运维。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-blue-2)" xmlns="http://www.w3.org/2000/svg"><path d="M200-120v-60h80v-20h-80v-60h80v-20h-80v-60h80v-20h-80v-60h80v-20h-80v-60h80v-20h-80v-60h80v-20h-80v-60h80v-20h-80v-60h240v60h-160v20h160v60h-160v20h160v60h-160v20h160v60h-160v20h160v60h-160v20h160v60h-160v20h160v60h-160v20h160v60H200Zm440-60h160v-60h-160v60Zm0-80h160v-60h-160v60Zm0-80h160v-60h-160v60Zm0-80h160v-60h-160v60Zm0-80h160v-60h-160v60Zm0-80h160v-60h-160v60Zm0-80h160v-60h-160v60Z"/></svg>
    link: /zh/docs/guides/install
    linkText: 了解更多
  - title: 协议兼容
    details: 兼容 RESP 协议规范，redis-cli 与现有 Redis 客户端无缝对接。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-teal-2)" xmlns="http://www.w3.org/2000/svg"><path d="M200-200v-80h560v80H200Zm0-160v-80h560v80H200Zm0-160v-80h560v80H200Zm0-160v-80h560v80H200Z"/></svg>
    link: /zh/docs/guides/protocolSpec
    linkText: 了解更多
  - title: 事务支持
    details: MULTI、EXEC、DISCARD 命令打包执行，保证一组操作的原子性与一致性。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-pink-2)" xmlns="http://www.w3.org/2000/svg"><path d="M240-80q-33 0-56.5-23.5T160-160v-400q0-33 23.5-56.5T240-640h40v-80q0-83 58.5-141.5T480-920q83 0 141.5 58.5T680-720v80h40q33 0 56.5 23.5T800-560v400q0 33-23.5 56.5T720-80H240Zm0-80h480v-400H240v400Zm240-120q-33 0-56.5-23.5T400-360q0-33 23.5-56.5T480-440q33 0 56.5 23.5T560-360q0 33-23.5 56.5T480-280ZM360-640h240v-80q0-50-35-85t-85-35q-50 0-85 35t-35 85v80Z"/></svg>
    link: /zh/docs/advance/transactions
    linkText: 了解更多
  - title: 主从同步
    details: 支持全量与增量同步、断线自动重连，从节点只读，可用于数据备份、读写分离与高可用。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-orange-2)" xmlns="http://www.w3.org/2000/svg"><path d="M440-120h80v-80h320v80h-80v80H520v-80h-80Zm-320 0h240v-80H120v80Zm160-160v-80H120v-80h160v-80h80v240h-80Zm160 0v-80h400v80H440Zm160-160v-240h80v80h160v80H680v80h-80Zm-480 0v-80h400v80H120Z"/></svg>
    link: /zh/docs/advance/replication
    linkText: 了解更多
  - title: 内置 Web 控制台
    details: 内置 JWT 认证的 HTTP API 与控制台，可对数据库进行日常查看与运维操作。
    icon: <svg height="24" width="24" viewBox="0 -960 960 960" fill="var(--vp-c-red-2)" xmlns="http://www.w3.org/2000/svg"><path d="M144-160v-720q0-33 23.5-56.5T224-960h512q33 0 56.5 23.5T816-880v720q0 33-23.5 56.5T736-80H224q-33 0-56.5-23.5T144-160Zm80-560h512v-160H224v160Zm0 240h512v-160H224v160Zm0 240h512v-160H224v160Zm80-520q17 0 28.5-11.5T344-680q0-17-11.5-28.5T304-720q-17 0-28.5 11.5T264-680q0 17 11.5 28.5T304-640Zm0 240q17 0 28.5-11.5T344-440q0-17-11.5-28.5T304-480q-17 0-28.5 11.5T264-440q0 17 11.5 28.5T304-400Zm0 240q17 0 28.5-11.5T344-200q0-17-11.5-28.5T304-240q-17 0-28.5 11.5T264-200q0 17 11.5 28.5T304-160Z"/></svg>
    link: /zh/docs/guides/configuration
    linkText: 了解更多

---

<div class="vp-doc home-doc">

<section class="hs">
<p class="eyebrow">快速开始</p>
<h2>几秒钟即可上手</h2>
<p class="hs-lead">一条 Docker 命令或一个二进制文件即可启动，用 redis-cli 直接对话——无需任何配置。</p>

<div class="home-term">
<div class="home-term-bar"><span class="term-dot term-dot--r"></span><span class="term-dot term-dot--y"></span><span class="term-dot term-dot--g"></span><span class="home-term-title">redis-cli — 127.0.0.1:6379</span></div>
<pre><code><span class="t-p">$</span> <span class="t-c">docker run -p 6379:6379 ghcr.io/sleeprite/rudis</span>
<span class="t-p">127.0.0.1:6379&gt;</span> <span class="t-c">PING</span>
<span class="t-ok">PONG</span>
<span class="t-p">127.0.0.1:6379&gt;</span> <span class="t-c">SET greeting "hello rudis"</span>
<span class="t-ok">OK</span>
<span class="t-p">127.0.0.1:6379&gt;</span> <span class="t-c">GET greeting</span>
<span class="t-str">"hello rudis"</span>
<span class="t-p">127.0.0.1:6379&gt;</span> <span class="t-c">EXPIRE greeting 60</span>
<span class="t-num">(integer) 1</span>
<span class="t-p">127.0.0.1:6379&gt;</span> <span class="t-c">TTL greeting</span>
<span class="t-num">(integer) 60</span>
<span class="t-p">127.0.0.1:6379&gt;</span> <span class="t-cursor"></span></code></pre>
</div>

<div class="path-row">
<div class="path-card"><div class="path-title">下载二进制</div><code>./rudis-server --port 6379</code></div>
<div class="path-card"><div class="path-title">源码编译</div><code>git clone https://github.com/sleeprite/rudis &amp;&amp; cargo run --release</code></div>
<div class="path-card"><div class="path-title">Windows</div><code>start rudis-server.exe --port 6379</code></div>
</div>

</section>

<section class="hs">
<p class="eyebrow">无缝兼容</p>
<h2>现有代码直接复用</h2>
<p class="hs-lead">Rudis 兼容 RESP 协议，主流 Redis 客户端库无需改造即可使用——不换 SDK，不改代码。</p>

::: tabs
==Go

```go
import "github.com/redis/go-redis/v9"

rdb := redis.NewClient(&redis.Options{Addr: "127.0.0.1:6379"})
rdb.Set(ctx, "key", "value", 0)
val, err := rdb.Get(ctx, "key").Result()
```

==Python

```python
import redis

r = redis.Redis(host='127.0.0.1', port=6379, db=0)
r.set('key', 'value')
val = r.get('key')
```

==Java

```java
try (Jedis jedis = new Jedis("127.0.0.1", 6379)) {
    jedis.set("key", "value");
    String value = jedis.get("key");
}
```

==Rust

```rust
let client = redis::Client::open("redis://127.0.0.1:6379/")?;
let mut con = client.get_connection()?;
redis::cmd("SET").arg("key").arg("value").execute(&mut con);
let value: String = redis::cmd("GET").arg("key").query(&mut con)?;
```

==PHP

```php
use Predis\Client;

$client = new Client([
    'scheme' => 'tcp',
    'host'   => '127.0.0.1',
    'port'   => 6379,
]);

$client->set('key', 'value');
$val = $client->get('key');
```

:::

<p class="hs-lead">Rust、Java、Go、PHP、Python 的完整示例见<a href="/zh/docs/guides/rust">客户端应用指南</a>。</p>
</section>

<section class="hs">
<p class="eyebrow">数据结构</p>
<h2>常用结构，开箱即用</h2>
<p class="hs-lead">七大结构、130+ 命令，覆盖 Redis 业务真正用到的能力面。</p>

<div class="ds-grid">
<a class="ds-card" href="/zh/docs/commands/string" style="--ds-c:#10b981"><span class="ds-badge">Aa</span><span class="ds-text"><span class="ds-name">字符串</span><span class="ds-desc">计数器、缓存、配置</span></span></a>
<a class="ds-card" href="/zh/docs/commands/list" style="--ds-c:#f59e0b"><span class="ds-badge">≡</span><span class="ds-text"><span class="ds-name">列表</span><span class="ds-desc">队列、信息流、时间线</span></span></a>
<a class="ds-card" href="/zh/docs/commands/hash" style="--ds-c:#8b5cf6"><span class="ds-badge">#</span><span class="ds-text"><span class="ds-name">哈希</span><span class="ds-desc">对象、用户资料</span></span></a>
<a class="ds-card" href="/zh/docs/commands/set" style="--ds-c:#ef4444"><span class="ds-badge">{ }</span><span class="ds-text"><span class="ds-name">集合</span><span class="ds-desc">标签、去重、社交关系</span></span></a>
<a class="ds-card" href="/zh/docs/commands/sortedSet" style="--ds-c:#3b82f6"><span class="ds-badge">#1</span><span class="ds-text"><span class="ds-name">有序集合</span><span class="ds-desc">排行榜、积分榜</span></span></a>
<a class="ds-card" href="/zh/docs/commands/hyperloglog" style="--ds-c:#14b8a6"><span class="ds-badge">∑</span><span class="ds-text"><span class="ds-name">HyperLogLog</span><span class="ds-desc">UV 统计、基数估算</span></span></a>
<a class="ds-card" href="/zh/docs/commands/geo" style="--ds-c:#ec4899"><span class="ds-badge">◎</span><span class="ds-text"><span class="ds-name">Geo</span><span class="ds-desc">附近搜索、位置服务</span></span></a>
</div>
</section>

<section class="hs">
<p class="eyebrow">性能基准</p>
<h2>快，是有数据的</h2>
<p class="hs-lead">全部数据来自 Rudis 性能基准测试——方法公开可复现，不是营销数字。</p>

<div class="bench-card">
<div class="bench-head">
<div class="bench-stat"><span class="bench-ico bench-ico--speed"><svg viewBox="0 0 24 24" fill="currentColor"><path d="M13 2 4.5 13.5H11L9.5 22 19 10h-6.5L13 2z"/></svg></span><span class="bench-stat-text"><b>321,925</b><small>峰值吞吐 ops/s · PING，pipeline = 16</small></span></div>
<div class="bench-stat"><span class="bench-ico bench-ico--scale"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17 17 7M7 7h10v10"/></svg></span><span class="bench-stat-text"><b>4.2&times;</b><small>GET 加速比 · pipeline = 16 对比 1</small></span></div>
<div class="bench-stat"><span class="bench-ico bench-ico--time"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="13" r="8"/><path d="M12 9v4l3 2M10 2h4"/></svg></span><span class="bench-stat-text"><b>&lt; 2.8 ms</b><small>p99 延迟 · 覆盖全部单命令场景</small></span></div>
</div>

<div class="bench-bars">
<div class="chart-row"><span class="chart-label">GET</span><span class="chart-track"><span class="chart-bar" style="width:100%"></span></span><span class="chart-val">250,687</span></div>
<div class="chart-row"><span class="chart-label">SISMEMBER</span><span class="chart-track"><span class="chart-bar" style="width:87%"></span></span><span class="chart-val">218,437</span></div>
<div class="chart-row"><span class="chart-label">HGET</span><span class="chart-track"><span class="chart-bar" style="width:86%"></span></span><span class="chart-val">216,763</span></div>
<div class="chart-row"><span class="chart-label">INCR</span><span class="chart-track"><span class="chart-bar" style="width:81%"></span></span><span class="chart-val">203,737</span></div>
<div class="chart-row"><span class="chart-label">HSET</span><span class="chart-track"><span class="chart-bar" style="width:71%"></span></span><span class="chart-val">178,358</span></div>
</div>
<div class="chart-caption">ops/s · pipeline = 16 · 排队命令前 5 名</div>
</div>

<p class="stat-note">i9-13900H · 本机回环 · 50 连接 · 关闭 AOF —— <a href="/zh/docs/perf/benchmark">完整方法论与结果</a></p>
</section>

<section class="hs">
<p class="eyebrow">开源共建</p>
<h2>在公开中生长</h2>
<p class="hs-lead">Rudis 基于 GPL-3.0 协议开源。欢迎 Star、提交 Issue 或贡献代码——任何形式的反馈都很重要。</p>

<div class="contrib"><img src="https://contrib.rocks/image?repo=sleeprite/rudis" alt="Rudis 贡献者" loading="lazy"></div>

<div class="pill-row">
<a class="pill" href="https://github.com/sleeprite/rudis">GitHub 仓库</a>
<a class="pill" href="https://github.com/sleeprite/rudis/issues">Issue 反馈</a>
<a class="pill" href="/zh/docs/guides/changelog">更新日志</a>
</div>
</section>

</div>