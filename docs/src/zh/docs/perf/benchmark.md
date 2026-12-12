---
title: 性能基准
titleTemplate: 性能基准
description: Rudis v0.4.0 维护版的基准性能基线：测试方法、环境与完整数据
---

# 性能基准

## 概述

本文档记录 Rudis 维护版（基于 v0.4.0，提交 `9d891f1`）的基准性能基线，测试完成于 2026-12-12。基线的两个用途：一是给后续优化提供对照锚点，二是把吞吐天花板的结构性原因定位清楚。

## 测试环境

| 项目 | 值 |
|------|-----|
| 处理器 | Intel Core i9-13900H（14 核 20 线程） |
| 操作系统 | Windows |
| 网络 | 回环（loopback） |
| 构建 | MSVC release（`cargo +stable-x86_64-pc-windows-msvc build --release`） |
| 持久化 | 关闭 AOF、无 save 规则（纯内存态） |
| 压测客户端 | `tools/bench.js`（Node 零依赖，原生 net 实现 RESP） |
| 并发 | 50 连接 × 流水线深度 1 / 16 |
| 键空间 | 100,000 键，值 64 字节 |
| 单轮时长 | 每场景 3 秒（1 秒预热后计数） |

## 测试方法

压测客户端覆盖 14 个场景（PING / SET / GET / INCR / SET+DEL / SET+EXPIRE / HSET / HGET / LPUSH / LRANGE / SADD / SISMEMBER / ZADD / ZSCORE），每场景在 pipeline=1 与 pipeline=16 两档下各跑一轮：

- **pipeline=1**：每连接同一时刻只有一条命令在途，统计的是每条命令的真实往返延迟（RTT），吞吐 = 延迟倒数 × 并发。
- **pipeline=16**：每连接一次发送 16 条命令，吞吐按命令计数；此档延迟统计为"批往返延迟"，与单条 RTT 不可比。
- **SET+DEL / SET+EXPIRE**：沿用 redis-benchmark 惯例，以 SET+DEL / SET+EXPIRE 配对轮转，报告值为"配对吞吐"（每对计 1 次）。
- 服务端回复中的 `-ERR` 单独计数，命令不被支持会直接暴露在 err 列。

单轮结果受机器负载影响明显（外部进程可将 20 逻辑核打满，单轮波动实测可达 3 倍），下表数值为**多轮测试取最优**，代表干净环境下的能力上界；复现时建议同机空闲时段多轮取中位。另一实测教训：pipeline=16 须**按场景分组短窗跑**（每组独立播种、单组控制在 ~20 秒内）——连续全套连跑约 90 秒后，后段场景吞吐会被系统干预压低一个数量级（LPUSH 实测 19.8万→2.3万），得到假性回退数据。

## 基线结果：pipeline=1（单条 RTT）

| 场景 | ops/s | avg | p50 | p99 |
|------|------:|-----:|-----:|-----:|
| PING | 65,280 | 0.765ms | 0.743ms | 1.294ms |
| SET 64B | 58,742 | 0.850ms | 0.822ms | 1.315ms |
| GET | 59,446 | 0.840ms | 0.811ms | 1.479ms |
| INCR | 56,894 | 0.878ms | 0.843ms | 1.399ms |
| SET+DEL | 45,271 | 1.103ms | 1.040ms | 1.823ms |
| SET+EXPIRE | 45,639 | 1.093ms | 1.034ms | 1.793ms |
| HSET | 53,937 | 0.926ms | 0.879ms | 1.669ms |
| HGET | 57,170 | 0.874ms | 0.817ms | 2.071ms |
| LPUSH | 53,248 | 0.938ms | 0.877ms | 1.732ms |
| LRANGE 100 | 39,381 | 1.268ms | 1.169ms | 2.784ms |
| SADD | 51,990 | 0.961ms | 0.895ms | 1.777ms |
| SISMEMBER | 58,183 | 0.858ms | 0.816ms | 1.556ms |
| ZADD | 51,012 | 0.979ms | 0.915ms | 1.793ms |
| ZSCORE | 57,136 | 0.874ms | 0.822ms | 1.640ms |

延迟为客户端测得的往返值（含客户端与回环开销），p99 全场景低于 2.8ms。单命令 0.8ms 量级的 RTT 中，TCP 回环本身仅占约 0.019ms（对照实验：同机 echo 服务实测），其余为多级异步任务的唤醒链成本。

## 基线结果：pipeline=16（批吞吐）

| 场景 | ops/s | | 场景 | ops/s |
|------|------:|---|------|------:|
| PING | 321,925 | | LPUSH | 171,152 |
| SET 64B | 193,408 | | LRANGE 100 | 27,259 |
| GET | 250,687 | | SADD | 180,193 |
| INCR | 203,737 | | SISMEMBER | 218,437 |
| SET+DEL | 106,932 | | ZADD | 126,011 |
| SET+EXPIRE | 101,837 | | ZSCORE | 172,688 |
| HSET | 178,358 | | HGET | 216,763 |

流水线放大后吞吐明显分层：不进队列的 PING 独居 32 万档，字符串操作在 19~25 万，集合/有序集合在 13~22 万，LRANGE 因回读整个 list 独居 2.7 万，且均不随连接数增长——这是**单消费者瓶颈的典型形状**。

## 架构观察：天花板的来源

每个数据库的所有命令经一条容量 1024 的 mpsc 队列，由单个 tokio 任务逐条消费（`src/store/db.rs` 的 `run` 循环），读写全部串行。两组实测数字互证：

1. PING 在会话层内联应答、**不进队列**，实测 321,925 ops/s；走队列最快的 GET 为 250,687 ops/s——差值约 7.1 万，即一次「mpsc 发送 + oneshot 回传」的往返成本（≈0.9µs/条）。
2. 连读操作也带 `&mut self`（为 `expire_if_needed` 过期检查），整个库被钉在单一所有权任务上。

若要突破串行天花板本身，则需要按 key 分片的多任务改造。


## 复现

```bash
# 编译（Windows MSVC）
cargo +stable-x86_64-pc-windows-msvc build --release

# 启动被测实例（独立端口，关闭持久化）
./target/release/rudis-server.exe --port 6380 --webport 7380 --bind 127.0.0.1 --appendonly no

# 跑基准：pipeline=1 全套连跑即可；pipeline=16 务必按场景分组跑（每组独立播种，见方法学说明）
node tools/bench.js --port 6380 --dur 3000 --pipe 1
node tools/bench.js --port 6380 --dur 3000 --pipe 16 --scen "PING,SET 64B,GET"

# 常用参数：--scen 选场景（逗号分隔）--pipe 选流水线档 --noseed 跳过播种 --conns 并发数
```
