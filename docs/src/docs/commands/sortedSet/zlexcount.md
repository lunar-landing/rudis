# ZLEXCOUNT

Returns the number of elements in the sorted set stored at key whose
members fall between the lexicographical range `min` and `max`.

The `min` and `max` arguments follow lexicographical range syntax:

- `[member` — inclusive range starting at `member`
- `(member` — exclusive range, elements strictly greater (or less) than
  `member`
- `-` / `+` — the lowest / highest member respectively

## Syntax

```
ZLEXCOUNT key min max
```

## Return

Integer reply: The number of elements within the specified lexicographical
range.

## Examples

```
redis> ZADD myzset 0 "a" 0 "b" 0 "c" 0 "d" 0 "e"
(integer) 5
redis> ZLEXCOUNT myzset - +
(integer) 5
redis> ZLEXCOUNT myzset [b [d
(integer) 3
redis> ZLEXCOUNT myzset (b (d
(integer) 1
```
