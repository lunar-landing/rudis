# INFO

Returns server runtime information and statistics as a bulk string, with
one `field:value` pair per line and sections marked by `# Section` headers.

An optional `section` argument limits the output to a specific section:
`server`, `clients`, `memory`, `persistence`, `stats`, `replication`,
`cpu`, `commandstats` or `keyspace`.

## Syntax

```
INFO [section]
```

## Return

Bulk string reply: The requested server information.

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
