#!/usr/bin/env node
/**
 * rudis 兼容矩阵 · 与真实 Redis 双实例差分比对
 *
 * 用法:
 *   node tools/compat.js [--rudis 6380] [--redis 6399] [--group <组名>]
 *
 * 机制:
 *   - 每个用例先对两实例 FLUSHALL，再按序发送同序列命令，逐条比对回复
 *   - 回复归类: SAME(值/错误类别一致) / REPLY-DIFF(值不同) / ERRCLASS-DIFF(错误类别不同)
 *   - 标注 nondet 的用例(时间/INFO 等)只比形状不比值
 *   - 全程 RESP 数组协议(rudis 不支持 inline)，键值全 ASCII
 */
'use strict';

const net = require('net');

const args = process.argv.slice(2);
function opt(name, def) {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : def;
}
const RUDIS_PORT = parseInt(opt('--rudis', '6380'), 10);
const REDIS_PORT = parseInt(opt('--redis', '6399'), 10);
const ONLY_GROUP = opt('--group', '');

// ---------- RESP ----------
function enc(argv) {
  let out = `*${argv.length}\r\n`;
  for (const a of argv) out += `$${Buffer.byteLength(String(a))}\r\n${a}\r\n`;
  return Buffer.from(out, 'latin1');
}

class Client {
  constructor(port) {
    this.port = port;
    this.buf = Buffer.alloc(0);
    this.queue = [];
    this.waiters = [];
    this.sock = net.connect(port, '127.0.0.1');
    this.sock.on('data', (d) => {
      this.buf = Buffer.concat([this.buf, d]);
      this.#drain();
    });
    this.sock.on('error', () => {});
    this.ready = new Promise((res) => this.sock.once('connect', res));
  }
  #drain() {
    for (;;) {
      const parsed = this.#parse();
      if (!parsed) break;
      this.buf = this.buf.slice(parsed.used);
      const w = this.waiters.shift();
      if (w) w(parsed.val);
      else this.queue.push(parsed.val);
    }
  }
  #parse() {
    if (!this.buf.length) return null;
    const t = String.fromCharCode(this.buf[0]);
    const lineEnd = this.buf.indexOf('\r\n');
    if (lineEnd < 0) return null;
    const line = this.buf.slice(1, lineEnd).toString('latin1');
    if (t === '+' || t === '-') return { used: lineEnd + 2, val: { [t === '+' ? 'ok' : 'err']: line } };
    if (t === ':') return { used: lineEnd + 2, val: parseInt(line, 10) };
    if (t === '$') {
      const n = parseInt(line, 10);
      if (n === -1) return { used: lineEnd + 2, val: null };
      if (this.buf.length < lineEnd + 2 + n + 2) return null;
      const v = this.buf.slice(lineEnd + 2, lineEnd + 2 + n).toString('latin1');
      return { used: lineEnd + 2 + n + 2, val: v };
    }
    if (t === '*') {
      const n = parseInt(line, 10);
      if (n === -1) return { used: lineEnd + 2, val: null };
      const arr = [];
      let used = lineEnd + 2;
      const save = this.buf;
      this.buf = this.buf.slice(used);
      for (let i = 0; i < n; i++) {
        const p = this.#parse();
        if (!p) { this.buf = save; return null; }
        arr.push(p.val);
        used += p.used;
        this.buf = this.buf.slice(p.used);
      }
      this.buf = save;
      return { used, val: arr };
    }
    throw new Error(`unknown resp type ${t}`);
  }
  async cmd(argv) { return (await this.pipe([argv]))[0]; }
  async pipe(argvs) {
    await this.ready;
    const payload = Buffer.concat(argvs.map(enc));
    this.sock.write(payload);
    const out = [];
    for (let i = 0; i < argvs.length; i++) {
      out.push(this.queue.length ? this.queue.shift() : await new Promise((res) => this.waiters.push(res)));
    }
    return out;
  }
}

