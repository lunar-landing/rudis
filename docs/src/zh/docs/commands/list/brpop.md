# BRPOP

BRPOP 是 RPOP 的阻塞版本。它按给定键的顺序，从第一个非空列表的表尾弹出
元素。当所有列表都为空时，连接会阻塞等待，直到其他客户端向其中某个键推
入元素，或超时时间到达。

- `timeout` 为最长阻塞秒数，`0` 表示一直阻塞
- 返回值为包含键名和被弹出元素的二元素数组
- 超时后返回空值（null）

## Syntax

```
BRPOP key [key ...] timeout
```

## Return

Array reply: 由键名和被弹出元素组成的二元素数组；超时则返回空值。

## Examples

```
redis> RPUSH mylist "a" "b" "c"
(integer) 3
redis> BRPOP mylist 1
1) "mylist"
2) "c"
redis> EXISTS mylist2
(integer) 0
redis> BRPOP mylist2 1
(nil)
```
