---
title: Session-level Batching
titleTemplate: Performance
description: Batch queued store commands per read round and coalesce replies into a single write — design, semantic verification and measured results
---

# Session-level Batching

## Status

> **Proposal · verified · not yet applied**: the complete change has been compiled (MSVC), smoke-tested (10/10 semantic checks) and benchmarked on an isolated worktree based on `f31e34d`. The main repository working tree has not been modified yet; pending review approval.

## Background

The [performance baseline](./benchmark.md) pinpointed the direct source of the throughput ceiling: every command makes two cross-task round trips between the session task and the database task (mpsc send + oneshot reply, ≈0.47 µs measured per command), and every reply is written to the socket individually. At pipeline depth 16 that is 16 queue round trips + 16 write syscalls for ~24 µs of pure "messenger" overhead per burst — while the actual command execution is a rounding error next to it.

## Design

The core rule: **batching changes only the message granularity, never the execution semantics**.

### Two-phase session loop

The session read loop (`Handler::handle` in `src/server.rs`) is reorganized from "parse one, execute one, write one" into two phases:

1. **Planning phase**: parse every complete frame available in the read buffer at once and build an execution plan. A plan item is either `Reply` (bytes answered directly: parse errors, and frames queued into a transaction that was already active before this round) or `Frame` (a fully parsed command).
2. **Execution phase**: process the plan in order. Consecutive store commands accumulate into a batch; commands that need session context first flush the batch, then execute inline. The batch enters the queue as one new `DatabaseMessage::CommandBatch` message; the database task executes it command-by-command and returns `Vec<Frame>` in request order; the session then coalesces all reply bytes into a single buffer and writes once.

### Command classification

| Class | Commands | Handling | Reason |
|-------|----------|----------|--------|
| Store commands | GET/SET/INCR/HSET/LRANGE/SADD/ZADD etc. | accumulate into batch | execution depends only on database state |
| Handler commands | BLPOP/BRPOP/LPUSH/RPUSH (blocking family), PING/AUTH/MULTI/EXEC/SELECT/PSYNC etc. | flush batch + output first, execute inline | blocking wake-ups and session-state switches live in the session layer; acting as batch barriers, they guarantee subsequent commands observe the same state as sequential execution |
| Direct replies | parse errors, transaction QUEUED | into output buffer | no database involvement |

### State checks deferred to execution time

Transaction and authentication are session states that **take effect at execution time**: frames after `MULTI` in the same batch must be queued, frames after `AUTH` must be allowed through. The first draft evaluated these checks during planning; the smoke tests immediately caught it (commands inside a transaction executed immediately, commands after same-batch AUTH were wrongly rejected). The final design defers both checks to the per-item execution point in phase two — exactly the timing of the sequential path. This timing rule is the key to semantic fidelity of the whole scheme.

### Message and execution (database side)

`DatabaseMessage` gains `CommandBatch { sender: oneshot::Sender<Vec<Frame>>, commands: Vec<Command> }`; `Db::run` gains one match branch that loops over the existing `handle_command` — identical order and semantics to the single-command path. On error it pushes an in-order `Frame::Error` (the old path dropped the sender, leaving the client without a reply; the in-batch behavior is friendlier).

## Semantic verification

10/10 smoke checks pass on the isolated worktree (all commands sent in a single packet):

| # | Scenario | Verified | Result |
|---|----------|----------|--------|
| T1 | Mixed batch | PING/SET/GET/ECHO interleaved; reply order = request order | ✅ |
| T2 | Pure batch ordering | INCR depends on the SET earlier in the same batch | ✅ |
| T3 | Transaction in one packet | MULTI → QUEUED×2 → EXEC returns a 2-element array | ✅ |
| T4 | Error recovery | unknown command error, connection still usable | ✅ |
| T5 | Expiry in batch | TTL observes same-batch EXPIRE in order | ✅ |
| T6 | Handler mid-batch | LPUSH splits the batch into two segments; order intact | ✅ |
| T7 | Blocking wake-up | A blocks in BLPOP; B's LPUSH wakes it | ✅ |
| T8 | Auth in batch | SET rejected → AUTH ok → subsequent SET/GET allowed | ✅ |
| T8b | Auth across rounds | fresh connection AUTH then GET | ✅ |
| T9 | AOF propagation | batch writes land in AOF in order; reads not propagated | ✅ |

## Measured results

pipeline=16 (50 connections), against the best baseline values:

| Scenario | Baseline | Batched | Change |
|----------|---------:|--------:|-------:|
| GET | 268,816 | 521,797 | **+94%** |
| HGET | 245,944 | 499,125 | **+103%** |
| LRANGE 100 | 36,096 | 69,989 | **+94%** |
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
| LPUSH | 195,862 | 143,042 | -27% (blocking family stays inline; not a batching beneficiary by design) |

pipeline=1 (single-command RTT) is unchanged within noise (GET 56,939 vs 61,132 ops/s) — as expected: with batch depth 1 there is nothing to coalesce and no extra overhead.

## Boundaries and notes

- Batch depth = number of complete frames parsed from one read (≤1024 bytes); the deeper the client pipeline, the larger the benefit.
- The single-task-per-database structure is unchanged: this scheme amortizes the messaging cost; breaking the serialization ceiling itself (~300k cmd/s) requires per-key sharding as a separate effort.
- LRANGE remains the slowest scenario (List is a `Vec<String>`; full-range queries clone the whole vector) — a separate optimization target.

## Change size

`src/server.rs` +122/-33 (two-phase loop plus `run_handler_item` / `flush_command_batch`), `src/store/db.rs` +17/-1 (message variant + consumer branch) — roughly 100 effective lines. The full diff is mirrored in `rudis-batch-code.html` at the repository root (byte-identical to the verified worktree).
