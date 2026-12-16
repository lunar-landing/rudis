import type { DefaultTheme } from 'vitepress'

const sidebar: DefaultTheme.SidebarMulti = {
  "/docs/": enSidebar(),
  '/zh/docs/': zhSidebar()
}

function zhSidebar(): DefaultTheme.SidebarItem[] {
  return [
    {
      text: '快速开始',
      items: [
        {
          text: '介绍',
          link: '/zh/docs/guides/introduce',
        },
        {
          text: '安装',
          link: '/zh/docs/guides/install',
        },
        {
          text: '配置',
          link: '/zh/docs/guides/configuration',
        },
        {
          text: 'Web 控制台',
          link: '/zh/docs/guides/webconsole',
        },
        {
          text: '更新日志',
          link: '/zh/docs/guides/changelog',
        },
      ],
    },
    {
      text: '命令',
      items: [
        {
          text: '键',
          link: '/zh/docs/commands/key',
          collapsed: true,
          items: [
            {
              text: 'DEL',
              link: '/zh/docs/commands/key/del',
            },
            {
              text: 'EXISTS',
              link: '/zh/docs/commands/key/exists',
            },
            {
              text: 'EXPIRE',
              link: '/zh/docs/commands/key/expire',
            },
            {
              text: 'EXPIREAT',
              link: '/zh/docs/commands/key/expireat',
            },
            {
              text: 'KEYS',
              link: '/zh/docs/commands/key/keys',
            },
            {
              text: 'MOVE',
              link: '/zh/docs/commands/key/move',
            },
            {
              text: 'PERSIST',
              link: '/zh/docs/commands/key/persist',
            },
            {
              text: 'PEXPIRE',
              link: '/zh/docs/commands/key/pexpire',
            },
            {
              text: 'PEXPIREAT',
              link: '/zh/docs/commands/key/pexpireat',
            },
            {
              text: 'PTTL',
              link: '/zh/docs/commands/key/pttl',
            },
            {
              text: 'RANDOMKEY',
              link: '/zh/docs/commands/key/randomkey',
            },
            {
              text: 'RENAME',
              link: '/zh/docs/commands/key/rename',
            },
            {
              text: 'RENAMENX',
              link: '/zh/docs/commands/key/renamenx',
            },
            {
              text: 'SCAN',
              link: '/zh/docs/commands/key/scan',
            },
            {
              text: 'TTL',
              link: '/zh/docs/commands/key/ttl',
            },
            {
              text: 'TYPE',
              link: '/zh/docs/commands/key/type',
            },
          ]
        },
        {
          text: '字符串',
          link: '/zh/docs/commands/string',
          collapsed: true,
          items: [
            {
              text: 'APPEND',
              link: '/zh/docs/commands/string/append',
            },
            {
              text: 'BITCOUNT',
              link: '/zh/docs/commands/string/bitcount',
            },
            {
              text: 'BITOP',
              link: '/zh/docs/commands/string/bitop',
            },
            {
              text: 'DECR',
              link: '/zh/docs/commands/string/decr',
            },
            {
              text: 'DECRBY',
              link: '/zh/docs/commands/string/decrby',
            },
            {
              text: 'GET',
              link: '/zh/docs/commands/string/get',
            },
            {
              text: 'GETBIT',
              link: '/zh/docs/commands/string/getbit',
            },
            {
              text: 'GETRANGE',
              link: '/zh/docs/commands/string/getrange',
            },
            {
              text: 'GETSET',
              link: '/zh/docs/commands/string/getset',
            },
            {
              text: 'INCR',
              link: '/zh/docs/commands/string/incr',
            },
            {
              text: 'INCRBY',
              link: '/zh/docs/commands/string/incrby',
            },
            {
              text: 'INCRBYFLOAT',
              link: '/zh/docs/commands/string/incrbyfloat',
            },
            {
              text: 'MGET',
              link: '/zh/docs/commands/string/mget',
            },
            {
              text: 'MSET',
              link: '/zh/docs/commands/string/mset',
            },
            {
              text: 'MSETNX',
              link: '/zh/docs/commands/string/msetnx',
            },
            {
              text: 'PSETEX',
              link: '/zh/docs/commands/string/psetex',
            },
            {
              text: 'SET',
              link: '/zh/docs/commands/string/set',
            },
            {
              text: 'SETBIT',
              link: '/zh/docs/commands/string/setbit',
            },
            {
              text: 'SETEX',
              link: '/zh/docs/commands/string/setex',
            },
            {
              text: 'SETNX',
              link: '/zh/docs/commands/string/setnx',
            },
            {
              text: 'SETRANGE',
              link: '/zh/docs/commands/string/setrange',
            },
            {
              text: 'STRLEN',
              link: '/zh/docs/commands/string/strlen',
            },
          ]
        },
        {
          text: '列表',
          link: '/zh/docs/commands/list',
          collapsed: true,
          items: [
            {
              text: 'BLPOP',
              link: '/zh/docs/commands/list/blpop',
            },
            {
              text: 'BRPOP',
              link: '/zh/docs/commands/list/brpop',
            },
            {
              text: 'LINDEX',
              link: '/zh/docs/commands/list/lindex',
            },
            {
              text: 'LLEN',
              link: '/zh/docs/commands/list/llen',
            },
            {
              text: 'LPOP',
              link: '/zh/docs/commands/list/lpop',
            },
            {
              text: 'LPUSH',
              link: '/zh/docs/commands/list/lpush',
            },
            {
              text: 'LPUSHX',
              link: '/zh/docs/commands/list/lpushx',
            },
            {
              text: 'LRANGE',
              link: '/zh/docs/commands/list/lrange',
            },
            {
              text: 'LREM',
              link: '/zh/docs/commands/list/lrem',
            },
            {
              text: 'LSET',
              link: '/zh/docs/commands/list/lset',
            },
            {
              text: 'LTRIM',
              link: '/zh/docs/commands/list/ltrim',
            },
            {
              text: 'RPUSH',
              link: '/zh/docs/commands/list/rpush',
            },
            {
              text: 'RPUSHX',
              link: '/zh/docs/commands/list/rpushx',
            },
            {
              text: 'RPOP',
              link: '/zh/docs/commands/list/rpop',
            },
          ]
        },
        {
          text: '哈希',
          link: '/zh/docs/commands/hash',
          collapsed: true,
          items: [
            {
              text: 'HDEL',
              link: '/zh/docs/commands/hash/hdel',
            },
            {
              text: 'HINCRBY',
              link: '/zh/docs/commands/hash/hincrby',
            },
            {
              text: 'HINCRBYFLOAT',
              link: '/zh/docs/commands/hash/hincrbyfloat',
            },
            {
              text: 'HEXISTS',
              link: '/zh/docs/commands/hash/hexists',
            },
            {
              text: 'HGET',
              link: '/zh/docs/commands/hash/hget',
            },
            {
              text: 'HGETALL',
              link: '/zh/docs/commands/hash/hgetall',
            },
            {
              text: 'HKEYS',
              link: '/zh/docs/commands/hash/hkeys',
            },
            {
              text: 'HLEN',
              link: '/zh/docs/commands/hash/hlen',
            },
            {
              text: 'HMGET',
              link: '/zh/docs/commands/hash/hmget',
            },
            {
              text: 'HMSET',
              link: '/zh/docs/commands/hash/hmset',
            },
            {
              text: 'HSET',
              link: '/zh/docs/commands/hash/hset',
            },
            {
              text: 'HSETNX',
              link: '/zh/docs/commands/hash/hsetnx',
            },
            {
              text: 'HSCAN',
              link: '/zh/docs/commands/hash/hscan',
            },
            {
              text: 'HSTRLEN',
              link: '/zh/docs/commands/hash/hstrlen',
            },
            {
              text: 'HVALS',
              link: '/zh/docs/commands/hash/hvals',
            },
          ]
        },
        {
          text: '集合',
          link: '/zh/docs/commands/set',
          collapsed: true,
          items: [
            {
              text: 'SADD',
              link: '/zh/docs/commands/set/sadd',
            },
            {
              text: 'SCARD',
              link: '/zh/docs/commands/set/scard',
            },
            {
              text: 'SDIFF',
              link: '/zh/docs/commands/set/sdiff',
            },
            {
              text: 'SDIFFSTORE',
              link: '/zh/docs/commands/set/sdiffstore',
            },
            {
              text: 'SINTER',
              link: '/zh/docs/commands/set/sinter',
            },
            {
              text: 'SINTERSTORE',
              link: '/zh/docs/commands/set/sinterstore',
            },
            {
              text: 'SISMEMBER',
              link: '/zh/docs/commands/set/sismember',
            },
            {
              text: 'SMEMBERS',
              link: '/zh/docs/commands/set/smembers',
            },
            {
              text: 'SMOVE',
              link: '/zh/docs/commands/set/smove',
            },
            {
              text: 'SPOP',
              link: '/zh/docs/commands/set/spop',
            },
            {
              text: 'SRANDMEMBER',
              link: '/zh/docs/commands/set/srandmember',
            },
            {
              text: 'SREM',
              link: '/zh/docs/commands/set/srem',
            },
            {
              text: 'SSCAN',
              link: '/zh/docs/commands/set/sscan',
            },
            {
              text: 'SUNION',
              link: '/zh/docs/commands/set/sunion',
            },
            {
              text: 'SUNIONSTORE',
              link: '/zh/docs/commands/set/sunionstore',
            },
          ]
        },
        {
          text: '有序集合',
          link: '/zh/docs/commands/sortedSet',
          collapsed: true,
          items: [
            {
              text: 'ZADD',
              link: '/zh/docs/commands/sortedSet/zadd',
            },
            {
              text: 'ZINCRBY',
              link: '/zh/docs/commands/sortedSet/zincrby',
            },
            {
              text: 'ZCARD',
              link: '/zh/docs/commands/sortedSet/zcard',
            },
            {
              text: 'ZCOUNT',
              link: '/zh/docs/commands/sortedSet/zcount',
            },
            {
              text: 'ZRANK',
              link: '/zh/docs/commands/sortedSet/zrank',
            },
            {
              text: 'ZREVRANK',
              link: '/zh/docs/commands/sortedSet/zrevrank',
            },
            {
              text: 'ZREM',
              link: '/zh/docs/commands/sortedSet/zrem',
            },
            {
              text: 'ZSCORE',
              link: '/zh/docs/commands/sortedSet/zscore',
            },
            {
              text: 'ZREVRANGE',
              link: '/zh/docs/commands/sortedSet/zrevrange',
            },
            {
              text: 'ZRANGE',
              link: '/zh/docs/commands/sortedSet/zrange',
            },
            {
              text: 'ZLEXCOUNT',
              link: '/zh/docs/commands/sortedSet/zlexcount',
            },
            {
              text: 'ZRANGEBYSCORE',
              link: '/zh/docs/commands/sortedSet/zrangebyscore',
            },
            {
              text: 'ZREVRANGEBYSCORE',
              link: '/zh/docs/commands/sortedSet/zrevrangebyscore',
            },
            {
              text: 'ZRANGEBYLEX',
              link: '/zh/docs/commands/sortedSet/zrangebylex',
            },
            {
              text: 'ZREVRANGEBYLEX',
              link: '/zh/docs/commands/sortedSet/zrevrangebylex',
            },
            {
              text: 'ZREMRANGEBYRANK',
              link: '/zh/docs/commands/sortedSet/zremrangebyrank',
            },
            {
              text: 'ZREMRANGEBYSCORE',
              link: '/zh/docs/commands/sortedSet/zremrangebyscore',
            },
            {
              text: 'ZREMRANGEBYLEX',
              link: '/zh/docs/commands/sortedSet/zremrangebylex',
            },
            {
              text: 'ZPOPMIN',
              link: '/zh/docs/commands/sortedSet/zpopmin',
            },
            {
              text: 'ZPOPMAX',
              link: '/zh/docs/commands/sortedSet/zpopmax',
            },
            {
              text: 'ZSCAN',
              link: '/zh/docs/commands/sortedSet/zscan',
            },
            {
              text: 'ZUNIONSTORE',
              link: '/zh/docs/commands/sortedSet/zunionstore',
            },
            {
              text: 'ZINTERSTORE',
              link: '/zh/docs/commands/sortedSet/zinterstore',
            },
          ]
        },
        {
          text: 'HyperLogLog',
          link: '/zh/docs/commands/hyperloglog',
          collapsed: true,
          items: [
            {
              text: 'PFADD',
              link: '/zh/docs/commands/hyperloglog/pfadd',
            },
            {
              text: 'PFCOUNT',
              link: '/zh/docs/commands/hyperloglog/pfcount',
            },
            {
              text: 'PFMERGE',
              link: '/zh/docs/commands/hyperloglog/pfmerge',
            },
          ]
        },
        {
          text: 'Geo',
          link: '/zh/docs/commands/geo',
          collapsed: true,
          items: [
            {
              text: 'GEOADD',
              link: '/zh/docs/commands/geo/geoadd',
            },
            {
              text: 'GEOADDJSON',
              link: '/zh/docs/commands/geo/geoaddjson',
            },
            {
              text: 'GEOPOS',
              link: '/zh/docs/commands/geo/geopos',
            },
            {
              text: 'GEODIST',
              link: '/zh/docs/commands/geo/geodist',
            },
            {
              text: 'GEORADIUS',
              link: '/zh/docs/commands/geo/georadius',
            },
            {
              text: 'GEORADIUSBYMEMBER',
              link: '/zh/docs/commands/geo/georadiusbymember',
            },
            {
              text: 'GEOHASH',
              link: '/zh/docs/commands/geo/geohash',
            },
          ]
        },
        {
          text: '连接',
          link: '/zh/docs/commands/generic',
          collapsed: true,
          items: [
            {
              text: 'AUTH',
              link: '/zh/docs/commands/generic/auth',
            },
            {
              text: 'CLIENT',
              link: '/zh/docs/commands/generic/client',
            },
            {
              text: 'ECHO',
              link: '/zh/docs/commands/generic/echo',
            },
            {
              text: 'PING',
              link: '/zh/docs/commands/generic/ping',
            },
            {
              text: 'SELECT',
              link: '/zh/docs/commands/generic/select',
            },
          ]
        },
        {
          text: '服务器',
          link: '/zh/docs/commands/server',
          collapsed: true,
          items: [
            {
              text: 'DBSIZE',
              link: '/zh/docs/commands/server/dbsize',
            },
            {
              text: 'INFO',
              link: '/zh/docs/commands/server/info',
            },
            {
              text: 'FLUSHALL',
              link: '/zh/docs/commands/server/flushall',
            },
            {
              text: 'FLUSHDB',
              link: '/zh/docs/commands/server/flushdb',
            },
            {
              text: 'SAVE',
              link: '/zh/docs/commands/server/save',
            },
            {
              text: 'BGSAVE',
              link: '/zh/docs/commands/server/bgsave',
            },
          ]
        },
      ],
    },
    {
      text: '客户端',
      items: [
        {
          text: 'Rust',
          link: '/zh/docs/guides/rust',
        },
        {
          text: 'Java',
          link: '/zh/docs/guides/java',
        },
        {
          text: 'Go',
          link: '/zh/docs/guides/go',
        },
        {
          text: 'PHP',
          link: '/zh/docs/guides/php',
        },
        {
          text: 'Python',
          link: '/zh/docs/guides/python',
        },
      ],
    },
    {
      text: '进阶',
      items: [
        {
          text: '协议规范',
          link: '/zh/docs/guides/protocolSpec',
        },
        {
          text: '持久化',
          link: '/zh/docs/advance/persistence',
        },
        {
          text: '安全',
          link: '/zh/docs/advance/security',
        },
        {
          text: '事务',
          link: '/zh/docs/advance/transactions',
        },
        {
          text: '主从同步',
          link: '/zh/docs/advance/replication',
        },
      ],
    },
    {
      text: '性能',
      items: [
        {
          text: '性能基准',
          link: '/zh/docs/perf/benchmark',
        },
      ],
    }
  ]
}

