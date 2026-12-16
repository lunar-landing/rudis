# DBSIZE

返回当前所选数据库中键的数量。

## Syntax

```
DBSIZE
```

## Return

Integer reply: 当前数据库中键的数量。

## Examples

```
redis> SET key1 "hello"
OK
redis> SET key2 "world"
OK
redis> DBSIZE
(integer) 2
redis> DEL key1
(integer) 1
redis> DBSIZE
(integer) 1
```
