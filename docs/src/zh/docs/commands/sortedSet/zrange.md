# ZRANGE

返回有序集合中指定索引区间的元素。元素按分数从低到高排列（分数相同时
按成员排序）。`start` 和 `stop` 都是下标（从 0 开始），支持负数：`-1`
表示最后一个元素，`-2` 表示倒数第二个元素，以此类推。

可选参数 `WITHSCORES` 会将每个元素的分数与成员一起返回。

## Syntax

```
ZRANGE key start stop [WITHSCORES]
```

## Return

Array reply: 指定区间内的元素列表；使用 `WITHSCORES` 时，成员与分数成对返回。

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
