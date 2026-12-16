---
title: 服务器命令
titleTemplate: 命令
description: Rudis 服务器命令概述，包括 DBSIZE、INFO、FLUSHALL、FLUSHDB、SAVE 和 BGSAVE 命令。
---

# 服务器命令

服务器命令用于查看数据库运行状态、管理数据生命周期以及触发持久化操作。

## 命令列表

<div class="command-cards">
  <a href="./server/dbsize" class="command-card">
    <div class="card-title">DBSIZE</div>
    <div class="card-description">返回当前数据库中键的数量</div>
  </a>
  <a href="./server/info" class="command-card">
    <div class="card-title">INFO</div>
    <div class="card-description">返回服务器运行信息与统计数据</div>
  </a>
  <a href="./server/flushall" class="command-card">
    <div class="card-title">FLUSHALL</div>
    <div class="card-description">删除所有数据库中的全部键</div>
  </a>
  <a href="./server/flushdb" class="command-card">
    <div class="card-title">FLUSHDB</div>
    <div class="card-description">删除当前数据库中的全部键</div>
  </a>
  <a href="./server/save" class="command-card">
    <div class="card-title">SAVE</div>
    <div class="card-description">同步执行 RDB 快照保存</div>
  </a>
  <a href="./server/bgsave" class="command-card">
    <div class="card-title">BGSAVE</div>
    <div class="card-description">后台执行 RDB 快照保存</div>
  </a>
</div>

## 使用场景

INFO 和 DBSIZE 适合监控与健康检查；FLUSHDB / FLUSHALL 用于重置测试环
境；SAVE / BGSAVE 用于在维护前按需生成持久化快照。

详细了解每个命令的用法和参数，请参阅上述链接的各个命令文档。
