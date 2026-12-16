---
title: Web Console
titleTemplate: Guides
description: The Rudis built-in web console and HTTP API
---

# Web Console

Rudis ships with a built-in web console and HTTP API for inspecting and
operating the database — viewing stats, browsing keys, editing values,
running commands and reading AOF logs, all without a separate client.

## Enabling the console

The console listens on port **7379** by default and starts together with
the server. Configure the port and credentials in `rudis.conf`:

```conf
# Web console port
webport 7379

# Console login credentials
webuser admin
webpass admin
```

::: danger
Change the default `admin` / `admin` credentials before exposing the
console to any network. The JWT signing secret is derived from these
credentials, so weak values weaken every issued token.
:::

## Authentication

All endpoints except `/api/login` require a JWT bearer token. Log in with
the configured credentials:

```sh
curl -X POST http://127.0.0.1:7379/api/login \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "admin"}'
```

Response:

```json
{
  "success": true,
  "message": "登录成功",
  "token": "<JWT>",
  "expires_in": 86400
}
```

The token is valid for 24 hours. Pass it in the `Authorization` header of
every subsequent request:

```sh
curl http://127.0.0.1:7379/api/stats \
  -H "Authorization: Bearer <token>"
```

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/login` | Log in, get a JWT token |
| GET | `/api/stats` | Server stats: keys, memory, databases |
| GET | `/api/databases` | List logical databases |
| GET | `/api/keys` | List keys (`?db=0&pattern=*&type=string`) |
| GET | `/api/keys/:key` | Get a key's value and TTL |
| POST | `/api/keys/:key` | Create or update a key |
| PUT | `/api/keys/:key/ttl` | Update a key's TTL (seconds) |
| DELETE | `/api/keys/:key` | Delete a key |
| POST | `/api/cli` | Execute a Rudis command |
| GET | `/api/aof-logs` | Read recent AOF log entries |

All key endpoints accept a `db` query parameter to select the logical
database (default `0`).

### Server stats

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

### Listing keys

```sh
curl "http://127.0.0.1:7379/api/keys?db=0&pattern=user:*" \
  -H "Authorization: Bearer <token>"
```

### Writing a key

For string values send `value`; for hashes send `fields` as
`[field, value]` pairs:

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

### Updating TTL

```sh
curl -X PUT "http://127.0.0.1:7379/api/keys/greeting/ttl?db=0" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"ttl": 60}'
```

### Executing commands

The CLI endpoint accepts any Rudis command and returns its result:

```sh
curl -X POST "http://127.0.0.1:7379/api/cli" \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"command": "GET greeting", "db": 0}'
```

### Reading AOF logs

```sh
curl "http://127.0.0.1:7379/api/aof-logs" \
  -H "Authorization: Bearer <token>"
```

## Security notes

- Keep the console off the public internet — firewall it like the main
  Rudis port, or bind it to loopback
- Requests are not encrypted; use it on trusted networks or wrap it in a
  reverse proxy with TLS
- Because tokens are signed with a secret derived from `webuser:webpass`,
  rotating the credentials invalidates all issued tokens
