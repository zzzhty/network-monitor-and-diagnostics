# Future TODO

按优先级排列的待办。完成后把条目移除并在对应提交说明里记录证据。

## P1 — 进行中

1. **VPS mihomo 挂起**：2026-11-02 日志定性——**静默挂起**（11-01 复发 12 窗口，
   最长 62min；journalctl 全天仅 1 行、零报错零退出，`Restart=always` 无效；无 OOM、
   负载 0、磁盘 35% 空闲，外部因素排除，系进程内部停摆）。**对策已入库**：
   vps-setup.sh 新增 `nmd-vps-watchdog`（systemd timer 每分钟经自身 socks5 探测
   出口，连续 3 次失败且 VPS 直连正常时 restart mihomo；成功即清零）。
   待部署到 VPS 生效；后续复发会在 ~3 分钟内自愈并在 客户端侧表现为至多一次
   `all_unhealthy` 闪断而非小时级窗口。
2. **example 订阅复活**：GUI「更新订阅」拉取新入口（供应商侧疑似换 IP）；任一节点
   恢复即重建四候选冗余。

## P2 — 低优先

3. **真 P2P 直连（已定性收档，2026-11-02）**：客户端↔VPS 稳定运行于 peer-relay
   （relay UDP，71ms 零抖动）。VPS 侧 root 实勘：端点通告正常
   （203.0.113.154:41641）、netcheck UDP true、且日志出现过 `via=direct` 到客户端
   公网地址——但 客户端侧始终 `direct connection not established`。结论：该线路
   WG 形态 UDP 受 GFW 间歇干扰，单包可穿、会话不稳，**peer-relay 即终态方案**；
   仅换 VPS/线路时再重开此项。

