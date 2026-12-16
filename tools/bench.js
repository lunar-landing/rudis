#!/usr/bin/env node
/**
 * rudis 基准压测客户端（零依赖，原生 net 实现 RESP）
 *
 * 用法:
 *   node tools/bench.js --suite [--port 6380] [--host 127.0.0.1] [--conns 50] [--dur 3000]
 *
 * 说明:
 *   - pipeline=1 时统计每条命令真实 RTT（avg/p50/p99/p999）
 *   - pipeline>1 时延迟统计为"批往返延迟"，单条延迟不可比
 *   - DEL / EXPIRE 场景按 redis-benchmark 惯例以 SET+DEL / SET+EXPIRE 配对轮转，
 *     报告值为"配对吞吐"（每对计 1 次）
 *   - -ERR 回复单独计数，命令不被支持会暴露在 err 列
 */
'use strict';

const net = require('net');

// ---------- 参数 ----------
const args = process.argv.slice(2);
function opt(name, def) {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : def;
}
const HOST = opt('--host', '127.0.0.1');
const PORT = parseInt(opt('--port', '6380'), 10);
const CONNS = parseInt(opt('--conns', '50'), 10);
const DUR = parseInt(opt('--dur', '3000'), 10);
const KEYSPACE = 100000;
let PIPE = 1; // 由 runSuite 按轮次设置
const SCEN = opt('--scen', '');   // 逗号分隔场景名过滤，空=全部
const PIPES = (opt('--pipe', '1,16')).split(',').map(Number); // 跑哪几档流水线
const NOSEED = args.includes('--noseed');
const RUN_T0 = Date.now();

// ---------- RESP 编码 ----------
function enc(...argv) {
  let out = `*${argv.length}\r\n`;
  for (const a of argv) {
    const s = typeof a === 'number' ? String(a) : a;
    out += `$${Buffer.byteLength(s)}\r\n${s}\r\n`;
  }
  return Buffer.from(out, 'latin1');
}

// ---------- 延迟采样 ----------
class Lat {
  constructor() { this.a = []; }
  push(ns) { this.a.push(ns); }
  done() { this.a.sort((x, y) => (x < y ? -1 : x > y ? 1 : 0)); }
  pct(p) {
    if (!this.a.length) return NaN;
    const i = Math.min(this.a.length - 1, Math.floor((p / 100) * this.a.length));
    return Number(this.a[i]) / 1e6; // ms
  }
  get avg() {
    if (!this.a.length) return NaN;
    let s = 0n;
    for (const v of this.a) s += v;
    return Number(s) / this.a.length / 1e6; // ms
  }
}

// ---------- 连接 ----------
class Conn {
  constructor(onReply) {
    this.buf = Buffer.alloc(0);
    this.sock = net.connect(PORT, HOST);
    this.sock.setNoDelay(true);
    this.closed = false;
    this.sock.on('data', (d) => this._feed(d, onReply));
    this.sock.on('error', () => { this.closed = true; });
    this.sock.on('close', () => { this.closed = true; });
  }
  write(b) { if (!this.closed) this.sock.write(b); }
  // RESP 增量解析：数出完成的回复条数与错误条数
  _feed(d, onReply) {
    this.buf = this.buf.length ? Buffer.concat([this.buf, d]) : d;
    let i = 0, done = 0, errs = 0;
    const n = this.buf.length;
    const lineEnd = (from) => this.buf.indexOf('\r\n', from);

    while (i < n) {
      const t = this.buf[i];
      if (t === 0x2b || t === 0x2d || t === 0x3a) { // + 简单串  - 错误  : 整数
        const j = lineEnd(i);
        if (j < 0) break;
        if (t === 0x2d) errs++;
        i = j + 2; done++;
      } else if (t === 0x24) { // $ bulk
        const j = lineEnd(i);
        if (j < 0) break;
        const len = parseInt(this.buf.toString('latin1', i + 1, j), 10);
        if (len < 0) { if (len === -1) { i = j + 2; done++; } else break; }
        else {
          const end = j + 2 + len + 2;
          if (n < end) break;
          i = end; done++;
        }
      } else if (t === 0x2a) { // * 数组（一层 bulk/简单 元素）
        const j = lineEnd(i);
        if (j < 0) break;
        const cnt = parseInt(this.buf.toString('latin1', i + 1, j), 10);
        if (cnt <= 0) { i = j + 2; done++; continue; }
        let need = cnt, k = j + 2, ok = true;
        while (need > 0) {
          if (k >= n) { ok = false; break; }
          const tt = this.buf[k];
          if (tt === 0x2b || tt === 0x2d || tt === 0x3a) {
            const e = lineEnd(k);
            if (e < 0) { ok = false; break; }
            if (tt === 0x2d) errs++;
            k = e + 2; need--;
          } else if (tt === 0x24) {
            const e = lineEnd(k);
            if (e < 0) { ok = false; break; }
            const l = parseInt(this.buf.toString('latin1', k + 1, e), 10);
            const end = l < 0 ? e + 2 : e + 2 + l + 2;
            if (n < end) { ok = false; break; }
            k = end; need--;
          } else { ok = false; break; } // 嵌套数组等复杂结构不支持（本套场景不涉及）
        }
        if (!ok) break;
        i = k; done++;
      } else { break; }
    }
    if (i > 0) this.buf = this.buf.subarray(i);
    if (done > 0) onReply(done, errs);
  }
}

