# BLPOP

BLPOP 是 LPOP 的阻塞版本。它按给定键的顺序，从第一个非空列表的表头弹出
元素。当所有列表都为空时，连接会阻塞等待，直到其他客户端向其中某个键推
入元素，或超时时间到达。

- `timeout` 为最长阻塞秒数，`0` 表示一直阻塞
- 返回值为包含键名和被弹出元素的二元素数组
- 超时后返回空值（null）

## Syntax

```
BLPOP key [key ...] timeout
```

## Return

Array reply: 由键名和被弹出元素组成的二元素数组；超时则返回空值。

## Examples

```
redis> RPUSH mylist "a" "b" "c"
(integer) 3
redis> BLPOP mylist 1
1) "mylist"
2) "a"
redis> EXISTS mylist2
(integer) 0
redis> BLPOP mylist2 1
(nil)
```

该命令也可作为简单的消息队列消费者使用：

```
# 终端 1 —— 消费者阻塞等待任务
redis> BLPOP queue 0

# 终端 2 —— 生产者推入任务
redis> LPUSH queue "task:1"
(integer) 1
```