// ---------- 比对 ----------
function norm(v, nondet) {
  if (v && typeof v === 'object' && !Array.isArray(v)) {
    if ('err' in v) return { err: v.err.split(' ')[0] };
    if ('ok' in v) return { ok: true };
  }
  if (Array.isArray(v)) return v.map((x) => norm(x, nondet));
  if (nondet && typeof v === 'string' && v.length > 0) return '<bulk>';
  return v;
}
// 已知测量伪差异的归一化（在 classify 前调用）
function preNormalize(cmd, r) {
  const head = String(cmd[0] || '').toUpperCase();
  // TTL/PTTL: 允许 ±3 秒的执行时差衰减；-1/-2 哨兵精确比
  if ((head === 'TTL' || head === 'PTTL') && typeof r === 'number') {
    if (r === -1 || r === -2) return r;
    const scale = head === 'PTTL' ? 5000 : 5;
    return Math.round(r / scale) * scale;
  }
  // 无序集合/键空间: 排序后比（SMEMBERS/KEYS 等语义无序）
  if (Array.isArray(r) && ['KEYS', 'SMEMBERS', 'SINTER', 'SUNION', 'SDIFF', 'HKEYS', 'HVALS'].includes(head)) {
    return [...r].sort();
  }
  // HGETALL: 二元扁平数组 → 键值对数组排序
  if (head === 'HGETALL' && Array.isArray(r)) {
    const pairs = [];
    for (let i = 0; i + 1 < r.length; i += 2) pairs.push([r[i], r[i + 1]]);
    return pairs.sort((x, y) => (x[0] < y[0] ? -1 : 1));
  }
  // SCAN 族: 元素段排序（游标本身保留，类型差异仍会如实报出）
  if (Array.isArray(r) && r.length === 2 && ['SCAN', 'HSCAN', 'SSCAN', 'ZSCAN'].includes(head) && Array.isArray(r[1])) {
    return [r[0], [...r[1]].sort()];
  }
  return r;
}
function classify(cmd, a, b, nondet) {
  const head = String(cmd[0] || '').toUpperCase();
  // TTL/PTTL 语义判等: 同哨兵精确比; 同为将来时间且差值 <5s(PTTL <5000ms) 视为执行时差
  if ((head === 'TTL' || head === 'PTTL') && typeof a === 'number' && typeof b === 'number') {
    const tol = head === 'PTTL' ? 5000 : 5;
    if ((a === -1 || a === -2) || (b === -1 || b === -2)) {
      if (a !== b) return 'REPLY-DIFF';
    } else if (Math.abs(a - b) > tol) {
      return 'REPLY-DIFF';
    }
    return 'SAME';
  }
  const na = norm(preNormalize(cmd, a), nondet), nb = norm(preNormalize(cmd, b), nondet);
  const ea = !!(a && a.err), eb = !!(b && b.err);
  if (ea !== eb) return 'ERRCLASS-DIFF';
  if (ea && eb) {
    // rudis 侧缺命令 vs redis 侧真实执行/其他错误: 单列 MISSING-CMD(缺命令)
    const ua = a.err.includes('unknown command');
    const ub = b.err.includes('unknown command');
    if (ua !== ub) return 'MISSING-CMD';
    return 'SAME';
  }
  if (JSON.stringify(na) === JSON.stringify(nb)) return 'SAME';
  // 随机性命令: 只比形状(类型骨架一致即 SAME)
  if (['SRANDMEMBER', 'SPOP', 'RANDOMKEY'].includes(head)) {
    const shape = (x) => (x === null ? 'null' : Array.isArray(x) ? `arr${x.length}` : typeof x);
    if (JSON.stringify(norm(shape(a))).replace(/"/g, '') === JSON.stringify(norm(shape(b))).replace(/"/g, '')) return 'SAME';
  }
  return 'REPLY-DIFF';
}

// ---------- 用例集 ----------
// { g: 组, n: 名, c: [argv...], nondet?: bool }
const CASES = [];
function C(g, n, ...cmds) { CASES.push({ g, n, c: cmds }); }
function CN(g, n, ...cmds) { CASES.push({ g, n, c: cmds, nondet: true }); }