// ---------- 单场景压测 ----------
function bench(name, makeCmd, opts = {}) {
  return new Promise((resolve) => {
    const pairFactor = opts.pair || 1;
    const lat = new Lat();
    let replies = 0, errors = 0;
    let sending = true, finished = false;
    const conns = [];
    const startAt = process.hrtime.bigint() + 1_000_000_000n; // 1s 预热
    const endAt = startAt + BigInt(DUR) * 1_000_000n;
    let seq = Math.floor(Math.random() * KEYSPACE);

    function finish() {
      if (finished) return;
      finished = true;
      lat.done();
      const secs = DUR / 1000; // 统计窗口=endAt-startAt，精确 DUR
      const ops = Math.round(replies / pairFactor);
      resolve({
        name,
        total: ops,
        opsPerSec: ops / secs,
        latAvg: lat.avg,
        p50: lat.pct(50),
        p99: lat.pct(99),
        p999: lat.pct(99.9),
        errors,
      });
    }

    function pump(self) {
      let burst = PIPE === 1 ? 1 : PIPE;
      const bufs = [];
      while (burst-- > 0) {
        const i = seq = (seq + 1) % KEYSPACE;
        // makeCmd 返回一个"单元"：单命令或配对命令组（SET+DEL / SET+EXPIRE）
        for (const argv of makeCmd(i, seq)) bufs.push(enc(...argv));
      }
      if (PIPE === 1) self.batchStart = process.hrtime.bigint();
      self.write(Buffer.concat(bufs));
    }

    for (let c = 0; c < CONNS; c++) {
      const conn = new Conn((done, errs) => {
        const now = process.hrtime.bigint();
        if (now >= startAt && now <= endAt) {
          replies += done;
          errors += errs;
          if (PIPE === 1) lat.push(now - conn.batchStart);
        }
        if (sending && !conn.closed) pump(conn);
      });
      conn.batchStart = 0n;
      conns.push(conn);
      conn.sock.once('connect', () => pump(conn));
    }

    // 结束调度：endAt 后停发，再留 300ms 收尾
    setTimeout(() => { sending = false; }, Number(endAt - process.hrtime.bigint()) / 1e6 + 50);
    setTimeout(finish, Number(endAt - process.hrtime.bigint()) / 1e6 + 400);
  });
}

// ---------- 数据准备 ----------
async function seed() {
  console.log(`>> 预热数据: SET ${KEYSPACE} keys ...`);
  let t0 = Date.now();
  const perConn = KEYSPACE / 20;
  const workers = [];
  for (let w = 0; w < 20; w++) {
    workers.push(new Promise((res) => {
      const base = w * perConn;
      let sent = 0, recvd = 0;
      const conn = new Conn((done) => {
        recvd += done;
        if (recvd >= perConn) res();
        else pump(conn);
      });
      function pump(self) {
        const bufs = [];
        while (sent < perConn && bufs.length < 100) {
          bufs.push(enc('SET', `bench:key:${base + sent}`, 'v'.repeat(64)));
          sent++;
        }
        if (bufs.length) self.write(Buffer.concat(bufs));
      }
      conn.sock.once('connect', () => pump(conn));
    }));
  }
  await Promise.all(workers);
  console.log(`>> keyspace 预热完成 @ ${Date.now() - t0}ms`);

  t0 = Date.now();
  const items = [];
  for (let i = 0; i < 10000; i++) {
    items.push(enc('HSET', `bench:hash:${i}`, 'f1', 'v'.repeat(64)));
    items.push(enc('RPUSH', `bench:list:${i}`, ...Array.from({ length: 10 }, (_, k) => `item${k}`)));
    items.push(enc('SADD', `bench:set:${i}`, `m${i}`));
    items.push(enc('ZADD', `bench:z:${i}`, i, `m${i}`));
  }
  let sent2 = 0, recvd2 = 0;
  await new Promise((res) => {
    const conn = new Conn((done) => {
      recvd2 += done;
      if (recvd2 >= items.length) res();
      else pump(conn);
    });
    function pump(self) {
      const bufs = items.slice(sent2, sent2 + 200);
      sent2 += bufs.length;
      if (bufs.length) self.write(Buffer.concat(bufs));
    }
    conn.sock.once('connect', () => pump(conn));
  });
  console.log(`>> 结构种子完成(hash/list/set/zset 各1万) @ ${Date.now() - t0}ms`);
}

