# ZRANGE

Returns the specified range of elements in the sorted set stored at key.
Elements are ordered by score from lowest to highest (ties broken by member
order). Both `start` and `stop` are zero-based indices and support negative
values, where `-1` is the last element, `-2` the second to last, and so on.

The optional `WITHSCORES` modifier includes each element's score next to it
in the reply.

## Syntax

```
ZRANGE key start stop [WITHSCORES]
```

## Return

Array reply: The list of elements in the specified range, or pairs of
element and score when `WITHSCORES` is used.

## Examples

```
redis> ZADD myzset 1 "one" 2 "two" 3 "three"
(integer) 3
redis> ZRANGE myzset 0 -1
1) "one"
2) "two"
3) "three"
redis> ZRANGE myzset 1 2 WITHSCORES
1) "two"
2) "2"
3) "three"
4) "3"
redis> ZRANGE myzset 2 1
(empty list or set)
```
