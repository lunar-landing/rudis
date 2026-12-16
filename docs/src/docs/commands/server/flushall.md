# FLUSHALL

Deletes all keys from all databases of the running Rudis instance.

This command is dangerous: it removes every key in every database and
cannot be undone. Make sure the data is backed up or truly disposable
before running it.

## Syntax

```
FLUSHALL
```

## Return

Simple string reply: `OK`.

## Examples

```
redis> SELECT 0
OK
redis> SET key1 "hello"
OK
redis> SELECT 1
OK
redis> SET key2 "world"
OK
redis> FLUSHALL
OK
redis> DBSIZE
(integer) 0
redis> SELECT 0
OK
redis> DBSIZE
(integer) 0
```
