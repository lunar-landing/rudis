---
title: Server Commands
titleTemplate: Commands
description: Overview of Rudis server commands including DBSIZE, INFO, FLUSHALL, FLUSHDB, SAVE, and BGSAVE commands.
---

# Server Commands

Server commands let you inspect the database state, manage data lifecycle
and trigger persistence operations.

## Command List

<div class="command-cards">
  <a href="./server/dbsize" class="command-card">
    <div class="card-title">DBSIZE</div>
    <div class="card-description">Returns the number of keys in the current database</div>
  </a>
  <a href="./server/info" class="command-card">
    <div class="card-title">INFO</div>
    <div class="card-description">Returns server runtime information and statistics</div>
  </a>
  <a href="./server/flushall" class="command-card">
    <div class="card-title">FLUSHALL</div>
    <div class="card-description">Deletes all keys from all databases</div>
  </a>
  <a href="./server/flushdb" class="command-card">
    <div class="card-title">FLUSHDB</div>
    <div class="card-description">Deletes all keys from the current database</div>
  </a>
  <a href="./server/save" class="command-card">
    <div class="card-title">SAVE</div>
    <div class="card-description">Performs a synchronous RDB snapshot save</div>
  </a>
  <a href="./server/bgsave" class="command-card">
    <div class="card-title">BGSAVE</div>
    <div class="card-description">Performs an RDB snapshot save in the background</div>
  </a>
</div>

## Use Cases

Use INFO and DBSIZE for monitoring and health checks, FLUSHDB/FLUSHALL to
reset test environments, and SAVE/BGSAVE to persist snapshots on demand
before maintenance.

For detailed usage and parameters of each command, please refer to the
individual command documentation linked above.
