# DBSIZE

Returns the number of keys in the currently selected database.

## Syntax

```
DBSIZE
```

## Return

Integer reply: The number of keys in the current database.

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