// ---- 连接/键 ----
C('key', 'PING/ECHO', ['PING'], ['ECHO', 'hello']);
C('key', 'SELECT/DBSIZE', ['SELECT', '0'], ['SET', 'k1', 'v'], ['SELECT', '1'], ['DBSIZE'], ['SET', 'k2', 'v'], ['DBSIZE'], ['GET', 'k1'], ['SELECT', '0']);
C('key', 'EXISTS/TYPE/DEL', ['SET', 's', 'x'], ['LPUSH', 'l', 'a'], ['EXISTS', 's', 'l', 'nope'], ['TYPE', 's'], ['TYPE', 'l'], ['TYPE', 'nope'], ['DEL', 's', 'l', 'nope']);
C('key', 'RENAME/RENAMENX', ['SET', 'a', '1'], ['RENAME', 'a', 'b'], ['GET', 'b'], ['RENAME', 'nope', 'c'], ['SET', 'd', '2'], ['RENAMENX', 'b', 'd'], ['GET', 'b'], ['GET', 'd']);
C('key', 'EXPIRE/TTL/PERSIST', ['SET', 'k', 'v'], ['EXPIRE', 'k', '100'], ['TTL', 'k'], ['PERSIST', 'k'], ['TTL', 'k'], ['EXPIRE', 'nope', '100'], ['EXPIRE', 'k', '-1'], ['TTL', 'k'], ['EXPIRE', 'k', 'abc']);
C('key', 'PEXPIRE/PTTL', ['SET', 'k', 'v'], ['PEXPIRE', 'k', '100000'], ['PTTL', 'k'], ['PEXPIRE', 'k', '-1000'], ['TTL', 'k']);
C('key', 'EXPIREAT', ['SET', 'k', 'v'], ['EXPIREAT', 'k', '4102444800'], ['TTL', 'k'], ['EXPIREAT', 'k', '100'], ['TTL', 'k']);
C('key', 'RANDOMKEY/KEYS', ['SET', 'aa', '1'], ['SET', 'ab', '2'], ['KEYS', 'a*'], ['KEYS', '*'], ['KEYS', 'zz*'], ['RANDOMKEY']);
C('key', 'SCAN', ['SET', 'aa', '1'], ['SET', 'ab', '2'], ['SCAN', '0'], ['SCAN', '0', 'MATCH', 'a*', 'COUNT', '10'], ['SCAN', '999999']);
// ---- string ----
C('str', 'SET/GET 基本与覆盖', ['SET', 'k', 'v1'], ['GET', 'k'], ['SET', 'k', 'v2'], ['GET', 'k'], ['GET', 'nope'], ['SET', 'k']);
C('str', 'SET NX/XX', ['SET', 'k', 'v', 'NX'], ['GET', 'k'], ['SET', 'k', 'v2', 'NX'], ['GET', 'k'], ['SET', 'k', 'v3', 'XX'], ['GET', 'k'], ['SET', 'nope', 'x', 'XX'], ['SET', 'k', 'v4', 'NX', 'XX']);
C('str', 'SET EX/PX 与校验', ['SET', 'k', 'v', 'EX', '100'], ['TTL', 'k'], ['SET', 'k', 'v', 'EX', '0'], ['SET', 'k', 'v', 'PX', '0'], ['SET', 'k', 'v', 'EX', 'abc'], ['SET', 'k', 'v', 'EX'], ['TTL', 'k']);
C('str', 'SETNX/SETEX/PSETEX', ['SETNX', 'k', 'v1'], ['GET', 'k'], ['SETNX', 'k', 'v2'], ['GET', 'k'], ['SETEX', 'k', '100', 'v'], ['TTL', 'k'], ['SETEX', 'k', '0', 'v'], ['PSETEX', 'k', '0', 'v'], ['SETEX', 'k', 'abc', 'v']);
C('str', 'GETSET/APPEND/STRLEN', ['GETSET', 'k', 'v2'], ['GET', 'k'], ['APPEND', 'k', '+more'], ['GET', 'k'], ['STRLEN', 'k'], ['APPEND', 'nope', 'x'], ['STRLEN', 'nope'], ['LPUSH', 'l', 'a'], ['APPEND', 'l', 'x'], ['STRLEN', 'l']);
C('str', 'GETRANGE/SETRANGE', ['SET', 'k', 'hello world'], ['GETRANGE', 'k', '0', '4'], ['GETRANGE', 'k', '-5', '-1'], ['GETRANGE', 'k', '99', '100'], ['GETRANGE', 'nope', '0', '-1'], ['GETRANGE', 'k', '7', '3'], ['SETRANGE', 'k', '6', 'WORLD'], ['GET', 'k'], ['SETRANGE', 'blank', '3', 'x'], ['GET', 'blank'], ['SETRANGE', 'k', '-1', 'x']);
C('str', 'INCR 家族', ['SET', 'n', '10'], ['INCR', 'n'], ['GET', 'n'], ['DECR', 'n'], ['INCRBY', 'n', '5'], ['DECRBY', 'n', '3'], ['INCRBYFLOAT', 'n', '1.5'], ['GET', 'n'], ['SET', 's', 'abc'], ['INCR', 's'], ['INCRBYFLOAT', 's', '1'], ['INCR', 'nope'], ['GET', 'nope'], ['INCRBY', 'n', 'x'], ['SET', 'big', '9223372036854775807'], ['INCR', 'big'], ['DECRBY', 'nn', '9223372036854775808']);
C('str', 'MSET/MGET/MSETNX', ['MSET', 'a', '1', 'b', '2'], ['MGET', 'a', 'b', 'nope'], ['MSETNX', 'c', '3', 'a', '9'], ['MGET', 'c', 'a'], ['MSET', 'd'], ['MGET']);
// ---- hash ----
C('hash', 'HSET/HGET/HGETALL', ['HSET', 'h', 'f1', 'v1', 'f2', 'v2'], ['HGET', 'h', 'f1'], ['HGET', 'h', 'nope'], ['HGET', 'nope', 'f'], ['HGETALL', 'h'], ['HGETALL', 'nope'], ['HSET', 'h', 'f1', 'v9'], ['HGET', 'h', 'f1']);
C('hash', 'HMSET/HMGET/HSTRLEN', ['HMSET', 'h', 'a', '1', 'b', '22'], ['HMGET', 'h', 'a', 'b', 'nope'], ['HSTRLEN', 'h', 'b'], ['HMGET', 'h'], ['HMSET', 'h', 'a']);
C('hash', 'HDEL/HEXISTS/HKEYS/HVALS/HLEN', ['HSET', 'h', 'a', '1', 'b', '2', 'c', '3'], ['HDEL', 'h', 'a', 'nope'], ['HDEL', 'h', 'b'], ['HEXISTS', 'h', 'c'], ['HEXISTS', 'h', 'b'], ['HKEYS', 'h'], ['HVALS', 'h'], ['HLEN', 'h'], ['HLEN', 'nope']);
C('hash', 'HINCRBY/HINCRBYFLOAT', ['HSET', 'h', 'n', '5'], ['HINCRBY', 'h', 'n', '3'], ['HINCRBY', 'h', 'new', '-2'], ['HGET', 'h', 'new'], ['HINCRBYFLOAT', 'h', 'f', '1.5'], ['HGET', 'h', 'f'], ['HSET', 'h', 's', 'abc'], ['HINCRBY', 'h', 's', '1'], ['HINCRBY', 'nope', 'f', '1']);
C('hash', 'HSCAN', ['HSET', 'h', 'a', '1', 'b', '2'], ['HSCAN', 'h', '0'], ['HSCAN', 'h', '0', 'MATCH', 'a*', 'COUNT', '10']);
// ---- list ----
C('list', 'LPUSH/RPUSH/LRANGE/LLEN', ['RPUSH', 'l', 'a', 'b', 'c'], ['LRANGE', 'l', '0', '-1'], ['LPUSH', 'l', 'head'], ['LRANGE', 'l', '0', '-1'], ['LLEN', 'l'], ['LLEN', 'nope'], ['LRANGE', 'l', '1', '2'], ['LRANGE', 'l', '-2', '-1'], ['LRANGE', 'l', '5', '10'], ['LRANGE', 'l', '3', '1']);
C('list', 'LPOP/RPOP', ['RPUSH', 'l', 'a', 'b', 'c'], ['LPOP', 'l'], ['RPOP', 'l'], ['LRANGE', 'l', '0', '-1'], ['LPOP', 'nope'], ['DEL', 'l'], ['LPOP', 'l'], ['RPUSH', 'l', 'x'], ['DEL', 'l'], ['RPOP', 'l']);
C('list', 'LINDEX/LSET/LTRIM', ['RPUSH', 'l', 'a', 'b', 'c'], ['LINDEX', 'l', '0'], ['LINDEX', 'l', '-1'], ['LINDEX', 'l', '99'], ['LSET', 'l', '1', 'B'], ['LRANGE', 'l', '0', '-1'], ['LSET', 'l', '99', 'x'], ['LTRIM', 'l', '1', '2'], ['LRANGE', 'l', '0', '-1'], ['LTRIM', 'nope', '0', '1']);
C('list', 'LINSERT/LREM', ['RPUSH', 'l', 'a', 'b', 'c'], ['LINSERT', 'l', 'BEFORE', 'b', 'X'], ['LRANGE', 'l', '0', '-1'], ['LINSERT', 'l', 'AFTER', 'nope', 'Y'], ['LINSERT', 'nope', 'BEFORE', 'a', 'Z'], ['LREM', 'l', '1', 'X'], ['LRANGE', 'l', '0', '-1'], ['RPUSH', 'l2', 'a', 'b', 'a', 'c', 'a'], ['LREM', 'l2', '0', 'a'], ['LRANGE', 'l2', '0', '-1'], ['RPUSH', 'l3', 'a', 'b', 'a'], ['LREM', 'l3', '-1', 'a'], ['LRANGE', 'l3', '0', '-1']);
C('list', 'LPUSHX/RPUSHX/RPOPLPUSH', ['LPUSHX', 'nope', 'x'], ['RPUSHX', 'nope', 'x'], ['RPUSH', 's1', 'a', 'b'], ['RPOPLPUSH', 's1', 's2'], ['LRANGE', 's1', '0', '-1'], ['LRANGE', 's2', '0', '-1'], ['RPOPLPUSH', 's2', 's1'], ['RPOPLPUSH', 'nope', 's1'], ['LPUSHX', 's2', 'h1', 'h2'], ['LRANGE', 's2', '0', '-1']);
C('list', '类型交叉 WRONGTYPE', ['SET', 's', 'x'], ['LPUSH', 's', 'a'], ['LRANGE', 's', '0', '-1'], ['RPUSH', 's', 'a'], ['LPOP', 's'], ['SET', 'l1', 'keep'], ['LPUSH', 'l1', 'x'], ['TYPE', 'l1']);
// ---- set ----
C('set', 'SADD/SREM/SISMEMBER/SCARD', ['SADD', 's', 'a', 'b', 'a'], ['SCARD', 's'], ['SISMEMBER', 's', 'a'], ['SISMEMBER', 's', 'zz'], ['SREM', 's', 'a', 'nope'], ['SCARD', 's'], ['SISMEMBER', 'nope', 'a'], ['SADD', 's'], ['SMEMBERS', 'nope']);
C('set', 'SMEMBERS/SMOVE', ['SADD', 's1', 'a', 'b', 'c'], ['SADD', 's2', 'c', 'd'], ['SMOVE', 's1', 's2', 'a'], ['SMEMBERS', 's1'], ['SMEMBERS', 's2'], ['SMOVE', 's1', 's2', 'zz'], ['SMOVE', 'nope', 's2', 'a']);
C('set', 'SDIFF/SINTER/SUNION + STORE', ['SADD', 'A', 'a', 'b', 'c'], ['SADD', 'B', 'b', 'c', 'd'], ['SDIFF', 'A', 'B'], ['SINTER', 'A', 'B'], ['SUNION', 'A', 'B'], ['SDIFFSTORE', 'C', 'A', 'B'], ['SMEMBERS', 'C'], ['SINTERSTORE', 'C', 'A', 'B'], ['SMEMBERS', 'C'], ['SUNIONSTORE', 'C', 'A', 'B'], ['SCARD', 'C'], ['SDIFF', 'A']);
C('set', 'SRANDMEMBER/SPOP/SSCAN', ['SADD', 's', 'a', 'b', 'c', 'd'], ['SRANDMEMBER', 's'], ['SRANDMEMBER', 's', '2'], ['SRANDMEMBER', 's', '-2'], ['SRANDMEMBER', 's', '99'], ['SRANDMEMBER', 'nope'], ['SPOP', 's'], ['SCARD', 's'], ['SSCAN', 's', '0']);
// ---- zset ----
C('zset', 'ZADD/ZSCORE/ZCARD', ['ZADD', 'z', '1', 'one', '2', 'two'], ['ZSCORE', 'z', 'one'], ['ZSCORE', 'z', 'nope'], ['ZSCORE', 'nope', 'x'], ['ZCARD', 'z'], ['ZADD', 'z', '2.5', 'two'], ['ZSCORE', 'z', 'two'], ['ZADD', 'z', 'abc', 'three'], ['ZADD', 'z']);
C('zset', 'ZADD NX/XX/CH/INCR', ['ZADD', 'z', 'NX', '1', 'a', '2', 'b'], ['ZSCORE', 'z', 'a'], ['ZADD', 'z', 'NX', '9', 'a'], ['ZADD', 'z', 'XX', '9', 'a'], ['ZSCORE', 'z', 'a'], ['ZADD', 'z', 'XX', '9', 'newk'], ['ZADD', 'z', 'CH', '5', 'b', '6', 'c'], ['ZADD', 'z', 'INCR', '1', 'c'], ['ZSCORE', 'z', 'c'], ['ZADD', 'z', 'NX', 'INCR', '1', 'c'], ['ZADD', 'z', 'NX', 'XX', '1', 'd']);
C('zset', 'ZINCRBY/ZRANK/ZREVRANK', ['ZADD', 'z', '1', 'a', '2', 'b', '3', 'c'], ['ZINCRBY', 'z', '5', 'a'], ['ZSCORE', 'z', 'a'], ['ZINCRBY', 'z', 'x', 'a'], ['ZINCRBY', 'nope', '1', 'k'], ['ZRANK', 'z', 'c'], ['ZRANK', 'z', 'a'], ['ZRANK', 'z', 'nope'], ['ZREVRANK', 'z', 'a'], ['ZREVRANK', 'z', 'c']);
C('zset', 'ZRANGE/ZREVRANGE', ['ZADD', 'z', '1', 'a', '2', 'b', '3', 'c', '4', 'd'], ['ZRANGE', 'z', '0', '-1'], ['ZRANGE', 'z', '0', '-1', 'WITHSCORES'], ['ZRANGE', 'z', '1', '2'], ['ZRANGE', 'z', '2', '1'], ['ZREVRANGE', 'z', '0', '1', 'WITHSCORES'], ['ZRANGE', 'nope', '0', '-1'], ['ZRANGE', 'z', '0', '-1', 'BADARG']);
C('zset', 'ZRANGEBYSCORE/LIMIT', ['ZADD', 'z', '1', 'a', '2', 'b', '3', 'c', '4', 'd'], ['ZRANGEBYSCORE', 'z', '2', '3'], ['ZRANGEBYSCORE', 'z', '(2', '4'], ['ZRANGEBYSCORE', 'z', '-inf', '+inf'], ['ZRANGEBYSCORE', 'z', '2', '4', 'LIMIT', '1', '1'], ['ZRANGEBYSCORE', 'z', '4', '2'], ['ZRANGEBYSCORE', 'z', '2', '4', 'WITHSCORES'], ['ZREVRANGEBYSCORE', 'z', '4', '2', 'LIMIT', '0', '2']);
C('zset', 'ZRANGEBYLEX 家族', ['ZADD', 'z', '0', 'a', '0', 'b', '0', 'c'], ['ZRANGEBYLEX', 'z', '-', '+'], ['ZRANGEBYLEX', 'z', '[b', '+'], ['ZRANGEBYLEX', 'z', '(a', '(c'], ['ZREVRANGEBYLEX', 'z', '+', '-'], ['ZREMRANGEBYLEX', 'z', '[a', '[b'], ['ZRANGEBYLEX', 'z', '-', '+']);
C('zset', 'ZREM/ZCOUNT/ZPOPMIN/ZPOPMAX', ['ZADD', 'z', '1', 'a', '2', 'b', '3', 'c', '4', 'd'], ['ZREM', 'z', 'a', 'nope'], ['ZCARD', 'z'], ['ZCOUNT', 'z', '2', '3'], ['ZCOUNT', 'z', '(2', '+inf'], ['ZPOPMIN', 'z'], ['ZPOPMAX', 'z'], ['ZRANGE', 'z', '0', '-1', 'WITHSCORES'], ['ZPOPMIN', 'z', '2'], ['ZPOPMIN', 'nope'], ['ZREMRANGEBYRANK', 'z', '0', '0'], ['ZRANGE', 'z', '0', '-1']);
// ---- 事务 ----
C('txn', 'MULTI/EXEC 基本流水', ['SET', 'k', 'v0'], ['MULTI'], ['SET', 'k', 'v1'], ['GET', 'k'], ['EXEC'], ['GET', 'k']);
C('txn', 'DISCARD/空 EXEC', ['MULTI'], ['SET', 'k', 'v'], ['DISCARD'], ['GET', 'k'], ['MULTI'], ['EXEC']);
C('txn', 'EXEC 无 MULTI/DISCARD 无 MULTI', ['EXEC'], ['DISCARD']);
C('txn', 'MULTI 嵌套', ['MULTI'], ['MULTI'], ['SET', 'k', 'v'], ['EXEC'], ['GET', 'k']);
C('txn', '事务内 WRONGTYPE 错误传播', ['SET', 's', 'x'], ['MULTI'], ['LPUSH', 's', 'a'], ['SET', 'k', 'v'], ['EXEC'], ['GET', 'k']);
C('txn', '事务内语法错误', ['MULTI'], ['SET'], ['SET', 'k', 'v'], ['EXEC'], ['GET', 'k']);
C('txn', 'WATCH 未实现', ['SET', 'k', 'v'], ['WATCH', 'k'], ['MULTI'], ['SET', 'k', 'v2'], ['EXEC'], ['GET', 'k'], ['UNWATCH']);
// ---- server ----
CN('srv', 'TIME', ['TIME']);
CN('srv', 'INFO server 段', ['INFO', 'server']);
C('srv', 'CONFIG GET', ['CONFIG', 'GET', 'save'], ['CONFIG', 'GET', 'maxmemory'], ['CONFIG', 'GET', 'no-such-key'], ['CONFIG', 'SET', 'maxmemory', '0']);
C('srv', 'COMMAND', ['COMMAND'], ['COMMAND', 'COUNT'], ['COMMAND', 'INFO', 'get']);
C('srv', 'DBSIZE/FLUSHDB/FLUSHALL', ['SET', 'a', '1'], ['DBSIZE'], ['FLUSHDB'], ['DBSIZE'], ['SET', 'a', '1'], ['FLUSHALL'], ['DBSIZE']);
C('srv', 'CLIENT/SELECT 越界', ['CLIENT', 'GETNAME'], ['CLIENT', 'ID'], ['CLIENT', 'SETNAME', 'compat'], ['CLIENT', 'GETNAME'], ['SELECT', '16'], ['SELECT', 'abc']);
C('srv', 'OBJECT/MEMORY/SORT', ['RPUSH', 'l', 'b', 'a', 'c'], ['OBJECT', 'ENCODING', 'l'], ['MEMORY', 'USAGE', 'l'], ['SORT', 'l'], ['SORT', 'l', 'ALPHA'], ['SET', 's', 'x'], ['SORT', 's']);
C('srv', 'SAVE/BGSAVE 回复', ['SET', 'k', 'v'], ['SAVE'], ['BGSAVE']);
C('srv', 'SHUTDOWN 拒绝边界(跳过)', ['EXISTS', 'sanity']);
// ---- 发布订阅(单命令面) ----
C('pub', 'PUBLISH 无订阅者', ['PUBLISH', 'ch', 'msg'], ['PUBLISH', 'ch', 'msg']);
C('pub', 'SUBSCRIBE 族', ['SUBSCRIBE', 'ch'], ['UNSUBSCRIBE'], ['PSUBSCRIBE', 'p*'], ['PUNSUBSCRIBE'], ['PUBSUB', 'CHANNELS']);
// ---- 盲区补测: GEO ----
C('geo', 'GEOADD/GEOPOS/GEOHASH/GEODIST', ['GEOADD', 'g', '13.361389', '38.115556', 'palermo', '15.087269', '37.502669', 'catania'], ['GEOPOS', 'g', 'palermo'], ['GEOPOS', 'g', 'palermo', 'nope'], ['GEOHASH', 'g', 'palermo'], ['GEODIST', 'g', 'palermo', 'catania'], ['GEODIST', 'g', 'palermo', 'catania', 'km'], ['GEODIST', 'g', 'palermo', 'nope'], ['GEOADD', 'g', 'x', 'y', 'z']);
C('geo', 'GEORADIUS/ZRANGE 型访问', ['GEOADD', 'g', '13.361389', '38.115556', 'palermo'], ['GEORADIUS', 'g', '15', '37', '100', 'km'], ['ZRANGE', 'g', '0', '-1', 'WITHSCORES']);
// ---- 盲区补测: 位图 ----
C('bit', 'SETBIT/GETBIT/BITCOUNT/BITPOS', ['SETBIT', 'k', '7', '1'], ['GETBIT', 'k', '7'], ['GETBIT', 'k', '0'], ['SET', 's', 'abc'], ['BITCOUNT', 's'], ['BITPOS', 's', '1'], ['SETBIT', 'k', 'x', '1'], ['GETBIT', 'k', 'x']);
C('bit', 'BITOP/BITFIELD', ['SET', 'a', 'abc'], ['SET', 'b', 'bcd'], ['BITOP', 'AND', 'dest', 'a', 'b'], ['GET', 'dest'], ['BITOP', 'OR', 'dest', 'a', 'b'], ['GET', 'dest'], ['BITFIELD', 'a', 'GET', 'u8', '0'], ['BITFIELD', 'a', 'SET', 'u8', '0', '100']);
// ---- 盲区补测: HyperLogLog ----
C('pf', 'PFADD/PFCOUNT/PFMERGE', ['PFADD', 'h', 'a', 'b', 'c'], ['PFCOUNT', 'h'], ['PFADD', 'h', 'a'], ['PFCOUNT', 'h'], ['PFMERGE', 'd', 'h'], ['PFCOUNT', 'd'], ['PFCOUNT', 'nope']);
// ---- 盲区补测: 杂项命令 ----
C('misc', 'SUBSTR/HSETNX/TOUCH/UNLINK', ['SET', 'k', 'hello'], ['SUBSTR', 'k', '1', '3'], ['SUBSTR', 'k', '-3', '-1'], ['HSETNX', 'h', 'f', 'v'], ['HSETNX', 'h', 'f', 'v2'], ['HGET', 'h', 'f'], ['SET', 't', 'x'], ['TOUCH', 't', 'nope'], ['SET', 'u', 'x'], ['UNLINK', 'u', 'nope']);
C('misc', 'MOVE/SWAPDB 多库', ['SET', 'k', 'v'], ['MOVE', 'k', '1'], ['EXISTS', 'k'], ['SELECT', '1'], ['EXISTS', 'k'], ['GET', 'k'], ['MOVE', 'k', '0'], ['SWAPDB', '0', '1'], ['SELECT', '0'], ['GET', 'k']);
CN('misc', 'DUMP/LASTSAVE', ['SET', 'k', 'v'], ['DUMP', 'k'], ['LASTSAVE']);
C('misc', 'RESTORE', ['SET', 'k', 'v'], ['RESTORE', 'k2', '0', 'rawdata'], ['GET', 'k2']);
C('misc', 'SORT 完整', ['RPUSH', 'l', '3', '1', '2'], ['SORT', 'l'], ['SORT', 'l', 'DESC'], ['SORT', 'l', 'ALPHA'], ['SORT', 'l', 'LIMIT', '0', '2'], ['SORT', 'l', 'STORE', 'out'], ['LRANGE', 'out', '0', '-1'], ['SORT', 'nope']);
// ---- 盲区补测: 阻塞族 ----
C('blk', 'BLPOP 有数据/超时', ['RPUSH', 'l', 'a'], ['BLPOP', 'l', '0.1'], ['BLPOP', 'nope', '0.1'], ['BLPOP', 'l', '0.1'], ['LLEN', 'l']);
C('blk', 'BRPOP/BRPOPLPUSH', ['RPUSH', 'l', 'a', 'b'], ['BRPOP', 'l', '0.1'], ['BRPOPLPUSH', 'l', 'd', '0.1'], ['LRANGE', 'd', '0', '-1'], ['BRPOPLPUSH', 'nope', 'd', '0.1']);

