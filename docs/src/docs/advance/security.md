---
title: Security
titleTemplate: Advance
description: The Rudis security model and features
---

# Security

Security model and features in Rudis.

## Network security

Access to the Rudis port should be denied to everybody except trusted
clients on the network: servers running Rudis should only be directly
reachable by the machines running the applications that use Rudis.

In the common case of a single machine directly exposed to the internet —
for example a virtualized Linux instance (Linode, EC2, ...) — the Rudis
port should be firewalled to prevent outside access. Clients can still
reach Rudis through the loopback interface.

Rudis can be bound to a single interface by adding a line like the
following to the `rudis.conf` file:

```conf
bind 127.0.0.1
```

Failing to protect the Rudis port from the outside has a large security
impact because of the nature of Rudis. For instance, a single `FLUSHALL`
command from an external attacker can delete the whole data set.

## Authentication

The classic authentication method is enabled by editing the `rudis.conf`
file and providing a database password with the `requirepass` setting. All
clients then use this password.

When the setting is enabled, Rudis refuses any query from unauthenticated
clients. A client authenticates itself by sending the `AUTH` command
followed by the password:

```conf
requirepass 12345
```

The goal of the authentication layer is to optionally provide a layer of
redundancy: if firewalling or any other system protecting Rudis from
external attackers fails, an external client still cannot access the Rudis
instance without knowing the password.

Since the `AUTH` command — like every other Rudis command — is sent
unencrypted, it does not protect against an attacker with enough network
access to eavesdrop on the connection.
