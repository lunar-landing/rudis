---
title: Replication
titleTemplate: Advanced
description: Rudis master-slave replication
---

# Replication

Rudis supports master-slave replication, allowing one or more replica nodes
to connect to a master node for data synchronization and high availability.

## Replication architecture

Rudis replication uses the classic master-slave architecture:

- **Master**: handles all write operations and propagates data changes to
  replicas
- **Slave (replica)**: receives data changes from the master and stays
  consistent with it

## Configuring the master

The master needs no special configuration — a Rudis instance is a master by
default.

## Configuring a replica

To make a Rudis instance a replica, specify the master's address and port in
the configuration file or on the command line.

### Configuration file

Add the following to `rudis.conf`:

```conf
# Make this node a replica of the given master
replicaof 127.0.0.1 6379
```

### Command line

Start Rudis with the command line option:

```bash
./rudis-server --replicaof 127.0.0.1 6379
```

## How replication works

The replication process involves the following steps:

1. **Connection**: the replica opens a TCP connection to the master
2. **Handshake**: the replica sends `PING` to verify the connection
3. **Configuration**: the replica sends `REPLCONF` to exchange settings
4. **Full sync**: the replica sends `PSYNC` to request a full resync
5. **RDB transfer**: the master generates an RDB snapshot and transfers it
   to the replica
6. **Incremental sync**: the master continuously propagates write commands
   to the replica

## Read-only replicas

To keep data consistent, Rudis replicas are forced into read-only mode and
reject write commands with an error.

## Replication commands

Rudis supports the following replication-related commands:

### REPLCONF

Configures replication parameters. The replica sends this command when
connecting to the master.

### PSYNC

Triggers data synchronization, in one of two modes:

- Full sync: `PSYNC ? -1`
- Incremental sync: `PSYNC <replicationid> <offset>`

## Replication states

A replica goes through the following states:

- `Connecting`: connecting to the master
- `Disconnected`: disconnected from the master
- `WaitPsync`: waiting for the PSYNC response
- `ReceivingRdb`: receiving the RDB file
- `Connected`: connected and synchronized

## Failure handling

When replication fails, Rudis automatically tries to reconnect. If the
master stays unreachable, the replica remains disconnected until the master
comes back.

## Use cases

Replication fits these scenarios:

1. **Data backup**: replicas act as hot backups of the data
2. **Read scaling**: spread read traffic across replicas to reduce load on
   the master
3. **High availability**: if the master fails, a replica can take over
4. **Geo distribution**: deploy replicas in different regions to serve
   nearby clients faster

## Notes

1. Replicas are strictly read-only and reject write commands
2. Replication can lag briefly; avoid it for scenarios that require strict
   consistency
3. Unstable networks may interrupt syncing — monitor the replication state
4. Replica data depends on the master; losing master data affects replicas
