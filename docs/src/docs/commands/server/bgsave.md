# BGSAVE

Requests a snapshot save of all databases to the RDB snapshot file, letting
the server keep serving clients while the snapshot is generated. Returns
the number of persisted records once the background save completes.

Like SAVE, it writes the `dbfilename` RDB file; the difference is that
SAVE blocks the client for the whole snapshot, while BGSAVE performs the
work in the background.

## Syntax

```
BGSAVE
```

## Return

Integer reply: The number of records written to the RDB file.

## Examples

```
redis> SET key1 "hello"
OK
redis> BGSAVE
(integer) 2
```
