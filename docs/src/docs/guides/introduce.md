---
title: Introduce
titleTemplate: Guides
description: Introduction to Rudis and its core features
---

# Introduce

Rudis is a high-performance, Redis-protocol-compatible key-value store
written in Rust. The project aims to take full advantage of Rust's memory
safety, zero-cost abstractions and high-concurrency capabilities to build a
fast database — delivering a high-performance, reliable and secure in-memory
storage solution while staying highly compatible with Redis clients.

## Architecture

The project is designed around thread isolation and message passing. Each
logical database gets an exclusive Tokio runtime thread, and threads
communicate through multi-producer single-consumer (MPSC) channels, which
completely avoids lock contention over shared memory. The main thread acts
as the gateway: it receives client requests, wraps each command into a
message based on routing information, and sends it through the MPSC channel
of the target database thread. Every database thread runs its own event
loop that processes all reads and writes for that database sequentially,
achieving lock-free in-memory data access, while asynchronous tasks handle
network I/O and blocking operations.

![alt text](image.png)

## Use cases

Rudis fits any scenario that needs fast reads and writes, including:

**Caching** — store hot data that is read often but changes rarely (product
info, user settings, headlines) in memory. Requests read from Rudis first
and fall back to the backend database on a miss, which cuts disk I/O and
database load while improving throughput and response times — especially
for high-concurrency web or app backends.

**Session storage** — in stateless web applications, keep user session
state (user ID, permissions, cart contents) in Rudis. After login, sessions
live as key-value entries, so any backend server can handle any request and
session state stays consistent across nodes, enabling horizontal scaling.

**Distributed locks** — thanks to its single-threaded execution model and
atomic operations, Rudis works well for distributed coordination. Create a
unique key with a timeout via `SETNX` or `SET` with options; multiple
processes compete for that key to gain exclusive access to a shared
resource (a database row, a file, a task), keeping data consistent.

## Roadmap

Follow the project on GitHub to see where it is heading:

If you are looking for a Redis-compatible key-value store with a modern
tech stack and strong performance, Rudis is worth a try. Development is
ongoing — contributions from the community are welcome.

<a href="https://github.com/sleeprite/rudis/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=sleeprite/rudis" />
</a>

## Star History

[![Star History Chart](https://api.star-history.com/svg?repos=sleeprite/rudis&type=Date)](https://www.star-history.com/#sleeprite/rudis&Date)
