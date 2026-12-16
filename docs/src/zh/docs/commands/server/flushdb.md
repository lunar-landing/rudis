# FLUSHDB

删除当前所选数据库中的全部键，其他数据库不受影响。

该命令很危险：它会清空当前数据库的所有键且无法恢复。执行前请确认数据
已备份或确实可以丢弃。

## Syntax

```
FLUSHDB
```

## Return

Simple string reply: `OK`。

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