// ---------- 场景定义 ----------
const v64 = 'v'.repeat(64);
const scenarios = [
  ['PING', () => [['PING']]],
  ['SET 64B', (i) => [['SET', `bench:key:${i}`, v64]]],
  ['GET', (i) => [['GET', `bench:key:${i}`]]],
  ['INCR', (i) => [['INCR', `bench:ctr:${i % 10000}`]]],
  ['SET+DEL', (i) => [['SET', `bench:del:${i}`, v64], ['DEL', `bench:del:${i}`]], 2],
  ['SET+EXPIRE', (i) => [['SET', `bench:exp:${i}`, v64], ['EXPIRE', `bench:exp:${i}`, '3600']], 2],
  ['HSET', (i) => [['HSET', `bench:hash:${i % 10000}`, `f${i % 100}`, v64]]],
  ['HGET', (i) => [['HGET', `bench:hash:${i % 10000}`, 'f1']]],
  ['LPUSH', (i) => [['LPUSH', `bench:list:${i % 10000}`, 'x']]],
  ['LRANGE 100', (i) => [['LRANGE', `bench:list:${i % 10000}`, '0', '-1']]],
  ['SADD', (i) => [['SADD', `bench:set:${i % 10000}`, `s${i}`]]],
  ['SISMEMBER', (i) => [['SISMEMBER', `bench:set:${i % 10000}`, `m${i % 10000}`]]],
  ['ZADD', (i) => [['ZADD', `bench:z:${i % 10000}`, i, `z${i}`]]],
  ['ZSCORE', (i) => [['ZSCORE', `bench:z:${i % 10000}`, `m${i % 10000}`]]],
];

async function runSuite() {
  const results = [];
  if (!NOSEED) await seed();
  const pick = SCEN ? SCEN.split(',') : null;
  const chosen = pick ? scenarios.filter(([n]) => pick.includes(n)) : scenarios;
  for (const pipe of PIPES) {
    PIPE = pipe;
    const mode = pipe === 1
      ? `pipeline=1 (单条RTT)  conns=${CONNS}  时长=${DUR}ms`
      : `pipeline=${pipe} (批往返)  conns=${CONNS}  时长=${DUR}ms`;
    console.log(`\n===== ${mode} =====`);
    for (const [name, make, pair] of chosen) {
      const r = await bench(name, make, { pair: pair || 1 });
      results.push({ pipe, ...r });
      const lat = pipe === 1
        ? `avg=${fmt(r.latAvg)} p50=${fmt(r.p50)} p99=${fmt(r.p99)} p999=${fmt(r.p999)}`
        : `批往返avg=${fmt(r.latAvg)}`;
      const ts = ((Date.now() - RUN_T0) / 1000).toFixed(0).padStart(3);
      console.log(`[+${ts}s] ${name.padEnd(12)} ${Math.round(r.opsPerSec).toString().padStart(8)} ops/s  ${lat}  err=${r.errors}`);
    }
  }
  return results;
}

function fmt(ms) {
  return ms == null || Number.isNaN(ms) ? '  -   ' : ms.toFixed(3) + 'ms';
}

(async () => {
  const t0 = Date.now();
  console.log(`rudis-bench → ${HOST}:${PORT} | node ${process.version} | pid ${process.pid}`);
  await runSuite();
  console.log(`\n总耗时 ${((Date.now() - t0) / 1000).toFixed(1)}s`);
  process.exit(0);
})().catch(e => { console.error(e); process.exit(1); });
