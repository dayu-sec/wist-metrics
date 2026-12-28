# 更新日志

本文件记录 `wist-metrics` 的所有重要变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，
版本号遵循[语义化版本](https://semver.org/lang/zh-CN/)。

## [0.35.0] - 2026-12-28

### 变更

- 依赖 `wist-contracts` 0.25 → **0.27**（暴露面扩展事实 `wist.extfact.exposure/v3`
  与外部目标契约）。本 crate 无代码改动。

### 兼容性

- **破坏性**（0.x 次版本）：消费方需同步升级 `wist-contracts` 0.27。

## [0.34.0] - 2026-12-28

### 变更

- 依赖 `wist-contracts` 0.24 → **0.25**（暴露面扩展事实 `wist.extfact.exposure/v2`）。
  本 crate 无代码改动。

### 兼容性

- **破坏性**（0.x 次版本）：消费方需同步升级 `wist-contracts` 0.25。

## [0.33.0] - 2026-12-22

### 新增

- Windows 网卡累计计数器事实/指标：`host.net.nic.*` →
  `system_network_nic_{receive,transmit}_{bytes,packets,errors,discards}_total`，
  单位分别为 `By` / `1`，按 `device`（接口 GUID，无法取得时名称）拆序列。
  这是 `GetIfTable2` 的 NIC 累计值，明确区别于 eBPF 的 `internet_*` / `interface_*`
  流窗口字节口径；不注册新键会导致 Windows 计数被静默丢弃。

### 兼容性

- 仅新增 spec/指标，不改变已有指标名称、单位或 label 语义；消费方升级到 0.33
  后可接收新的 NIC 计数事实。

## [0.32.0] - 2026-12-20

### 变更

- 依赖 `wist-contracts` 0.23 → **0.24**（Windows Sysmon 流记录 `wist.sysmon_flow/v1` 与
  `SysmonFlow` 来源 kind）。本 crate 无代码改动。

### 兼容性

- **破坏性**（0.x 次版本）：消费方需同步升级 `wist-contracts` 0.24。

## [0.31.0] - 2026-12-20

### 变更

- 依赖 `wist-contracts` 0.22 → **0.23**（采集敏感度 v3 契约对齐）。

## [0.30.0] - 2026-12-19

### 变更

- 依赖 `wist-contracts` 0.21 → **0.22**（采集正交化 P1/P2 契约补强），
  与网关/agentd 共用同一份 contracts，避免依赖图出现两份类型互不兼容的 contracts。

## [0.29.0] - 2026-12-19

### 新增

- **采集域与结果状态闭集**：`spec::collection_kind`（7 个指标域及 `target_kind()` 映射）、
  `provider::outcome_status` 与 `provider::target_status`，供采集端与消费端共用，
  避免字符串拼写漂移导致样本静默丢失。
- `MetricsTargetViewEntry` / `MetricsCollectionOutcome` / `MetricsCollectionTargetSample`
  增加 `validate()`，校验采集域与状态闭集。

### 变更

- `names::label::TARGET_KIND` 文档覆盖 `kafka` / `mysql` / `pg` / `doris`；
  采集记账可覆盖全部指标域。

## [0.28.0] - 2026-12-19

### 变更

- 依赖 `wist-contracts` 0.20 → **0.21**（采集正交化契约与闭集校验）。

### 兼容性

- 仅依赖基线抬版；消费方需与本仓共同使用 `wist-contracts` 0.21。

## [0.27.0] - 2026-12-18

### 变更

- 依赖 `wist-contracts` 0.19 → **0.20**（调查题面注册表与迁出通道契约）。

## [0.26.0] - 2026-12-17

### 变更

- 依赖 `wist-contracts` 0.18 → **0.19**：采集来源 `InternalFlow` 改名 `WatchFlow`，
  本 crate 的指标注册表随之抬版。

### 兼容性

- 破坏性（0.x 次版本）：下游必须同时抬 `wist-contracts` 0.19 与本 crate。

## [0.25.0] - 2026-12-13

### 变更

- 依赖 `wist-contracts` 0.17 → **0.18**：契约新增办公终端三面
  （`session` / `autostart` / `device`），本 crate 的指标注册表随之抬版。

### 兼容性

- 破坏性（0.x 次版本）：下游必须同时抬 `wist-contracts` 0.18 与本 crate。

## [0.24.2] - 2026-12-11

### 修复（指定网卡的全流量指标没有注册 → 被静默丢弃）

`host.net.interface_{receive,transmit}_bytes` 在采集端（`wist-agentd` 的
`collect_internet_traffic_facts`）一直有产出，但注册表里只有 `host.net.internet_*`。
`push_metric_sample` 找不到 spec 就直接 `return`，于是这两个 fact **一条样本都不发**，
现场表现为「`wist.nic_flow/v1` 记录正常上送、VictoriaMetrics 里一条
`system_network_interface_*` 序列都没有」（2026-12-11 现场确认）。

新增两条 spec（形状与 `internet_*` 完全一致，口径不同）：

- `system_network_interface_receive_bytes_total`（`host.net.interface_receive_bytes`）：
  `By` / `counter_i64` / `device`；
- `system_network_interface_transmit_bytes_total`（`host.net.interface_transmit_bytes`）：
  `By` / `counter_i64` / `device`。

口径：这一族**不做地址过滤**（东西向也算），同一张卡两个面都授权时两族各计一次，
**不得相加**。补 `interface_traffic_is_counted_per_device` 钉住形状。

## [0.24.1] - 2026-12-09

### 新增（agent 自观测：丢数据量化 + 待发队列 / 重发口径）

**「丢了多少」与「只是还没发」分开计。** FLOW 帧改成有界待发队列 + 重发之后，
账必须分四份记，否则分不清「丢了」与「还在路上」：

- `agent_uplink_dropped_samples_total`：指标帧失败时没送出去的采样条数。
- `agent_flow_records_collected_total`（counter）：采集量，**重发不入账** —— 送达率的分母。
- `agent_flow_records_sent_total`（counter）：送达量，含重发成功。
- `agent_flow_pending_records` / `agent_flow_pending_bytes` / `agent_flow_pending_oldest_age_seconds`
  （gauge）：在途队列的深度、占用、最老一条的年龄。
- `agent_flow_uplink_retried_records_total`（counter）：重发救回的量（只用于观测，不进采集量）。
- `agent_flow_uplink_dropped_records_total`：**最终丢弃**的总和（三个丢因之和），
  不再包含「只是暂时没发出去」的记录。丢因拆开：
  `agent_flow_overflow_dropped_records_total`（队列满丢最旧）、
  `agent_flow_expired_dropped_records_total`（超过存活时间 / 主动放弃）、
  `agent_flow_unretryable_dropped_records_total`（写了一半，重发会重复计数）。
- `agent_flow_kernel_dropped_packets_total`：内核侧丢弃的包数（BPF `drops`：噪声/不支持协议/聚合表更新失败）。
- 计数器都是 `counter_i64`、0 也发；gauge 也是 0 也发（否则排空后页面会停在最后非零值）。
  全部加入 `names::agent::ALL_SELF_METRICS`；与「中断轮次」`agent_uplink_metrics_failed_total` 分工：
  前者回答「丢了多少」，后者回答「断了几次」。

不变量：`collected == sent + pending + dropped`。

## [0.24.0] - 2026-12-05

### 新增（数据库 P1 指标 spec）

把之前的「连通性 / 容量」子集补成能看诊断信号的 P1（这里只注册 spec，采集端在 `wist-agentd`）：

- **PostgreSQL**：客户端连接数按状态拆分（`pg_connections_client{state}`）、阻塞会话数 /
  最长阻塞查询时长、长事务与「事务中空闲」时长、按等待类型的会话数、checkpoint 请求与
  写回 buffer 数、WAL 字节与 buffer 满次数、按 `op × backend` 的 IO 字节、临时文件数、
  死元组 TopN（`{table}`，`schema.rel`）、事务 ID 年龄、复制槽保留字节 / 非活跃槽数、
  归档失败次数。
- **MySQL**：线程创建数、磁盘临时表、InnoDB 行锁等待次数与总时长、InnoDB 读行数、
  打开文件 / 表数、最长事务时长、阻塞事务数。
- **Doris**：数据用量（`DataUsedCapacity` 缺失回落 `DataUsed`）、使用率 / 单盘最高使用率、
  BE 内存与上限、CPU 核数、运行中查询数。
- 新增 label 键：`wait_type` / `op` / `backend` / `table` / `slot`（闭集，随 spec 校验）。

## [0.23.0] - 2026-12-02

### 新增（注册项：主机磁盘 IOPS / 互联网流量 / 文件系统身份）

- `system_disk_read_iops` / `system_disk_write_iops`（`host.disk.{read,write}_iops`）：
  `gauge_f64`，单位 `1/s`，label `device`。采集端按固定 **60s** 窗口从
  `system_disk_{reads,writes}_total` 派生的便利值；累计量仍是权威源（查询层可用 `rate()`
  重算），属于规范 §4.1 的固定窗口例外（与 `system_cpu_usage_ratio` 同类）。
- `system_network_internet_receive_bytes_total` /
  `system_network_internet_transmit_bytes_total`（`host.net.internet_{receive,transmit}_bytes`）：
  `counter_i64`，单位 `By`，label `device`（**被观测网卡**，不是主机全部网卡）。
  与流采集的 `FlowScope::Internet` 同口径（任意一端是公网；L3 字节，∑ `skb->len`）。
- `system_filesystem_info`（`host.filesystem.info`）：`gauge_i64`，单位 `1`，
  label `mountpoint`,`fstype`,`device`,`disk_kind`；值恒为 1，回答「这个挂载点是哪块盘、
  什么介质」。容量 / inode 测量序列**不带**新 label，读取时按 `mountpoint` 关联。

### 新增（label 词汇）

- `label::DISK_KIND`：值域 `ssd` / `hdd` / `unknown`（只判旋转介质，判不出写 `unknown`）；
  label 闭集 **19 → 20**。

## [0.22.1] - 2026-11-30

### 变更

- 依赖 `wist-contracts 0.17`（联带发版；指标名 / 单位语义未变）。

## [0.22.0] - 2026-11-27

### 变更（依赖）

- 对齐 `wist-contracts 0.16.0`（新增主机流记录契约 `host_flow`）。本仓代码无改动；
  对外暴露 contracts 类型，**必须与 contracts 0.16 一起用**。

## [0.21.0] - 2026-11-26

### 变更（依赖）

- 对齐 `wist-contracts 0.15.0`（新增采集来源 `HostFlow`）。本仓代码无改动；
  对外暴露 contracts 类型，必须与 contracts 0.15 一起用。

## [0.20.2] - 2026-11-22

### 变更（依赖）

- 对齐 `wist-contracts 0.14.0`。本仓代码无改动；对外暴露 contracts 类型，
  必须与 contracts 0.14 一起用。

## [0.20.1] - 2026-11-22

### 变更（依赖）

- 对齐 `wist-contracts 0.13.0`（新增 `ActionPlanStep.args`）。本仓代码无改动；
  对外暴露 contracts 类型，必须与 contracts 0.13 一起用。

## [0.20.0] - 2026-11-21

### 变更（依赖）

- 对齐 `wist-contracts 0.12.0`（新增采集来源 `KeyProcessMetrics`）。本仓代码无改动；
  `spec::` / `provider::` / `target::` / `names::` 对外暴露 contracts 类型，所以随 contracts 升 minor。
- 必须与 contracts 0.12 **一起用**：本版不能与 contracts 0.11 混用，否则树里会出现两份
  contracts，跨边界的 `StringKeyValue` / 枚举对不上。

## [0.19.0] - 2026-11-10

### 变更（依赖）

- 对齐 `wist-contracts 0.11.0`（采集状态改多字段正交模型）。指标注册表本身没有改动；
  `spec::` / `provider::` / `target::` 对外暴露 contracts 类型，所以随 contracts 升 minor。

### 文档

- `names::agent` 的文档更正：自观测指标**带** `instance`（与主机指标一致，host resource id），
  这样才能与 `system_host_info` 关联出 `host_ip`。此前注释写着「没有 `instance` label」，
  已不是事实（行为自 agentd 0.31.1 起）。

## [0.18.0] - 2026-11-09

### 新增

- 注册主机整机 CPU 使用率 `system_cpu_usage_ratio`
  （fact `host.cpu.usage_ratio`，`gauge_f64`，单位 `1`，无动态 label）：
  采集端按固定 60s 窗口从 `system_cpu_seconds_total{mode="idle"}` 派生，
  `usage = 1 - idle 增量 / (经过时间 × 核数)`，取值 0–1。累计量仍是权威源。

### 为什么

看板与调用方只想问「这台机器现在忙不忙」，不想在每条查询里重复写
`1 - avg by (agent, instance) (rate(system_cpu_seconds_total{mode="idle"}[60s]))`。
核维度已在窗口内平均，所以这条序列不带 `cpu` / `mode`，一台主机只有一个值。

## [0.17.0] - 2026-11-05

### 新增

- 新采集域 `doris_metrics`（Doris：连 FE 的 MySQL 协议口读 BE 视图），4 条指标：
  `doris_be_up`、`doris_be_capacity_bytes`、`doris_be_available_bytes`、`doris_be_tablets`。
- `names::label` 新增 `BE`（`be`），并纳入 `ALL_LABELS` 闭集。

### 为什么

Doris 的容量与 tablet 分布是「哪台 BE 先扛不住」的唯一早期信号，而一台 FE 管多个 BE ——
必须按 BE 拆序列，只报集群合计会把「一台写满、其余空闲」看成「整体还有 60%」。
存活同理：BE 掉一台时，该 BE 的序列应当**消失**（不补 0），合计值不能掩盖。

P0 不碰审计日志与 compaction 明细（见运行时文档 §12.1-7 的定案），那些在 P1 扩展里。

## [0.16.0] - 2026-11-05

### 新增

- 新采集域 `pg_metrics`（PostgreSQL，SQL 直采，不依赖 exporter），13 条指标：
  - 存活与容量：`pg_up`、`pg_uptime_seconds`、`pg_connections_current`、`pg_connections_max`、
    `pg_database_size_bytes`；
  - 事务与错误（计数器）：`pg_xact_commit_total`、`pg_xact_rollback_total`、`pg_deadlocks_total`；
  - IO：`pg_temp_bytes_total`、`pg_disk_read_bytes_total`、`pg_cache_hit_bytes_total`
    （`blks_read` / `blks_hit` 在采集侧按 8 KiB 块换算成字节，消费方不需要知道 `BLCKSZ`）；
  - 复制：`pg_replication_lag_seconds`、`pg_replication_running`。

### 为什么

PG 的故障面集中在「连接打满、事务回滚/死锁突然变多、临时文件暴涨、备库跟不上」。
这四类在 `system_*` 主机指标上完全看不见，而 `pg_stat_database` / `pg_stat_activity`
不需要任何扩展、只读账号即可读。

两条口径约定：

- **只在备库上**出复制序列（主库不出，**不补 0**）；
- 备库还没回放过事务时只出 `running=0`，不出延迟（延迟为 NULL 不能当 0）。

## [0.15.0] - 2026-11-05

### 新增

- 新采集域 `mysql_metrics`（MySQL / TiDB，SQL 直采，不依赖 exporter），15 条指标：
  - 存活与容量：`mysql_up`、`mysql_uptime_seconds`、`mysql_connections_current`、`mysql_connections_max`、
    `mysql_threads_running`；
  - 流量与错误（计数器）：`mysql_queries_total`、`mysql_slow_queries_total`、`mysql_aborted_connects_total`、
    `mysql_received_bytes_total`、`mysql_sent_bytes_total`；
  - InnoDB：`mysql_innodb_buffer_pool_pages`、`mysql_innodb_buffer_pool_pages_free`、
    `mysql_innodb_buffer_pool_size_bytes`；
  - 复制：`mysql_replication_lag_seconds`、`mysql_replication_running`。

### 为什么

MySQL 的故障面与 Kafka 不同：连接打满、慢查询堆积、buffer pool 抖动、复制断掉——这四类
占了现场绝大多数。前两类靠 `Threads_connected` / `Threads_running` / `SQL 计数器` 就能看出来，
后两类必须看 `SHOW REPLICA STATUS` 与 InnoDB 页数，`system_*` 主机指标完全看不见。

读数**全部**来自 `SHOW GLOBAL STATUS` / `SHOW GLOBAL VARIABLES` / `SHOW REPLICA STATUS`，
不需要 `performance_schema`、审计日志或任何插件（只读账号的最小权限就能采）。

两条口径约定：

- 不是副本就不出 `mysql_replication_*` 序列（**不补 0**）；
- `mysql_up` 只在本轮查询成功时出，连接失败时段里没有样本。

## [0.14.0] - 2026-11-05

### 新增

- `spec::METRIC_SPECS` 新增三条 Kafka 指标：
  - `kafka_consumergroup_lag`（fact `kafka.consumergroup.lag`，label `group` / `topic`，P0）；
  - `kafka_consumergroup_state`（fact `kafka.consumergroup.state`，label `group` / `state`，一热）；
  - `kafka_log_dir_usable_bytes`（fact `kafka.log_dir.usable_bytes`，`By`）。
- `names::label` 新增 `GROUP` / `TOPIC`，并纳入 `ALL_LABELS` 闭合表。

### 为什么

前两条回答「消费跟不跟得上」——`kafka_consumergroup_lag` 是 Kafka 侧唯一能反映业务积压的
指标，单看 partition / ISR / 容量都看不出来（集群完美但消费停了）。`state` 用来区分「积压
因为在 rebalance」还是「消费者真的慢了」。

`kafka_log_dir_usable_bytes` 来自 `DescribeLogDirs` v4 的 `usable_bytes`：主机侧的
`system_filesystem_usage_ratio` 才是整盘分母，而 Kafka 侧的可用空间能对应到它自己的卷，
排障时「Kafka 说快满了、主机说还有 40%」这种分歧必须两边都能看到。

组名 / topic 是**业务标识**（会随上下线变化），所以只做 label，不参与 `instance` 身份。

## [0.13.0] - 2026-11-04

### 新增

- `names::label` 新增主机身份 label：`HOST_NAME` / `HOST_IP` / `OS` / `ARCH` / `KERNEL`，
  并纳入 `ALL_LABELS` 闭合表。
- `spec::METRIC_SPECS` 新增主机身份 info 指标 `system_host_info`（fact `host.info`，值恒为 1）：
  `host_name` / `host_ip` / `os` / `arch` / `kernel` 只在这一条序列上，测量序列身份不变。

### 为什么

主机名 / IP / 系统 / 架构 / 内核是「这是哪台机器」的必需信息，但以前只存在于控制面注册表（且
注册表只存 `node_id` / `hostname` / `ip_addresses`，`os` / `arch` / 内核根本没人存）。
把这些值平铺到 `system_*` 测量序列上会让历史在改名/换 IP/内核升级时断成两段，所以集中到一条
info 指标：变化只替换这一条序列。

## [0.12.0] - 2026-11-04

### 新增

- `kafka_log_dir_size_bytes`：broker 全部 log dir 的合计大小（V1.1 的容量面）。

### 为什么

「快写满了吗」需要容量。`DescribeLogDirs` v0 只给每个分区的 `size`，不给磁盘总量；
**分母不在这里编造** —— 同一节点上的 `system_filesystem_usage_ratio{mountpoint=…}`
本来就是权威口径（agentd 已在采）。Kafka 侧的职责只是回答「这个 broker 占了多少」。

## [0.11.0] - 2026-11-04

### 新增

- 注册 `kafka_broker_metrics` 采集域与 5 个指标声明：`kafka_broker_up` /
  `kafka_broker_role_is_controller` / `kafka_partition_count` /
  `kafka_partition_under_replicated` / `kafka_partition_offline`。
- 命名空间闭集增加 `kafka`（规范 §2.2）。

### 为什么

Kafka 指标改由 agentd 的协议探针采集（不依赖 Prometheus / exporter）。
broker 身份走 `instance = kafka:<cluster_key>:<broker_id>`，不新增 label ——
与规范 §3「`instance` 是被监控对象的稳定身份」一致，也不给 VM 线协议加一条只有 Kafka 用的键。

## [0.10.0] - 2026-11-03

### 新增

- `names::agent` 补齐全部自观测指标：`UPLINK_METRICS_FAILED_TOTAL` / `COLLECT_TARGETS`，
  并新增闭合表 `ALL_SELF_METRICS`（写入端用它断言「产出的名字都在这张表里」）。
- `names::label` 补齐注册表里出现的动态 label 键（`device` / `cpu` / `mode` / `state` /
  `target_kind` / `outcome`）与闭合表 `ALL_LABELS`。

### 为什么

上一版只收了趋势需要的五个名字，agentd 写侧仍在硬编码 `agent_uplink_metrics_failed_total` /
`agent_collect_targets` 与九个 label 键。补齐后写入端可以全面引用常量，由 `ALL_SELF_METRICS` /
`ALL_LABELS` 做闭合断言——新增名字时测试先红，而不是上线后“多了一条没人认识、也没人查的序列”。

## [0.9.0] - 2026-11-03

### 新增

- **`names` 模块：规范指标名与 label 键的唯一来源**。新增 `names::agent`（agent 自观测
  `agent_memory_bytes` / `agent_cpu_ratio` / `agent_cpu_cores` / `agent_admin_latency_seconds` /
  `agent_discovery_policy_version` 与趋势清单 `HISTORY`）、`names::label`（`agent` / `instance` /
  `disk_role` / `mountpoint` / `fstype`），以及单位换算 `ratio_to_percent` / `percent_to_ratio` /
  `seconds_to_millis` / `millis_to_seconds`。

### 为什么

写侧与读侧各自手写名字会漂：`wist-agentd` 0.21 改成规范下划线名后，管理面读趋势仍在查旧点分名
（`agent.cpu.percent`），两侧单测都能过，而“Agent 总览”的资源曲线一直是空的。名字收进本 crate 后，
改名只能改到这里；读取方（`wist-gateway` / `wist-center`）与写入方（`wist-agentd`）引用同一份常量。

## [0.8.0] - 2026-11-03

### 变更（不兼容）

- **对齐 `wist-contracts` 0.10**：注册表里的类型来自 contracts，消费方需同批升级，
  否则 cargo 会同时保留两份 contracts、跨边界类型对不上（mismatched types）。

## [0.7.0] - 2026-11-03

### 变更（不兼容）

- **删除旧名注册表**：`LEGACY_METRIC_SPECS` 整体移除，`find_metric_spec` 只返回规范名。
  旧名（`system.memory.total` 这类点分写法）不再被注册表认知，采集侧必须停止产出
  `legacy.*` fact。升级后旧看板的对应曲线停止新增。

## [0.6.0] - 2026-11-03

### 新增

- **指标注册表按指标规范 v1 收敛**：`MetricSpec` 提供 `name` / `unit` / `value_type` /
  `const_labels` / `dynamic_labels` / `semconv_ref`，消费方可以直接用注册表校验
  线上序列的名字、单位与 label，不用再各自维护一份名单。
- **`LEGACY_METRIC_SPECS` 旧名表**：双写期需要的旧名集中登记（`fact_key` 带 `legacy.` 前缀、
  保留旧单位），与规范名表物理隔离。
- **`MetricsCollectionOutcome.dropped_targets`**：超出采样上限的目标数，
  让“图里只有三个进程”这类截断从数据侧可见。

### 变更（不兼容）

- 指标名改为 Prometheus 形态（`snake_case` + 单位后缀，counter 以 `_total` 结尾），
  比例统一为 `*_ratio`（0–1）。按旧名查询或匹配的消费方需要同步切换。
- 用结构体字面量构造 `MetricsCollectionOutcome` 的消费方需要补 `dropped_targets`
  （反序列化旧 JSON 不受影响）。

## [0.5.0] - 2026-10-19

### 新增

- **带标签的采集事实 `MetricsLabeledFact`**：`key` / `value` / `labels`，用于同一 fact key
  下的多个实例（如不同挂载点）。`MetricsCollectionOutcome` 与
  `MetricsCollectionTargetSample` 新增 `labeled_facts`（可选，旧 JSON 兼容）。
- **逐挂载点容量指标 spec**：`host.filesystem.{usage_percent,total_kb,available_kb}` →
  `system.filesystem.{usage,total,available}`。

### 变更（不兼容）

- 两个结果结构体新增字段，使用结构体字面量构造的消费方需要补 `labeled_facts`。

## [0.4.0] - 2026-10-18

### 变更（不兼容）

- **对齐 `wist-contracts` 0.9**：依赖升到 `0.9`。消费方需同样升到 `wist-contracts` 0.9
  （否则 cargo 会同时保留 0.8 / 0.9，跨边界类型对不上）。

## [0.3.0] - 2026-10-11

### 变更（不兼容）

- **对齐 `wist-contracts` 0.8**（agent 本地运行配置移出，删 `agent_config` 模块）。本 crate 的指标
  spec / provider 抽象不变；但公开 API 里用 `wist_contracts` 的领域类型，**消费方需同样升到
  `wist-contracts` 0.8**。

## [0.2.0] - 2026-10-09

### 变更（不兼容）

- **对齐 `wist-contracts` 0.7**：依赖由 `0.3` 升到 `0.7`。本 crate 在公开 API 里用
  `wist_contracts::discovery::StringKeyValue`，**消费方需同样升到 `wist-contracts` 0.7** ——
  否则依赖图里出现两版 `wist_contracts`，跨边界类型对不上。

## [0.1.6] - 2026-10-05

### 变更

- 依赖 `wist-contracts` 由 `0.2` 升到 **`0.3`**：对齐「agent 注册/续期报文迁到 `wist-api`」后的
  契约版本。本 crate 的指标 spec / provider 抽象不变，使用者无需改动调用。
