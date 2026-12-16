# SAVE

Performs a synchronous save of all databases to the RDB snapshot file
(`dbfilename`, `dump.rdb` by default). The command blocks the client until
the snapshot is written and returns the number of persisted records.

Rudis also triggers automatic saves according to the `save` configuration
rules, and BGSAVE offers a non-blocking alternative.

## Syntax

```
SAVE
```

## Return

Integer reply: The number of records written to the RDB file.

## Examples

```
redis> SET key1 "hello"
OK
redis> SAVE
(integer) 2
```
