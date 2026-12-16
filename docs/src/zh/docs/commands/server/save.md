# SAVE

同步将所有数据库保存到 RDB 快照文件（`dbfilename`，默认 `dump.rdb`），
命令会阻塞直到快照写入完成，并返回持久化的记录数。

Rudis 也会按 `save` 配置规则自动触发保存；BGSAVE 提供了非阻塞的替代
方式。

## Syntax

```
SAVE
```

## Return

Integer reply: 写入 RDB 文件的记录数。

## Examples

```
redis> SET key1 "hello"
OK
redis> SAVE
(integer) 2
```
