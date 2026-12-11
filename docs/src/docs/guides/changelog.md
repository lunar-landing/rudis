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