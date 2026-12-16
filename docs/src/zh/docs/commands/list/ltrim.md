# LTRIM

将列表修剪为指定索引区间内的元素，区间外的元素都会被移除。`start` 和
`stop` 都是下标（从 0 开始），支持负数：`-1` 表示最后一个元素，`-2` 表示
倒数第二个元素，以此类推。

如果区间无效（例如 `start` 大于 `stop`，或区间整体越界），列表会被清空，
键随之删除。

`LPUSH` 配合 `LTRIM` 是常见的用法组合，可用于只保留列表中最近的 N 个
元素。

## Syntax

```
LTRIM key start stop
```

## Return

Simple string reply: `OK`。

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
