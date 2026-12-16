# ZLEXCOUNT

返回有序集合中成员介于字典序区间 `min` 与 `max` 之间的元素数量。

`min` 和 `max` 遵循字典序区间语法：

- `[member` — 包含 `member` 的闭区间
- `(member` — 不包含 `member` 的开区间
- `-` / `+` — 分别表示最小 / 最大成员

## Syntax

```
ZLEXCOUNT key min max
```

## Return

Integer reply: 指定字典序区间内的元素数量。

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
