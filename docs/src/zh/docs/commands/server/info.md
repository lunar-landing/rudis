# INFO

以块字符串返回服务器运行信息与统计，每行一条 `field:value`，并以
`# Section` 标记分区。

可选的 `section` 参数用于只输出指定分区：`server`、`clients`、
`memory`、`persistence`、`stats`、`replication`、`cpu`、`commandstats`
或 `keyspace`。

## Syntax

```
INFO [section]
```

## Return

Bulk string reply: 请求的服务器信息。

## Examples

```
redis> INFO server
# Server
redis_version:0.4.0
redis_git_sha1:00000000
redis_build_id:unknown
redis_mode:standalone
os:Rust
arch_bits:64
process_id:40252
...
redis> INFO keyspace
# Keyspace
db0:keys=2,expires=0
```
