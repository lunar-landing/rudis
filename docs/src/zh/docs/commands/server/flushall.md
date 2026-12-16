# FLUSHALL

删除 Rudis 实例中所有数据库的全部键。

该命令很危险：它会清空所有数据库的所有键且无法恢复。执行前请确认数据
已备份或确实可以丢弃。

## Syntax

```
FLUSHALL
```

## Return

Simple string reply: `OK`。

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
