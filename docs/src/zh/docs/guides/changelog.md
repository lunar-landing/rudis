---
title: Changelogs
description: Changelogs of all Tachiyomi stable releases.
lastUpdated: false
editLink: false
prev: false
next: false
---

# 更新日志

所有Rudis稳定版本的更新日志，也可以在[GitHub](https://github.com/sleeprite/rudis/releases)上获得。预览版可以在[GitHub](https://github.com/sleeprite/rudis/releases)上看到。

## 本仓库维护更新

以下为本仓库（lunarlanding/rudis）在 v0.4.0 基础上的维护性修复与调整，按时间倒序。

### 2026-12-11

- **SAVE / BGSAVE 命令接入分发表** —— 两个命令的实现早已存在，但未接入命令解析表，客户端发送时一直返回 unknown command；接线后 SAVE 立即落盘（走原子替换），BGSAVE 语义与 SAVE 相同（`47dcb7d`）
- **maxclients 默认值调整为 1024** —— 原值 3 日常使用即满员；1000 并发连接压测通过（0.5s 全部接入、全量 PING 1000/1000 响应、内存增加约 3.7MB），满员时拒绝帧与释放后恢复均验证正常（`7a5e9a0`）
- **RDB save 原子替换** —— 原实现先截断 dump.rdb 再序列化，任何一步崩溃都会导致新旧数据双份皆失；改为内存序列化 → 写同目录临时文件 → sync_all → rename 原子覆盖，任何时刻崩溃文件要么旧完整要么新完整（`4539922`）
- **maxclients 拒绝路径优雅关闭** —— 原实现写完拒绝帧直接关闭 socket，接收缓冲区残留的未读命令字节触发内核 RST，导致错误帧从未到达客户端；改为排干输入 → 写错误帧 → shutdown 发 FIN → 再排干，客户端先读到提示再见到连接关闭（`5a211f5`）
- **EXEC 事务传播修复** —— MULTI/EXEC 提交的写命令此前不进 AOF、也不同步从库，重启后事务数据静默丢失且客户端当时收到的是成功回执；现在事务内每条成功执行的写命令在 EXEC 后补传播（AOF + 从库），重启后完整恢复（`229d170`）
- **过期时间绝对化** —— EXPIRE/PEXPIRE/SETEX/PSETEX/SET EX|PX 此前以相对 TTL 原样写入 AOF，重启重放时重新计时：已过期的 key 复活、未过期的 TTL 被顺延停机时长；解析层现统一转换为绝对时间戳（EXPIREAT/PEXPIREAT/SET..PXAT），重放语义只取决于时刻本身——已过期不复活、未过期 TTL 精确（`229d170`）

### 2026-12-10

- **AOF 传播修复** —— 修复写命令不进 AOF 导致的重启数据丢失，以及多库重放串库问题（`2a69a7f`）
- **write_frame 原子单写** —— AOF 帧由多次 write_all 拼接改为缓冲后单次写入，消除进程崩溃可能留下的半截帧（`6cc88b1`）

---

<script setup>
import ChangelogsList from "@theme/components/ChangelogsList.vue";
</script>

<ChangelogsList />