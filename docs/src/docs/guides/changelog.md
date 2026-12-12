---
title: Changelogs
description: Changelogs of all Tachiyomi stable releases.
lastUpdated: false
editLink: false
prev: false
next: false
---

# Changelogs

Changelogs of all Rudis stable releases, which are also available [on GitHub](https://github.com/sleeprite/rudis/releases). Preview releases can be seen [on GitHub](https://github.com/sleeprite/rudis/releases).

## Maintenance updates (this repository)

The following maintenance fixes and adjustments were applied on top of v0.4.0 in this repository (lunarlanding/rudis), newest first.

### 2026-12-12

- **EXISTS multi-key counting fixed** —— EXISTS was previously implemented as single-key: only the first argument was parsed, extra keys in `EXISTS k1 k2` were silently dropped and the reply was always 1/0 based on the first key — inconsistent with Redis variadic semantics (returns the number of existing keys), breaking lock checks and batch existence predicates. Now collects all arguments and counts per key (aligned with Redis 2.8+ variadic semantics); two Exists construction sites inside MOVE adapted accordingly (`e20ce22`)
- **HSET multi-field semantics upgraded (fixes silent data loss)** —— HSET was stuck at the pre-Redis-4.0 single-field version: only one field/value pair was parsed and the rest silently dropped — measured `HSET h f1 v1 f2 v2` left f2/v2 unwritten (HLEN=1, data lost with no error) and always returned :1. Now upgraded to Redis 4.0+ variadic semantics: field/value pairs parsed with parity validation rejecting missing values, returning the number of newly created fields (overwrites not counted); HMSET unchanged (multi-field, returns +OK) (`e20ce22`)
- **PING echoes message** —— PING previously had no arguments and always returned +PONG. Now aligned with Redis two-state semantics: no argument → +PONG; with a message → echoes it back as a bulk string (`PING hello` → `"hello"`), plus arity validation (`PING a b` → wrong number of arguments); echo-based health probes such as redis-cli --latency work again (`e20ce22`)
- **INCR family overflow error** —— INCR/DECR/INCRBY/DECRBY/HINCRBY used bare i64 arithmetic: at the i64 boundary (±9223372036854775807) a release build silently wrapped the counter from max positive to min negative with no indication, corrupting every consumer of the counter. Now uses checked_add/checked_sub and replies `-ERR increment or decrement would overflow` preserving the original value (matching the explicit same-sign overflow check in Redis 5.0.14 t_string.c); the negation overflow in DECRBY's missing-key branch is fixed too (`0e9891d`)
- **APPEND reply length + WRONGTYPE class** —— APPEND always replied `+OK` (losing the post-append length, so clients doing length-based concat/truncate logic had nothing to work with); it now returns the post-append byte length as an integer (Unicode counted in bytes). Its wrong-type branch — the invented message `ERR wrong type for 'append' command` — is aligned to the standard `-WRONGTYPE Operation against a key holding the wrong kind of value` (a missed site from the 82-site unification due to differing text) (`0e9891d`)
- **Zero expire time rejected for SET/SETEX/PSETEX** —— `SET k v EX 0`, `SETEX k 0 v` and `PSETEX k 0 v` were accepted with `+OK`, and the key silently evaporated milliseconds later (a zero expiry almost always means the caller miscomputed the TTL; replying OK hides the bug); they now align with Redis and return `-ERR invalid expire time in set|setex|psetex`. The root cause had two layers: missing zero-value validation in command parsing, plus the session-level relative-expiry absolutization (absolutize_relative_expiry) rewriting `EX 0` into PXAT before parsing could see it — both fixed (zero-value checks added at parse layer; the preprocessor no longer rewrites ttl ≤ 0). The EXPIRE family's delete-on-zero/negative semantics are unaffected (`2c75784`)
- **RENAME error reply fixed** —— RENAME on a missing key made the client receive the internal debug string `-RecvError(())`: the `Result::Err` returned by the apply layer (whose message was the correct "ERR no such key") was dropped at the database task's consumption point, and the session — receiving no reply — sent the debug string of the failed oneshot channel instead, leaking internal implementation details with no semantic value. Err values from apply are now converted into a standard `-ERR` reply frame at the consumption point, a single fix covering every command whose apply returns `Result::Err` (consistent with the session-level batching CommandBatch branch) (`2c75784`)
- **SET NX/XX options restored** —— This was implemented back in 0.0.1 (`054fa2b`) but lost during the restructure; the rewritten SET silently ignored NX/XX: an existing key was still overwritten and a missing key still created, breaking the mutual exclusion that distributed locks depend on. Restored to Redis semantics: NX writes only when the key does not exist, XX writes only when it does; when the condition fails the reply is a nil bulk and nothing is written; passing both NX and XX returns `ERR syntax error` (`2c75784`)
- **EXPIRE family reply types and semantics** —— EXPIRE/PEXPIRE/EXPIREAT/PEXPIREAT always replied `+OK` (even for missing keys), so clients could not tell whether the expiry was applied; they now align with Redis and reply :1 (applied) / :0 (key missing); negative expiry and past timestamps no longer error but delete the key immediately and reply :1. Two derived defects fixed in the same pass: an EXPIRE on a missing key left a stale expiry record that killed the key when later recreated (ghost-key kill), and a plain SET after SETEX did not clear the TTL so the key vanished at the old deadline (GETSET's long-standing TODO included) (`2c75784`)
- **WRONGTYPE error class unified** —— 82 type-conflict error sites used the generic -ERR prefix or an invented "Type parsing error" message; they now return the standard `-WRONGTYPE Operation against a key holding the wrong kind of value`, matching `shared.wrongtypeerr` in Redis 5.0.14 source (server.c), across the string/list/hash/set/zset/geo/hyperloglog domains. Wrong-type operations are still rejected with zero side effects — only the error class and message changed (`2c75784`)
- **Benchmark baseline established** —— Added a zero-dependency load client `tools/bench.js` (14 scenarios × pipeline depth 1/16, 50 connections / 100k keys / 64-byte values) and established the performance baseline of the maintenance build: pipeline=1 spans 42k–62k ops/s with p99 < 2.5 ms across all scenarios; pipeline=16 peaks at 307k ops/s. The dominant bottleneck was located in the single-consumer-per-database design (≈0.47 µs queue round trip per command plus one write syscall per reply). Methodology and data: the [Performance Baseline](/docs/perf/benchmark) doc
- **Session-level batching verified (pending application)** —— Store commands are batched per read round, executed sequentially by the database task, and replies coalesced into a single write. 10/10 semantic smoke checks pass on an isolated worktree (same-packet transactions, same-batch auth, blocking wake-ups, AOF ordering); pipeline=16 GET 269k → 522k ops/s (+94%), HGET +103%, LRANGE +94%, pipeline=1 unchanged. Full diff and review material: `rudis-batch-code.html` at the repository root; pending approval before applying to the main tree. Design details: [Session-level Batching](/docs/perf/batch)

### 2026-12-11

- **SAVE / BGSAVE wired into the command dispatch table** —— Both commands were fully implemented but never registered in the parser, so clients always got `unknown command`; SAVE now persists immediately (via atomic replacement) and BGSAVE behaves the same as SAVE (`47dcb7d`)
- **maxclients default raised to 1024** —— The old value 3 filled up with two everyday clients; verified with a 1000-connection load test (all connections accepted in 0.5s, 1000/1000 PINGs answered, ~3.7MB extra memory), boundary rejection and recovery both verified (`7a5e9a0`)
- **Atomic RDB save** —— The old implementation truncated dump.rdb before serializing, so a crash at any step lost both the old and the new snapshot; now it serializes in memory, writes a same-directory temp file, calls sync_all, then renames over the target — at any crash point the file is either the old complete snapshot or the new one (`4539922`)
- **Graceful maxclients rejection** —— The old implementation wrote the rejection frame and immediately dropped the socket; unread command bytes left in the receive buffer triggered a kernel RST, so clients never actually received the error frame. Now it drains pending input, writes the error frame, sends FIN via shutdown, then drains again — clients read the message first and then see the connection close (`5a211f5`)
- **EXEC transaction propagation** —— Write commands submitted via MULTI/EXEC were never propagated to AOF or replicas: transaction data was silently lost on restart while the client had already received success replies. Every successfully executed write command in a transaction is now propagated after EXEC (AOF + replicas), and data survives restarts intact (`229d170`)
- **Absolute expiry timestamps** —— EXPIRE/PEXPIRE/SETEX/PSETEX/SET EX|PX were written to AOF as relative TTL commands, and replay re-applied them from the restart moment: expired keys resurrected and live keys had their TTL extended by the downtime. The parse layer now rewrites them to absolute timestamps (EXPIREAT/PEXPIREAT/SET..PXAT) — replay semantics depend only on the moment itself, so expired keys stay dead and live TTLs are exact (`229d170`)

### 2026-12-10

- **AOF propagation fixes** —— Write commands were missing from AOF (data lost on restart) and multi-DB replay could land keys in the wrong database; both fixed (`2a69a7f`)
- **Atomic write_frame** —— AOF frames are now buffered and written with a single write_all, eliminating torn frames left behind by crashes (`6cc88b1`)

---

<script setup>
import ChangelogsList from "@theme/components/ChangelogsList.vue";
</script>

<ChangelogsList />