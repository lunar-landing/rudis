---
title: Persistence
titleTemplate: Advance
description: How Rudis writes data to disk — RDB snapshots and AOF logs
---

# Persistence

How Rudis writes data to disk.

Persistence means writing data to durable storage such as a solid-state
disk (SSD). Rudis provides a range of persistence options to keep data safe
and recoverable.

## RDB snapshots

By default Rudis saves snapshots of the dataset to disk in a binary file
called `dump.rdb`. You can configure Rudis to save the dataset every N
seconds if at least M changes happened to the dataset.

For example, the following configuration makes Rudis automatically dump the
dataset to disk every 60 seconds if at least one key changed:

```conf
save 60 1
```

This strategy is known as snapshotting. The file name and location are
controlled with `dbfilename` (default `data/dump.rdb`):

```conf
dbfilename data/dump.rdb
```

The RDB file is a compact binary format: small to store and fast to load,
which makes it a good fit for backups and disaster recovery.

## AOF logs

The AOF (Append Only File) is an alternative, fully durable strategy. You
can enable it in the configuration file:

```conf
appendonly yes
```

From then on, every time Rudis receives a command that changes the dataset
(for example `SET`), it appends that command to the AOF file. When Rudis
restarts, it replays the AOF file to rebuild the state:

```conf
appendfilename data/dump.aof
```

By default data is persisted to `appendonly.aof` in the Rudis working
directory; change the location with the `appendfilename` setting. The AOF
file records every write operation, offering high data integrity for
scenarios with strict durability requirements.

### AOF sync policies

Rudis offers three AOF sync policies, configured with `appendfsync`:

- `always` — sync to disk on every write; safest, slowest
- `everysec` — sync once per second; balances performance and safety
- `no` — never sync explicitly, the OS decides when; fastest, least safe

The default is `everysec`, a good balance between performance and data
safety.

## Persistence configuration example

The following is a typical persistence configuration:

```conf
# RDB snapshot rules
# Snapshot if at least 1 key changed within 900 seconds
save 900 1
# Snapshot if at least 10 keys changed within 300 seconds
save 300 10
# Snapshot if at least 10000 keys changed within 60 seconds
save 60 10000

# RDB file name
dbfilename data/dump.rdb

# Enable AOF persistence
appendonly yes

# AOF file name
appendfilename data/dump.aof

# AOF sync policy
appendfsync everysec
```

Combining both mechanisms lets you find the right balance between
performance and data safety for your workload.
