# LTRIM

Trims the list stored at key to the specified range of indices. Elements
outside the range are removed. Both `start` and `stop` are zero-based
indices and support negative values, where `-1` is the last element, `-2`
the second to last, and so on.

If the range is invalid (for example `start` greater than `stop`, or both
out of range), the list is emptied and the key is removed.

A common pattern is `LPUSH` combined with `LTRIM` to keep only the most
recent N elements of a list.

## Syntax

```
LTRIM key start stop
```

## Return

Simple string reply: `OK`.

## Examples

```
redis> RPUSH mylist "one" "two" "three" "four" "five"
(integer) 5
redis> LTRIM mylist 1 -1
OK
redis> LRANGE mylist 0 -1
1) "two"
2) "three"
3) "four"
4) "five"
redis> LTRIM mylist 100 200
OK
redis> EXISTS mylist
(integer) 0
```
