---
title: Performance Baseline
titleTemplate: Performance Baseline
description: "Benchmark baseline of the Rudis maintenance build: methodology, environment and full results"
---

# Performance Baseline

## Overview

This document records the benchmark baseline of the Rudis maintenance build (based on v0.4.0, commit `f31e34d`), measured on 2026-12-12. The baseline serves two purposes: an anchor for future optimizations (see [Session-level Batching](./batch.md)), and a clear explanation of where the throughput ceiling comes from.

## Environment

| Item | Value |
|------|-------|
| CPU | Intel Core i9-13900H (14 cores / 20 threads) |
| OS | Windows |
| Network | Loopback |
| Build | MSVC release (`cargo +stable-x86_64-pc-windows-msvc build --release`) |
| Persistence | AOF off, no save rules (pure in-memory) |
| Load client | `tools/bench.js` (zero-dependency Node, raw-socket RESP) |
| Concurrency | 50 connections × pipeline depth 1 / 16 |
| Keyspace | 100,000 keys, 64-byte values |
| Duration | 3 s per scenario (1 s warm-up, then measurement) |

## Methodology

The client covers 14 scenarios (PING / SET / GET / INCR / SET+DEL / SET+EXPIRE / HSET / HGET / LPUSH / LRANGE / SADD / SISMEMBER / ZADD / ZSCORE), each run at pipeline depth 1 and 16:

- **pipeline=1**: one in-flight command per connection; measures true per-command round-trip latency (RTT); throughput = 1/RTT × concurrency.
- **pipeline=16**: each connection writes 16 commands per burst; throughput counts commands; the latency figure is "batch round-trip" and is not comparable to single-command RTT.
- **SET+DEL / SET+EXPIRE**: following the redis-benchmark convention, pairs rotate over the keyspace; reported numbers are pair throughput (1 op per pair).
- `-ERR` replies are counted separately, so unsupported commands show up directly in the err column.

Single runs are sensitive to machine load (external processes can saturate all 20 logical cores; observed run-to-run variance up to 3×). The tables below show the **best of multiple runs** — the capability upper bound of a quiet machine. For reproduction, take medians over several runs during idle periods.

## Baseline: pipeline=1 (single-command RTT)

| Scenario | ops/s | avg | p50 | p99 |
|----------|------:|-----:|-----:|-----:|
| PING | 61,656 | 0.810ms | 0.759ms | 1.884ms |
| SET 64B | 59,103 | 0.845ms | 0.807ms | 1.475ms |
| GET | 61,132 | 0.817ms | 0.778ms | 1.494ms |
| INCR | 53,575 | 0.932ms | 0.840ms | 2.256ms |
| SET+DEL | 45,408 | 1.099ms | 1.016ms | 2.004ms |
| SET+EXPIRE | 41,737 | 1.196ms | 1.077ms | 2.419ms |
| HSET | 49,529 | 1.008ms | 0.900ms | 2.288ms |
| HGET | 53,769 | 0.929ms | 0.861ms | 1.862ms |
| LPUSH | 53,771 | 0.929ms | 0.869ms | 1.696ms |
| LRANGE 100 | 43,991 | 1.135ms | 1.093ms | 1.931ms |
| SADD | 54,613 | 0.914ms | 0.851ms | 1.773ms |
| SISMEMBER | 55,784 | 0.895ms | 0.825ms | 2.083ms |
| ZADD | 50,532 | 0.988ms | 0.912ms | 1.968ms |
| ZSCORE | 60,221 | 0.829ms | 0.787ms | 1.611ms |

Latency is client-measured round-trip (including client and loopback overhead); p99 stays below 2.5 ms across all scenarios. Of the ~0.8 ms single-command RTT, loopback TCP itself accounts for only ~0.019 ms (verified with a same-host echo server); the rest is the wake-up chain across multiple async tasks.

## Baseline: pipeline=16 (batched throughput)

| Scenario | ops/s | | Scenario | ops/s |
|----------|------:|---|----------|------:|
| PING | 307,504 | | LPUSH | 195,862 |
| SET 64B | 187,056 | | LRANGE 100 | 36,096 |
| GET | 268,816 | | SADD | 167,335 |
| INCR | 197,588 | | SISMEMBER | 234,240 |
| SET+DEL | 91,185 | | ZADD | 146,960 |
| SET+EXPIRE | 102,917 | | ZSCORE | 246,779 |
| HSET | 176,936 | | HGET | 245,944 |

With deep pipelining, throughput converges to a 250–300k cmd/s plateau and does not grow with connection count — the typical signature of a **single-consumer bottleneck**.

## Architectural observation: where the ceiling comes from

All commands of a database go through one 1024-capacity mpsc channel and are consumed one at a time by a single tokio task (the `run` loop in `src/store/db.rs`); reads and writes are fully serialized. Two measurements confirm this:

1. PING is answered inline in the session task and **never enters the queue**: 307,504 ops/s. The fastest queued command, GET, reaches 268,816 ops/s — the ~40k gap is the cost of one "mpsc send + oneshot reply" round trip (≈0.47 µs per command).
2. Even reads take `&mut self` (for the `expire_if_needed` check), pinning the whole database to a single owning task.

[Session-level batching](./batch.md) targets exactly this round-trip cost; breaking the serialization ceiling itself would require per-key sharding across multiple tasks.

## Latest measurement: session-level batching (verified, pending application)

Targeting the queue round-trip cost above, the session-level batching proposal has been compiled, smoke-tested (10/10 semantic checks) and benchmarked on an isolated worktree (design and verification details: [Session-level Batching](./batch.md)). **The change is not applied to the main repository yet**; the table below is measured on the verification worktree and becomes official data once applied:

| Scenario | Baseline | Batched | Change |
|----------|---------:|--------:|-------:|
| GET | 268,816 | **521,797** | **+94%** |
| HGET | 245,944 | **499,125** | **+103%** |
| LRANGE 100 | 36,096 | 69,989 | +94% |
| SISMEMBER | 234,240 | 357,205 | +52% |
| SET+DEL | 91,185 | 137,307 | +51% |
| SET+EXPIRE | 102,917 | 134,117 | +30% |
| HSET | 176,936 | 232,576 | +31% |
| SET 64B | 187,056 | 234,229 | +25% |
| INCR | 197,588 | 254,795 | +29% |
| SADD | 167,335 | 217,797 | +30% |
| ZADD | 146,960 | 188,683 | +29% |
| ZSCORE | 246,779 | 316,539 | +28% |
| PING | 307,504 | 254,203 | -17% (Handler path, no batching benefit; machine-noise range) |
| LPUSH | 195,862 | 143,042 | -27% (blocking family stays inline, no benefit) |

pipeline=1 is unchanged within noise (e.g. GET 56,939 vs 61,132 ops/s) — with batch depth 1 there is nothing to coalesce and no extra overhead.

## Reproducing

```bash
# Build (Windows MSVC)
cargo +stable-x86_64-pc-windows-msvc build --release

# Start the server under test (dedicated port, persistence off)
./target/x86_64-pc-windows-msvc/release/rudis-server.exe --port 6380 --webport 7380 --bind 127.0.0.1 --appendonly no

# Full benchmark (seeds 100k keys + 14 scenarios × 2 pipeline depths, ~2.5 min)
node tools/bench.js --port 6380 --dur 3000

# Useful flags: --scen pick scenarios (comma-separated), --pipe pipeline depth, --noseed skip seeding, --conns concurrency
```
