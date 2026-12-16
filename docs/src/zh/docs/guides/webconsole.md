---
title: Web 控制台
titleTemplate: 指南
description: Rudis 内置 Web 控制台与 HTTP API 使用说明
---

# Web 控制台

Rudis 内置了 Web 控制台与 HTTP API，可用于查看统计信息、浏览键、编辑
值、执行命令和读取 AOF 日志——无需额外的客户端工具。

## 启用控制台

控制台默认监听 **7379** 端口，随服务一起启动。可在 `rudis.conf` 中配
置端口与登录凭据：

```conf
# Web 控制台端口
webport 7379

# 控制台登录凭据
webuser admin
webpass admin
```

::: danger
将控制台暴露给任何网络之前，请务必修改默认的 `admin` / `admin` 凭据。
JWT 签名密钥由这对凭据派生，弱口令会削弱所有已签发 token 的安全性。
:::

## 认证

除 `/api/login` 外的所有接口都需要 JWT Bearer Token。使用配置的凭据登
录：

```sh
curl -X POST http://127.0.0.1:7379/api/login \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "admin"}'
```

响应：

```json
{
  "success": true,
  "message": "登录成功",
  "token": "<JWT>",
  "expires_in": 86400
}
```

Token 有效期 24 小时。后续请求都在 `Authorization` 请求头中携带：

```sh
curl http://127.0.0.1:7379/api/stats \
  -H "Authorization: Bearer <token>"
```

## 接口列表

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/login` | 登录获取 JWT Token |
| GET | `/api/stats` | 服务器统计：键数、内存、数据库数量 |
| GET | `/api/databases` | 列出逻辑数据库 |
| GET | `/api/keys` | 列出键（`?db=0&pattern=*&type=string`） |
| GET | `/api/keys/:key` | 获取键的值与 TTL |
| POST | `/api/keys/:key` | 创建或更新键 |
| PUT | `/api/keys/:key/ttl` | 修改键的 TTL（秒） |
| DELETE | `/api/keys/:key` | 删除键 |
| POST | `/api/cli` | 执行 Rudis 命令 |
| GET | `/api/aof-logs` | 读取最近的 AOF 日志 |

所有键相关接口都支持 `db` 查询参数选择逻辑数据库（默认 `0`）。

### 服务器统计

```sh
curl http://127.0.0.1:7379/api/stats -H "Authorization: Bearer <token>"
```

```json
{
  "success": true,
  "data": {
    "connected_clients": 1,
    "total_keys": 2,
    "used_memory": 200,
    "used_memory_human": "200B",
    "databases": 16
  }
}
```

### 列出键

```sh
curl "http://127.0.0.1:7379/api/keys?db=0&pattern=user:*" \
  -H "Authorization: Bearer <token>"
```

### 写入键

字符串值使用 `value` 字段；哈希类型使用 `fields` 传递
`[field, value]` 对：

```sh
curl -X POST "http://127.0.0.1:7379/api/keys/greeting?db=0" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"value": "hello rudis"}'
```

```sh
curl -X POST "http://127.0.0.1:7379/api/keys/user:1?db=0" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"fields": [["name", "bailiang"], ["age", "18"]]}'
```

### 修改 TTL

```sh
curl -X PUT "http://127.0.0.1:7379/api/keys/greeting/ttl?db=0" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"ttl": 60}'
```

### 执行命令

CLI 接口可执行任意 Rudis 命令并返回结果：

```sh
curl -X POST "http://127.0.0.1:7379/api/cli" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"command": "GET greeting", "db": 0}'
```

### 读取 AOF 日志

```sh
curl "http://127.0.0.1:7379/api/aof-logs" \
  -H "Authorization: Bearer <token>"
```

## 安全说明

- 不要把控制台暴露在公网——像主端口一样做防火墙限制，或仅绑定回环地
  址
- 请求未加密，请在可信网络中使用，或通过带 TLS 的反向代理访问
- Token 使用 `webuser:webpass` 派生的密钥签名，轮换凭据会使所有已签发
  的 Token 失效
