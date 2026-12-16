---
title: Performance Baseline
titleTemplate: Performance Baseline
description: "Benchmark baseline of the Rudis maintenance build: methodology, environment and full results"
---

# Performance Baseline

## Overview

This document records the benchmark baseline of the Rudis maintenance build (based on v0.4.0, commit `9d891f1`), measured on 2026-12-12. The baseline serves two purposes: an anchor for future optimizations, and a clear explanation of where the throughput ceiling comes from.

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

Single runs are sensitive to machine load (external processes can saturate all 20 logical cores; observed run-to-run variance up to 3×). The tables below show the **best of multiple runs** — the capability upper bound of a quiet machine. For reproduction, take medians over several runs during idle periods. Another lesson learned the hard way: pipeline=16 must be run **in small scenario groups** (fresh seed per group, ~20 s per group) — running the full suite continuously for ~90 s degrades the later scenarios by up to an order of magnitude (LPUSH measured 197,760 → 22,514), producing fake regressions.

## Baseline: pipeline=1 (single-command RTT)

| Scenario | ops/s | avg | p50 | p99 |
|----------|------:|-----:|-----:|-----:|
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

Latency is client-measured round-trip (including client and loopback overhead); p99 stays below 2.8 ms across all scenarios. Of the ~0.8 ms single-command RTT, loopback TCP itself accounts for only ~0.019 ms (verified with a same-host echo server); the rest is the wake-up chain across multiple async tasks.

## Baseline: pipeline=16 (batched throughput)

| Scenario | ops/s | | Scenario | ops/s |
|----------|------:|---|----------|------:|
| PING | 321,925 | | LPUSH | 171,152 |
| SET 64B | 193,408 | | LRANGE 100 | 27,259 |
| GET | 250,687 | | SADD | 180,193 |
| INCR | 203,737 | | SISMEMBER | 218,437 |
| SET+DEL | 106,932 | | ZADD | 126,011 |
| SET+EXPIRE | 101,837 | | ZSCORE | 172,688 |
| HSET | 178,358 | | HGET | 216,763 |

With deep pipelining, throughput clearly tiers: inline-answered PING alone sits at the 320k level, string operations at 190–250k, set/zset operations at 130–220k, and LRANGE (which reads back the whole list) alone at 27k — none growing with connection count, the typical signature of a **single-consumer bottleneck**.

## Architectural observation: where the ceiling comes from

All commands of a database go through one 1024-capacity mpsc channel and are consumed one at a time by a single tokio task (the `run` loop in `src/store/db.rs`); reads and writes are fully serialized. Two measurements confirm this:

1. PING is answered inline in the session task and **never enters the queue**: 321,925 ops/s. The fastest queued command, GET, reaches 250,687 ops/s — the ~71k gap is the cost of one "mpsc send + oneshot reply" round trip (≈0.9 µs per command).
2. Even reads take `&mut self` (for the `expire_if_needed` check), pinning the whole database to a single owning task.

Breaking the serialization ceiling itself would require per-key sharding across multiple tasks.

## Reproducing

```bash
# Build (Windows MSVC)
cargo +stable-x86_64-pc-windows-msvc build --release

# Start the server under test (dedicated port, persistence off)
./target/release/rudis-server.exe --port 6380 --webport 7380 --bind 127.0.0.1 --appendonly no

# Benchmark: pipeline=1 can run as one full suite; pipeline=16 must run in small groups (fresh seed per group, see Methodology)
node tools/bench.js --port 6380 --dur 3000 --pipe 1
node tools/bench.js --port 6380 --dur 3000 --pipe 16 --scen "PING,SET 64B,GET"

# Useful flags: --scen pick scenarios (comma-separated), --pipe pipeline depth, --noseed skip seeding, --conns concurrency
```