function enSidebar(): DefaultTheme.SidebarItem[] {
  return [
    {
      text: 'Getting Started',
      items: [
        {
          text: 'Introduction',
          link: '/docs/guides/introduce',
        },
        {
          text: 'Installation',
          link: '/docs/guides/install',
        },
        {
          text: 'Configuration',
          link: '/docs/guides/configuration',
        },
        {
          text: 'Web Console',
          link: '/docs/guides/webconsole',
        },
        {
          text: 'Changelog',
          link: '/docs/guides/changelog',
        },
      ],
    },
    {
      text: 'Commands',
      items: [
        {
          text: 'Key',
          link: '/docs/commands/key',
          collapsed: true,
          items: [
            {
              text: 'DEL',
              link: '/docs/commands/key/del',
            },
            {
              text: 'EXISTS',
              link: '/docs/commands/key/exists',
            },
            {
              text: 'EXPIRE',
              link: '/docs/commands/key/expire',
            },
            {
              text: 'EXPIREAT',
              link: '/docs/commands/key/expireat',
            },
            {
              text: 'KEYS',
              link: '/docs/commands/key/keys',
            },
            {
              text: 'MOVE',
              link: '/docs/commands/key/move',
            },
            {
              text: 'PERSIST',
              link: '/docs/commands/key/persist',
            },
            {
              text: 'PEXPIRE',
              link: '/docs/commands/key/pexpire',
            },
            {
              text: 'PEXPIREAT',
              link: '/docs/commands/key/pexpireat',
            },
            {
              text: 'PTTL',
              link: '/docs/commands/key/pttl',
            },
            {
              text: 'RANDOMKEY',
              link: '/docs/commands/key/randomkey',
            },
            {
              text: 'RENAME',
              link: '/docs/commands/key/rename',
            },
            {
              text: 'RENAMENX',
              link: '/docs/commands/key/renamenx',
            },
            {
              text: 'SCAN',
              link: '/docs/commands/key/scan',
            },
            {
              text: 'TTL',
              link: '/docs/commands/key/ttl',
            },
            {
              text: 'TYPE',
              link: '/docs/commands/key/type',
            },
          ]
        },
        {
          text: 'String',
          link: '/docs/commands/string',
          collapsed: true,
          items: [
            {
              text: 'APPEND',
              link: '/docs/commands/string/append',
            },
            {
              text: 'BITCOUNT',
              link: '/docs/commands/string/bitcount',
            },
            {
              text: 'BITOP',
              link: '/docs/commands/string/bitop',
            },
            {
              text: 'DECR',
              link: '/docs/commands/string/decr',
            },
            {
              text: 'DECRBY',
              link: '/docs/commands/string/decrby',
            },
            {
              text: 'GET',
              link: '/docs/commands/string/get',
            },
            {
              text: 'GETBIT',
              link: '/docs/commands/string/getbit',
            },
            {
              text: 'GETRANGE',
              link: '/docs/commands/string/getrange',
            },
            {
              text: 'GETSET',
              link: '/docs/commands/string/getset',
            },
            {
              text: 'INCR',
              link: '/docs/commands/string/incr',
            },
            {
              text: 'INCRBY',
              link: '/docs/commands/string/incrby',
            },
            {
              text: 'INCRBYFLOAT',
              link: '/docs/commands/string/incrbyfloat',
            },
            {
              text: 'MGET',
              link: '/docs/commands/string/mget',
            },
            {
              text: 'MSET',
              link: '/docs/commands/string/mset',
            },
            {
              text: 'MSETNX',
              link: '/docs/commands/string/msetnx',
            },
            {
              text: 'PSETEX',
              link: '/docs/commands/string/psetex',
            },
            {
              text: 'SET',
              link: '/docs/commands/string/set',
            },
            {
              text: 'SETBIT',
              link: '/docs/commands/string/setbit',
            },
            {
              text: 'SETEX',
              link: '/docs/commands/string/setex',
            },
            {
              text: 'SETNX',
              link: '/docs/commands/string/setnx',
            },
            {
              text: 'SETRANGE',
              link: '/docs/commands/string/setrange',
            },
            {
              text: 'STRLEN',
              link: '/docs/commands/string/strlen',
            },
          ]
        },
        {
          text: 'List',
          link: '/docs/commands/list',
          collapsed: true,
          items: [
            {
              text: 'BLPOP',
              link: '/docs/commands/list/blpop',
            },
            {
              text: 'BRPOP',
              link: '/docs/commands/list/brpop',
            },
            {
              text: 'LINDEX',
              link: '/docs/commands/list/lindex',
            },
            {
              text: 'LLEN',
              link: '/docs/commands/list/llen',
            },
            {
              text: 'LPOP',
              link: '/docs/commands/list/lpop',
            },
            {
              text: 'LPUSH',
              link: '/docs/commands/list/lpush',
            },
            {
              text: 'LPUSHX',
              link: '/docs/commands/list/lpushx',
            },
            {
              text: 'LRANGE',
              link: '/docs/commands/list/lrange',
            },
            {
              text: 'LREM',
              link: '/docs/commands/list/lrem',
            },
            {
              text: 'LSET',
              link: '/docs/commands/list/lset',
            },
            {
              text: 'LTRIM',
              link: '/docs/commands/list/ltrim',
            },
            {
              text: 'RPUSH',
              link: '/docs/commands/list/rpush',
            },
            {
              text: 'RPUSHX',
              link: '/docs/commands/list/rpushx',
            },
            {
              text: 'RPOP',
              link: '/docs/commands/list/rpop',
            },
          ]
        },
        {
          text: 'Hash',
          link: '/docs/commands/hash',
          collapsed: true,
          items: [
            {
              text: 'HDEL',
              link: '/docs/commands/hash/hdel',
            },
            {
              text: 'HINCRBY',
              link: '/docs/commands/hash/hincrby',
            },
            {
              text: 'HINCRBYFLOAT',
              link: '/docs/commands/hash/hincrbyfloat',
            },
            {
              text: 'HEXISTS',
              link: '/docs/commands/hash/hexists',
            },
            {
              text: 'HGET',
              link: '/docs/commands/hash/hget',
            },
            {
              text: 'HGETALL',
              link: '/docs/commands/hash/hgetall',
            },
            {
              text: 'HKEYS',
              link: '/docs/commands/hash/hkeys',
            },
            {
              text: 'HLEN',
              link: '/docs/commands/hash/hlen',
            },
            {
              text: 'HMGET',
              link: '/docs/commands/hash/hmget',
            },
            {
              text: 'HMSET',
              link: '/docs/commands/hash/hmset',
            },
            {
              text: 'HSET',
              link: '/docs/commands/hash/hset',
            },
            {
              text: 'HSETNX',
              link: '/docs/commands/hash/hsetnx',
            },
            {
              text: 'HSCAN',
              link: '/docs/commands/hash/hscan',
            },
            {
              text: 'HSTRLEN',
              link: '/docs/commands/hash/hstrlen',
            },
            {
              text: 'HVALS',
              link: '/docs/commands/hash/hvals',
            },
          ]
        },
        {
          text: 'Set',
          link: '/docs/commands/set',
          collapsed: true,
          items: [
            {
              text: 'SADD',
              link: '/docs/commands/set/sadd',
            },
            {
              text: 'SCARD',
              link: '/docs/commands/set/scard',
            },
            {
              text: 'SDIFF',
              link: '/docs/commands/set/sdiff',
            },
            {
              text: 'SDIFFSTORE',
              link: '/docs/commands/set/sdiffstore',
            },
            {
              text: 'SINTER',
              link: '/docs/commands/set/sinter',
            },
            {
              text: 'SINTERSTORE',
              link: '/docs/commands/set/sinterstore',
            },
            {
              text: 'SISMEMBER',
              link: '/docs/commands/set/sismember',
            },
            {
              text: 'SMEMBERS',
              link: '/docs/commands/set/smembers',
            },
            {
              text: 'SMOVE',
              link: '/docs/commands/set/smove',
            },
            {
              text: 'SPOP',
              link: '/docs/commands/set/spop',
            },
            {
              text: 'SRANDMEMBER',
              link: '/docs/commands/set/srandmember',
            },
            {
              text: 'SREM',
              link: '/docs/commands/set/srem',
            },
            {
              text: 'SUNION',
              link: '/docs/commands/set/sunion',
            },
            {
              text: 'SUNIONSTORE',
              link: '/docs/commands/set/sunionstore',
            },
            {
              text: 'SSCAN',
              link: '/docs/commands/set/sscan',
            },
          ]
        },
        {
          text: 'Sorted Set',
          link: '/docs/commands/sortedSet',
          collapsed: true,
          items: [
            {
              text: 'ZADD',
              link: '/docs/commands/sortedSet/zadd',
            },
            {
              text: 'ZINCRBY',
              link: '/docs/commands/sortedSet/zincrby',
            },
            {
              text: 'ZCARD',
              link: '/docs/commands/sortedSet/zcard',
            },
            {
              text: 'ZCOUNT',
              link: '/docs/commands/sortedSet/zcount',
            },
            {
              text: 'ZRANK',
              link: '/docs/commands/sortedSet/zrank',
            },
            {
              text: 'ZREVRANK',
              link: '/docs/commands/sortedSet/zrevrank',
            },
            {
              text: 'ZREM',
              link: '/docs/commands/sortedSet/zrem',
            },
            {
              text: 'ZSCORE',
              link: '/docs/commands/sortedSet/zscore',
            },
            {
              text: 'ZREVRANGE',
              link: '/docs/commands/sortedSet/zrevrange',
            },
            {
              text: 'ZRANGE',
              link: '/docs/commands/sortedSet/zrange',
            },
            {
              text: 'ZLEXCOUNT',
              link: '/docs/commands/sortedSet/zlexcount',
            },
            {
              text: 'ZRANGEBYSCORE',
              link: '/docs/commands/sortedSet/zrangebyscore',
            },
            {
              text: 'ZREVRANGEBYSCORE',
              link: '/docs/commands/sortedSet/zrevrangebyscore',
            },
            {
              text: 'ZRANGEBYLEX',
              link: '/docs/commands/sortedSet/zrangebylex',
            },
            {
              text: 'ZREVRANGEBYLEX',
              link: '/docs/commands/sortedSet/zrevrangebylex',
            },
            {
              text: 'ZREMRANGEBYRANK',
              link: '/docs/commands/sortedSet/zremrangebyrank',
            },
            {
              text: 'ZREMRANGEBYSCORE',
              link: '/docs/commands/sortedSet/zremrangebyscore',
            },
            {
              text: 'ZREMRANGEBYLEX',
              link: '/docs/commands/sortedSet/zremrangebylex',
            },
            {
              text: 'ZPOPMIN',
              link: '/docs/commands/sortedSet/zpopmin',
            },
            {
              text: 'ZPOPMAX',
              link: '/docs/commands/sortedSet/zpopmax',
            },
            {
              text: 'ZSCAN',
              link: '/docs/commands/sortedSet/zscan',
            },
            {
              text: 'ZUNIONSTORE',
              link: '/docs/commands/sortedSet/zunionstore',
            },
            {
              text: 'ZINTERSTORE',
              link: '/docs/commands/sortedSet/zinterstore',
            },
          ]
        },
        {
          text: 'HyperLogLog',
          link: '/docs/commands/hyperloglog',
          collapsed: true,
          items: [
            {
              text: 'PFADD',
              link: '/docs/commands/hyperloglog/pfadd',
            },
            {
              text: 'PFCOUNT',
              link: '/docs/commands/hyperloglog/pfcount',
            },
            {
              text: 'PFMERGE',
              link: '/docs/commands/hyperloglog/pfmerge',
            },
          ]
        },
        {
          text: 'Geo',
          link: '/docs/commands/geo',
          collapsed: true,
          items: [
            {
              text: 'GEOADD',
              link: '/docs/commands/geo/geoadd',
            },
            {
              text: 'GEOADDJSON',
              link: '/docs/commands/geo/geoaddjson',
            },
            {
              text: 'GEOPOS',
              link: '/docs/commands/geo/geopos',
            },
            {
              text: 'GEODIST',
              link: '/docs/commands/geo/geodist',
            },
            {
              text: 'GEORADIUS',
              link: '/docs/commands/geo/georadius',
            },
            {
              text: 'GEORADIUSBYMEMBER',
              link: '/docs/commands/geo/georadiusbymember',
            },
            {
              text: 'GEOHASH',
              link: '/docs/commands/geo/geohash',
            },
          ]
        },
        {
          text: 'Connection',
          link: '/docs/commands/generic',
          collapsed: true,
          items: [
            {
              text: 'AUTH',
              link: '/docs/commands/generic/auth',
            },
            {
              text: 'CLIENT',
              link: '/docs/commands/generic/client',
            },
            {
              text: 'ECHO',
              link: '/docs/commands/generic/echo',
            },
            {
              text: 'PING',
              link: '/docs/commands/generic/ping',
            },
            {
              text: 'SELECT',
              link: '/docs/commands/generic/select',
            },
          ]
        },
        {
          text: 'Server',
          link: '/docs/commands/server',
          collapsed: true,
          items: [
            {
              text: 'DBSIZE',
              link: '/docs/commands/server/dbsize',
            },
            {
              text: 'INFO',
              link: '/docs/commands/server/info',
            },
            {
              text: 'FLUSHALL',
              link: '/docs/commands/server/flushall',
            },
            {
              text: 'FLUSHDB',
              link: '/docs/commands/server/flushdb',
            },
            {
              text: 'SAVE',
              link: '/docs/commands/server/save',
            },
            {
              text: 'BGSAVE',
              link: '/docs/commands/server/bgsave',
            },
          ]
        },
      ],
    },
    {
      text: 'Clients',
      items: [
        {
          text: 'Rust',
          link: '/docs/guides/rust',
        },
        {
          text: 'Java',
          link: '/docs/guides/java',
        },
        {
          text: 'Go',
          link: '/docs/guides/go',
        },
        {
          text: 'PHP',
          link: '/docs/guides/php',
        },
        {
          text: 'Python',
          link: '/docs/guides/python',
        },
      ],
    },
    {
      text: 'Advanced',
      items: [
        {
          text: 'Protocol Spec',
          link: '/docs/guides/protocolSpec',
        },
        {
          text: 'Persistence',
          link: '/docs/advance/persistence',
        },
        {
          text: 'Security',
          link: '/docs/advance/security',
        },
        {
          text: 'Transactions',
          link: '/docs/advance/transactions',
        },
        {
          text: 'Replication',
          link: '/docs/advance/replication',
        },
      ],
    },
    {
      text: 'Performance',
      items: [
        {
          text: 'Benchmark',
          link: '/docs/perf/benchmark',
        },
      ],
    }
  ]
}

export default sidebar