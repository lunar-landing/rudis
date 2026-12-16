# FLUSHDB

Deletes all keys from the currently selected database. Keys in other
databases are not affected.

This command is dangerous: it removes every key in the current database and
cannot be undone. Make sure the data is backed up or truly disposable
before running it.

## Syntax

```
FLUSHDB
```

## Return

Simple string reply: `OK`.

## Examples

```
redis> SET key1 "hello"
OK
redis> SET key2 "world"
OK
redis> FLUSHDB
OK
redis> DBSIZE
(integer) 0
```
