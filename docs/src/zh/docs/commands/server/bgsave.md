# BGSAVE

请求将所有数据库保存到 RDB 快照文件，期间服务器可以继续处理客户端请
求。后台保存完成后返回持久化的记录数。

与 SAVE 一样写入 `dbfilename` 指定的 RDB 文件；区别在于 SAVE 会阻塞
客户端直到快照完成，而 BGSAVE 在后台完成保存工作。

## Syntax

```
BGSAVE
```

## Return

Integer reply: 写入 RDB 文件的记录数。

## Examples

```
redis> SET key1 "hello"
OK
redis> BGSAVE
(integer) 2
```