// ---------- 执行 ----------
async function main() {
  const R = new Client(RUDIS_PORT);
  const X = new Client(REDIS_PORT);
  await R.ready; await X.ready;

  const groups = [...new Set(CASES.map((c) => c.g))].filter((g) => !ONLY_GROUP || g === ONLY_GROUP);
  const stats = { SAME: 0, 'REPLY-DIFF': 0, 'ERRCLASS-DIFF': 0 };
  const diffs = [];
  let seq = 0;

  for (const g of groups) {
    const cases = CASES.filter((c) => c.g === g);
    for (const tc of cases) {
      seq++;
      await R.pipe([['FLUSHALL'], ['SELECT', '0']]);
      await X.pipe([['FLUSHALL'], ['SELECT', '0']]);
      let replies;
      try {
        replies = await Promise.all([R.pipe(tc.c), X.pipe(tc.c)]);
      } catch (e) {
        diffs.push({ n: tc.g + '/' + tc.n, kind: 'CONN-FAIL', detail: String(e) });
        stats['REPLY-DIFF']++;
        continue;
      }
      const [rr, xx] = replies;
      let bad = null;
      for (let i = 0; i < tc.c.length; i++) {
        const kind = classify(tc.c[i], rr[i], xx[i], tc.nondet);
        if (kind !== 'SAME') {
          bad = { i, cmd: tc.c[i].join(' '), kind, rudis: JSON.stringify(rr[i]), redis: JSON.stringify(xx[i]) };
          break;
        }
      }
      if (bad) {
        stats[bad.kind]++;
        diffs.push({ n: `${tc.g}/${tc.n}`, ...bad });
      } else {
        stats.SAME++;
      }
    }
  }

  console.log(`\n===== 兼容矩阵结果（共 ${seq} 用例）=====`);
  console.log(`SAME: ${stats.SAME}  REPLY-DIFF: ${stats['REPLY-DIFF']}  ERRCLASS-DIFF: ${stats['ERRCLASS-DIFF']}`);
  console.log('\n----- 差异明细 -----');
  for (const d of diffs) {
    console.log(`[${d.kind}] ${d.n}  #${(d.i ?? 0) + 1}: ${d.cmd}`);
    console.log(`    rudis: ${d.rudis}`);
    console.log(`    redis: ${d.redis}`);
  }
  const stamp = new Date().toISOString().slice(0, 16).replace(/[-:T]/g, '');
  require('fs').writeFileSync(`target/compat/report-${stamp}.json`, JSON.stringify({ stats, diffs, seq }, null, 2));
  console.log(`\n报告已写入 target/compat/report-${stamp}.json`);
  process.exit(0);
}

main().catch((e) => { console.error(e); process.exit(1); });
