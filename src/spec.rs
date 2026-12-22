//! 指标契约（spec）：把采集侧 runtime fact 规范化成指标的声明式映射。
//!
//! 这里是《指标数据规范》的机器可读副本：指标名、单位、值类型、label 只在此定义一次。
//! 新增一个指标 = 加一行，不改采集与规范化逻辑。
//!
//! 规范要点（由本模块的测试固化）：
//! - 名字全小写、下划线分隔，单位用后缀承载（`_bytes` / `_seconds` / `_ratio` / `_iops`）；
//! - 单位闭集 `By` / `s` / `1` / `1/s`；计数器名以 `_total` 结尾；
//! - 域由 `collection_kind` 决定，进名字首段，不再用 label 重复；
//! - label 白名单由 `const_labels` / `dynamic_labels` 声明。

/// 指标采集域的闭集（`MetricSpec.collection_kind` / `MetricsCollectionOutcome.collection_kind` 的取值）。
///
/// 这是指标侧的唯一真源：注册表、provider 输出、agentd 消费方都从这里取常量，
/// 不再各自写字符串字面量（否则拼写漂移只会静默丢样本）。
pub mod collection_kind {
    pub const HOST_METRICS: &str = "host_metrics";
    pub const PROCESS_METRICS: &str = "process_metrics";
    pub const CONTAINER_METRICS: &str = "container_metrics";
    pub const KAFKA_BROKER_METRICS: &str = "kafka_broker_metrics";
    pub const MYSQL_METRICS: &str = "mysql_metrics";
    pub const PG_METRICS: &str = "pg_metrics";
    pub const DORIS_METRICS: &str = "doris_metrics";

    pub const ALL: &[&str] = &[
        HOST_METRICS,
        PROCESS_METRICS,
        CONTAINER_METRICS,
        KAFKA_BROKER_METRICS,
        MYSQL_METRICS,
        PG_METRICS,
        DORIS_METRICS,
    ];

    pub fn is_valid(value: &str) -> bool {
        ALL.contains(&value.trim())
    }

    /// 采集域到 `agent_collect_targets` 的 `target_kind` label 值。
    ///
    /// 七个域都要有去向：以前只映射 host/process/container，其余域被静默跳过，
    /// 外部数据库 / Kafka 采集在采集记账指标里看不见。
    pub fn target_kind(value: &str) -> Option<&'static str> {
        Some(match value.trim() {
            HOST_METRICS => "host",
            PROCESS_METRICS => "process",
            CONTAINER_METRICS => "container",
            KAFKA_BROKER_METRICS => "kafka",
            MYSQL_METRICS => "mysql",
            PG_METRICS => "pg",
            DORIS_METRICS => "doris",
            _ => return None,
        })
    }
}

/// 一个指标的声明：某个采集域的某个 runtime fact 规范化成什么指标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricSpec {
    /// 采集域（见 [`collection_kind`]：主机 / 进程 / 容器 / Kafka / MySQL / PG / Doris）。
    pub collection_kind: &'static str,
    /// 采集侧 runtime fact 键（必须单位中立，值已是 `unit` 单位）。
    pub fact_key: &'static str,
    /// 规范化后的指标名（snake_case，单位后缀在后）。
    pub name: &'static str,
    /// 单位：`By` / `s` / `1` / `1/s`（每秒操作数）。
    pub unit: &'static str,
    /// 值类型：`gauge_i64` / `gauge_f64` / `counter_i64` / `counter_f64`。
    pub value_type: &'static str,
    /// 规范化层写入的常量 label（如 `disk_role=system`）。
    pub const_labels: &'static [(&'static str, &'static str)],
    /// 来自采集事实的动态 label 键（如 `mountpoint` / `device` / `state`）。
    pub dynamic_labels: &'static [&'static str],
    /// OpenTelemetry 语义约定对齐项；无对应时为空串。
    pub semconv_ref: &'static str,
}

const NO_CONST: &[(&str, &str)] = &[];
const NO_LABELS: &[&str] = &[];

/// 指标注册表（新增指标 = 在这里加一行）。
pub const METRIC_SPECS: &[MetricSpec] = &[
    // ---- 主机：身份（info 指标）----
    // 一条 1 值序列承载「这是哪台机器」：主机名 / 主 IP / 系统 / 架构 / 内核。
    // 这些值会变（改名、换 IP、内核升级），所以**只**放在 info 指标上；测量序列的
    // 身份仍是 `(name, agent, instance)`，变一个 IP 只替换这一条序列，不会切断历史。
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.info",
        name: "system_host_info",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["host_name", "host_ip", "os", "arch", "kernel"],
        semconv_ref: "host.name / host.ip",
    },
    // ---- 主机：CPU ----
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.loadavg.1m",
        name: "system_load_average_1m",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.cpu.load_average.1m",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.loadavg.5m",
        name: "system_load_average_5m",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.cpu.load_average.5m",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.loadavg.15m",
        name: "system_load_average_15m",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.cpu.load_average.15m",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.cpu.seconds",
        name: "system_cpu_seconds_total",
        unit: "s",
        value_type: "counter_f64",
        const_labels: NO_CONST,
        dynamic_labels: &["cpu", "mode"],
        semconv_ref: "system.cpu.time",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        // 整机 CPU 使用率（0–1）：采集侧按固定窗口从 `mode="idle"` 的累计秒派生。
        // 分母 = 经过时间 × 核数；**分子是 idle**，使用率取 `1 - idle_ratio`。
        // 不带 `cpu` / `mode`：核维度已在窗口内取平均，留下会让「整机一个值」裂成多条序列。
        fact_key: "host.cpu.usage_ratio",
        name: "system_cpu_usage_ratio",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.cpu.utilization",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.uptime.seconds",
        name: "system_uptime_seconds",
        unit: "s",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.uptime",
    },
    // ---- 主机：内存 ----
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.memory.total_bytes",
        name: "system_memory_total_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.memory.limit",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.memory.available_bytes",
        name: "system_memory_available_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.memory.usage",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.memory.usage_ratio",
        name: "system_memory_usage_ratio",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.memory.utilization",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.memory.swap_total_bytes",
        name: "system_memory_swap_total_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.paging.limit",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.memory.swap_free_bytes",
        name: "system_memory_swap_free_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "system.paging.usage",
    },
    // ---- 主机：磁盘容量（按角色汇总） ----
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.system.usage_ratio",
        name: "system_disk_usage_ratio",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: &[("disk_role", "system")],
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.system.total_bytes",
        name: "system_disk_total_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: &[("disk_role", "system")],
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.system.available_bytes",
        name: "system_disk_available_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: &[("disk_role", "system")],
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.data.usage_ratio",
        name: "system_disk_usage_ratio",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: &[("disk_role", "data")],
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.data.total_bytes",
        name: "system_disk_total_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: &[("disk_role", "data")],
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.data.available_bytes",
        name: "system_disk_available_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: &[("disk_role", "data")],
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.data.mounts",
        name: "system_disk_mounts",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: &[("disk_role", "data")],
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- 主机：磁盘 I/O（按设备） ----
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.read_bytes",
        name: "system_disk_read_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.disk.io",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.written_bytes",
        name: "system_disk_written_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.disk.io",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.reads",
        name: "system_disk_reads_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.disk.operations",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.writes",
        name: "system_disk_writes_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.disk.operations",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.io_time_seconds",
        name: "system_disk_io_time_seconds_total",
        unit: "s",
        value_type: "counter_f64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.disk.io_time",
    },
    // 每秒操作数（IOPS）：采集端按固定 60s 窗口从上面的 `reads` / `writes` 累计计数派生。
    // 累计量仍是权威源（查询层可用 `rate()` 重算）；这两条只是给不写 PromQL 的调用方的便利值，
    // 与 `system_cpu_usage_ratio` 同一例外（规范 §4.1）。
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.read_iops",
        name: "system_disk_read_iops",
        unit: "1/s",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.disk.operations",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.disk.write_iops",
        name: "system_disk_write_iops",
        unit: "1/s",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.disk.operations",
    },
    // ---- 主机：逐挂载点文件系统 ----
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.filesystem.usage_ratio",
        name: "system_filesystem_usage_ratio",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: &["mountpoint", "fstype"],
        semconv_ref: "system.filesystem.utilization",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.filesystem.total_bytes",
        name: "system_filesystem_total_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["mountpoint", "fstype"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.filesystem.available_bytes",
        name: "system_filesystem_available_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["mountpoint", "fstype"],
        semconv_ref: "system.filesystem.usage",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.filesystem.inodes",
        name: "system_filesystem_inodes",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["mountpoint", "fstype"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.filesystem.inodes_free",
        name: "system_filesystem_inodes_free",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["mountpoint", "fstype"],
        semconv_ref: "",
    },
    // ---- 主机：文件系统身份（info 指标） ----
    // 一个挂载点一条 1 值序列，回答「这块盘是什么」：设备、文件系统类型、介质类型。
    // 容量 / inode 等测量序列**不重复**这些维度（规范 §10.1 磁盘条目：`device` 只承载 I/O）。
    // 这些属性不常变，用 info 指标承载，避免给每条容量序列加 label 断历史。
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.filesystem.info",
        name: "system_filesystem_info",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["mountpoint", "fstype", "device", "disk_kind"],
        semconv_ref: "",
    },
    // ---- 主机：互联网出入流量（eBPF 流采集的窗口累计） ----
    // 只含「一端是公网」的流量（`FlowScope::Internet`）；数据源是 60s 流窗口的 `bytes`
    // （Σ `skb->len`，L3、不含 L2）。流采集没运行 / 还没有 settled 窗口时没有序列。
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.internet_receive_bytes",
        name: "system_network_internet_receive_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.io",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.internet_transmit_bytes",
        name: "system_network_internet_transmit_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.io",
    },
    // ---- 主机：指定网卡的全流量（`InterfaceFlow` / `FlowScope::Full`） ----
    // 与 `internet_*` **同一份窗口字节、不同口径**：这一族不做地址过滤（东西向也算），
    // 同一张卡两面都授权时两族各计一次 —— 两条序列**绝不能相加**。
    // 名字必须带 `interface`：裸 `system_network_*` 会让人以为它是整机网卡总量。
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.interface_receive_bytes",
        name: "system_network_interface_receive_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.io",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.interface_transmit_bytes",
        name: "system_network_interface_transmit_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.io",
    },
    // ---- 主机：网卡硬件累计计数（Windows NIC counters） ----
    // 与上面的流面字节**不是同一口径**：这里是 `GetIfTable2` / `MIB_IF_ROW2` 的
    // 自开机累计值，不是 eBPF 的 60s 流窗口，也不做公网/东西向过滤。
    // 单独用 `nic_*` 命名，避免把接口计数器混进 `internet_*` 或流采样的 `interface_*`。
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.receive_bytes",
        name: "system_network_nic_receive_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.io",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.transmit_bytes",
        name: "system_network_nic_transmit_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.io",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.receive_packets",
        name: "system_network_nic_receive_packets_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.packets",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.transmit_packets",
        name: "system_network_nic_transmit_packets_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.packets",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.receive_errors",
        name: "system_network_nic_receive_errors_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.errors",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.transmit_errors",
        name: "system_network_nic_transmit_errors_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.errors",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.receive_discards",
        name: "system_network_nic_receive_discards_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.dropped",
    },
    MetricSpec {
        collection_kind: "host_metrics",
        fact_key: "host.net.nic.transmit_discards",
        name: "system_network_nic_transmit_discards_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["device"],
        semconv_ref: "system.network.dropped",
    },
    // ---- 进程 ----
    MetricSpec {
        collection_kind: "process_metrics",
        fact_key: "process.memory.rss_bytes",
        name: "process_memory_rss_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "process.memory.usage",
    },
    MetricSpec {
        collection_kind: "process_metrics",
        fact_key: "process.cpu.seconds",
        name: "process_cpu_seconds_total",
        unit: "s",
        value_type: "counter_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "process.cpu.time",
    },
    MetricSpec {
        collection_kind: "process_metrics",
        fact_key: "process.state",
        name: "process_state",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["state"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "process_metrics",
        fact_key: "process.pid",
        name: "process_pid",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- 容器 ----
    MetricSpec {
        collection_kind: "container_metrics",
        fact_key: "process.memory.rss_bytes",
        name: "container_memory_rss_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "container.memory.usage",
    },
    MetricSpec {
        collection_kind: "container_metrics",
        fact_key: "process.cpu.seconds",
        name: "container_cpu_seconds_total",
        unit: "s",
        value_type: "counter_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "container.cpu.time",
    },
    MetricSpec {
        collection_kind: "container_metrics",
        fact_key: "process.state",
        name: "container_state",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["state"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "container_metrics",
        fact_key: "container.pid",
        name: "container_pid",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- Kafka broker（协议探针，不依赖 exporter）----
    // 名字空间 `kafka` 见规范 §2.2。目标身份走 `instance`
    // （`kafka:<cluster_key>:<broker_id>`），所以这几条都不带动态 label。
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        fact_key: "kafka.broker.up",
        name: "kafka_broker_up",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        fact_key: "kafka.broker.is_controller",
        name: "kafka_broker_role_is_controller",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        fact_key: "kafka.partition.count",
        name: "kafka_partition_count",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        fact_key: "kafka.partition.under_replicated",
        name: "kafka_partition_under_replicated",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        fact_key: "kafka.log_dir.size_bytes",
        name: "kafka_log_dir_size_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        // 集群级：离线分区没有 leader，归到具体 broker 会重复计数。
        fact_key: "kafka.partition.offline",
        name: "kafka_partition_offline",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        // 消费积压：`log_end_offset - committed_offset`，按 topic 求和。
        // 组名与 topic 都是业务标识，只能做 label（instance 仍是 `kafka:<cluster>`）。
        fact_key: "kafka.consumergroup.lag",
        name: "kafka_consumergroup_lag",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["group", "topic"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        // 一热：取值（`stable` / `rebalancing` / `empty` / `dead`）进 `state` label，样本值恒 1。
        fact_key: "kafka.consumergroup.state",
        name: "kafka_consumergroup_state",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["group", "state"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "kafka_broker_metrics",
        // 可用空间：`DescribeLogDirs` v4 的 `usable_bytes` 之和。
        // 仍然是「Kafka 自己的卷」，整盘分母仍由 `system_filesystem_*` 负责。
        fact_key: "kafka.log_dir.usable_bytes",
        name: "kafka_log_dir_usable_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- MySQL / TiDB（SQL 探针，不依赖 exporter）----
    // 目标身份走 `instance`（`mysql:<host>:<port>`），所以这几条不带动态 label。
    // 读数全部来自 `SHOW GLOBAL STATUS` / `SHOW GLOBAL VARIABLES` / 复制状态，
    // 不需要 `performance_schema` 与审计日志（只读账号最小权限就能采）。
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.up",
        name: "mysql_up",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.uptime.seconds",
        name: "mysql_uptime_seconds",
        unit: "s",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // 当前连接数 / 上限一起给：只看 `connections_current` 判断不了「离打满还有多远」。
        fact_key: "mysql.connections.current",
        name: "mysql_connections_current",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "db.client.connections.usage",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.connections.max",
        name: "mysql_connections_max",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "db.client.connections.max",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // 真正在跑的线程数：连接数正常但这里打满，说明有慢查询堆着。
        fact_key: "mysql.threads.running",
        name: "mysql_threads_running",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // `Questions` 是自启动以来的累计值（计数器），重启归零由查询侧处理断点。
        fact_key: "mysql.queries.total",
        name: "mysql_queries_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.slow_queries.total",
        name: "mysql_slow_queries_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.aborted_connects.total",
        name: "mysql_aborted_connects_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.bytes_received.total",
        name: "mysql_received_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.bytes_sent.total",
        name: "mysql_sent_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // buffer pool 的「页数 / 空闲页数」成对给：命中率与是否在抖动都能从这里推。
        fact_key: "mysql.innodb.buffer_pool.page_count",
        name: "mysql_innodb_buffer_pool_pages",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.innodb.buffer_pool.page_free_count",
        name: "mysql_innodb_buffer_pool_pages_free",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // 配置值（`innodb_buffer_pool_size` 变量），不是「已用」：已用看下面两条页数。
        fact_key: "mysql.innodb.buffer_pool.size_bytes",
        name: "mysql_innodb_buffer_pool_size_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // 复制延迟：`Seconds_Behind_Source`。**不是副本就不出这条序列**（不补 0）。
        fact_key: "mysql.replication.lag_seconds",
        name: "mysql_replication_lag_seconds",
        unit: "s",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // IO 与 SQL 两个线程都 Yes 才算 1；断一个就是 0（延迟读数此时不可信）。
        fact_key: "mysql.replication.running",
        name: "mysql_replication_running",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- MySQL P1：连接 churn / 锁 / 临时表 / 长事务 ----
    // 全部来自 `SHOW GLOBAL STATUS` 与 `information_schema`，不依赖 performance_schema
    // 的采集开关（读不到时只丢对应指标）。
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.threads.created.total",
        name: "mysql_threads_created_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.tmp.disk_tables.total",
        name: "mysql_tmp_disk_tables_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.innodb.row_lock_waits.total",
        name: "mysql_innodb_row_lock_waits_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // `Innodb_row_lock_time` 是毫秒，采集侧换算成秒。
        fact_key: "mysql.innodb.row_lock_time_seconds.total",
        name: "mysql_innodb_row_lock_time_seconds_total",
        unit: "s",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.innodb.rows_read.total",
        name: "mysql_innodb_rows_read_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.open.files",
        name: "mysql_open_files",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        fact_key: "mysql.open.tables",
        name: "mysql_open_tables",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // `information_schema.innodb_trx`：最久事务已经跑了多少秒。
        fact_key: "mysql.xact.longest_seconds",
        name: "mysql_xact_longest_seconds",
        unit: "s",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "mysql_metrics",
        // `performance_schema.data_lock_waits`（8.0）/ `innodb_lock_waits`（5.7）的行数。
        fact_key: "mysql.locks.blocked_sessions",
        name: "mysql_locks_blocked_sessions",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- PostgreSQL（SQL 探针，不依赖 exporter）----
    // 目标身份走 `instance`（`postgres:<host>:<port>` 或容器名），不带动态 label。
    // 读数只来自 pg_stat_activity / pg_stat_database / pg_settings / 恢复状态函数。
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.up",
        name: "pg_up",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.uptime.seconds",
        name: "pg_uptime_seconds",
        unit: "s",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.connections.current",
        name: "pg_connections_current",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "db.client.connections.usage",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.connections.max",
        name: "pg_connections_max",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "db.client.connections.max",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 提交/回滚是一对：只有提交数看不出「业务在报错」。
        fact_key: "pg.xact.commit.total",
        name: "pg_xact_commit_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.xact.rollback.total",
        name: "pg_xact_rollback_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.deadlocks.total",
        name: "pg_deadlocks_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.temp.bytes.total",
        name: "pg_temp_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // `blks_read` / `blks_hit` 在采集侧按 8 KiB 块换算成字节。
        fact_key: "pg.disk.read_bytes.total",
        name: "pg_disk_read_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.cache.hit_bytes.total",
        name: "pg_cache_hit_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.database.size_bytes",
        name: "pg_database_size_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 只在备库上出；主库不出这两条（不补 0）。
        fact_key: "pg.replication.lag_seconds",
        name: "pg_replication_lag_seconds",
        unit: "s",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.replication.running",
        name: "pg_replication_running",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- PostgreSQL P1：连接 / 阻塞 / 检查点 / WAL / IO / 腐化 ----
    // 全部来自 `pg_stat_*`，不依赖任何扩展；读不到的组只丢对应指标并记 warning。
    MetricSpec {
        collection_kind: "pg_metrics",
        // 只数 client backend：`pg_stat_activity` 里还有 checkpointer / bgwriter 等
        // 后台进程，混进去会让「连接打满」的判断失真。
        fact_key: "pg.connections.client",
        name: "pg_connections_client",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["state"],
        semconv_ref: "db.client.connections.usage",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.locks.blocked_sessions",
        name: "pg_locks_blocked_sessions",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 从 `query_start` 起算：是「被阻塞查询的总时长」，不是纯锁等待时长
        // （PG 没有 wait 开始的直接时间戳，别把名字写成 max_wait 误导看板）。
        fact_key: "pg.locks.max_blocked_query_seconds",
        name: "pg_locks_max_blocked_query_seconds",
        unit: "s",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.xact.longest_seconds",
        name: "pg_xact_longest_seconds",
        unit: "s",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 处于 `idle in transaction` 的最久时长：拿着事务不提交，最容易堵住 vacuum。
        fact_key: "pg.xact.idle_in_transaction_seconds",
        name: "pg_xact_idle_in_transaction_seconds",
        unit: "s",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 只到 `wait_event_type`；`wait_event` 全量基数不可控。
        fact_key: "pg.wait.sessions",
        name: "pg_wait_sessions",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["wait_type"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.checkpoint.requested.total",
        name: "pg_checkpoint_requested_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 后端进程自己刷脏页的次数：涨得快说明共享缓冲不够、checkpoint 追不上。
        fact_key: "pg.checkpoint.buffers_backend.total",
        name: "pg_checkpoint_buffers_backend_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.wal.bytes.total",
        name: "pg_wal_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // WAL buffer 被写满的次数：非 0 且在涨，说明 `wal_buffers` 或提交批次有问题。
        fact_key: "pg.wal.buffers_full.total",
        name: "pg_wal_buffers_full_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // PG16 `pg_stat_io`：按进程类型拆读/写/extend/evict，定位是谁在打盘。
        fact_key: "pg.io.bytes.total",
        name: "pg_io_bytes_total",
        unit: "By",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["op", "backend"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 临时文件**个数**比总字节更敏感：大量小排序落盘会被字节总量稀释。
        fact_key: "pg.temp.files.total",
        name: "pg_temp_files_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 只对 TopN 表打 `table` label，避免高基数。
        fact_key: "pg.dead_tuples",
        name: "pg_dead_tuples",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["table"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // `age(datfrozenxid)`：事务 ID 回卷风险。
        fact_key: "pg.xid.age",
        name: "pg_xid_age",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        // 槽保留的 WAL 字节：inactive 槽长期不消费会把磁盘撑爆。
        fact_key: "pg.replication.slot_retained_bytes",
        name: "pg_replication_slot_retained_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["slot"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.replication.slots_inactive",
        name: "pg_replication_slots_inactive",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "pg_metrics",
        fact_key: "pg.archive.failed.total",
        name: "pg_archive_failed_total",
        unit: "1",
        value_type: "counter_i64",
        const_labels: NO_CONST,
        dynamic_labels: NO_LABELS,
        semconv_ref: "",
    },
    // ---- Doris（SQL 探针：连 FE 的 MySQL 协议口，读 BE 视图）----
    // P0 只做 BE 存活 / 容量 / tablet（§12.1-7），不依赖审计日志。
    // BE 用 `be` label 区分：一台 FE 管多个 BE，容量必须按机器拆开。
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.up",
        name: "doris_be_up",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.capacity_bytes",
        name: "doris_be_capacity_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.available_bytes",
        name: "doris_be_available_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.tablets",
        name: "doris_be_tablets",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    // ---- Doris P1：磁盘/内存/CPU/在跑查询（同一份 SHOW BACKENDS）----
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.data_used_bytes",
        name: "doris_be_data_used_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        // `UsedPct`（`23.4 %`）→ 0..1。
        fact_key: "doris.be.used_ratio",
        name: "doris_be_used_ratio",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.max_disk_used_ratio",
        name: "doris_be_max_disk_used_ratio",
        unit: "1",
        value_type: "gauge_f64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.mem_used_bytes",
        name: "doris_be_mem_used_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.mem_limit_bytes",
        name: "doris_be_mem_limit_bytes",
        unit: "By",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.cpu_cores",
        name: "doris_be_cpu_cores",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
    MetricSpec {
        collection_kind: "doris_metrics",
        fact_key: "doris.be.running_queries",
        name: "doris_be_running_queries",
        unit: "1",
        value_type: "gauge_i64",
        const_labels: NO_CONST,
        dynamic_labels: &["be"],
        semconv_ref: "",
    },
];

/// 按 `(collection_kind, fact_key)` 查找指标声明。
pub fn find_metric_spec(collection_kind: &str, fact_key: &str) -> Option<&'static MetricSpec> {
    METRIC_SPECS
        .iter()
        .find(|spec| spec.collection_kind == collection_kind && spec.fact_key == fact_key)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::collection_kind;
    use super::{METRIC_SPECS, find_metric_spec};
    const UNITS: &[&str] = &["By", "s", "1", "1/s"];
    const VALUE_TYPES: &[&str] = &["gauge_i64", "gauge_f64", "counter_i64", "counter_f64"];

    fn is_valid_name(name: &str) -> bool {
        if name.is_empty() || name.starts_with('_') || name.ends_with('_') || name.contains("__") {
            return false;
        }
        // 首段必须是字母开头；后续段允许窗口后缀（如 `_1m`）以数字开头。
        let mut segments = name.split('_');
        match segments.next() {
            Some(first) if first.starts_with(|c: char| c.is_ascii_lowercase()) => {}
            _ => return false,
        }
        segments.all(|segment| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
    }

    #[test]
    fn finds_spec_by_kind_and_fact_key() {
        let spec = find_metric_spec("host_metrics", "host.loadavg.1m").expect("spec");
        assert_eq!(spec.name, "system_load_average_1m");
        assert_eq!(spec.unit, "1");
        assert_eq!(spec.value_type, "gauge_f64");
    }

    #[test]
    fn unknown_key_is_none() {
        assert!(find_metric_spec("host_metrics", "no.such.fact").is_none());
        assert!(find_metric_spec("no_such_kind", "host.loadavg.1m").is_none());
        assert!(find_metric_spec("", "").is_none());
    }

    #[test]
    fn lookup_matches_every_table_entry() {
        for spec in METRIC_SPECS {
            let found = find_metric_spec(spec.collection_kind, spec.fact_key).expect("spec");
            assert_eq!(found, spec);
        }
    }

    #[test]
    fn table_is_not_empty_and_fields_are_present() {
        assert!(!METRIC_SPECS.is_empty());
        for spec in METRIC_SPECS {
            for field in [
                spec.collection_kind,
                spec.fact_key,
                spec.name,
                spec.unit,
                spec.value_type,
            ] {
                assert!(!field.trim().is_empty(), "empty field in {spec:?}");
            }
        }
    }

    #[test]
    fn names_follow_the_snake_case_grammar() {
        for spec in METRIC_SPECS {
            assert!(is_valid_name(spec.name), "bad metric name `{}`", spec.name);
        }
    }

    #[test]
    fn no_legacy_names_remain() {
        // 旧名（点分写法 + `legacy.` fact 前缀）已整体下线：注册表只允许规范名。
        for spec in METRIC_SPECS {
            assert!(!spec.name.contains('.'), "legacy name `{}`", spec.name);
            assert!(
                !spec.fact_key.starts_with("legacy."),
                "legacy fact key `{}`",
                spec.fact_key
            );
        }
    }

    #[test]
    fn collection_kind_matches_name_namespace() {
        let namespace = |kind: &str| match kind {
            "host_metrics" => "system",
            "process_metrics" => "process",
            "container_metrics" => "container",
            "kafka_broker_metrics" => "kafka",
            "mysql_metrics" => "mysql",
            "pg_metrics" => "pg",
            "doris_metrics" => "doris",
            other => panic!("unexpected collection kind {other}"),
        };
        for spec in METRIC_SPECS {
            let expected = namespace(spec.collection_kind);
            assert!(
                spec.name.starts_with(&format!("{expected}_")),
                "`{}` must start with `{expected}_`",
                spec.name
            );
        }
    }

    #[test]
    fn unit_and_name_suffix_agree() {
        for spec in METRIC_SPECS {
            let name = spec.name;
            match spec.unit {
                "By" => assert!(
                    name.ends_with("_bytes") || name.ends_with("_bytes_total"),
                    "unit By requires `_bytes` suffix: {name}"
                ),
                "s" => assert!(
                    name.ends_with("_seconds") || name.ends_with("_seconds_total"),
                    "unit s requires `_seconds` suffix: {name}"
                ),
                "1" => {}
                "1/s" => assert!(
                    name.ends_with("_iops"),
                    "unit 1/s requires `_iops` suffix: {name}"
                ),
                other => panic!("unknown unit `{other}` in {spec:?}"),
            }
        }
    }

    #[test]
    fn counters_end_with_total_and_gauges_do_not() {
        for spec in METRIC_SPECS {
            if spec.value_type.starts_with("counter") {
                assert!(
                    spec.name.ends_with("_total"),
                    "counter must end with `_total`: {}",
                    spec.name
                );
            } else {
                assert!(
                    !spec.name.ends_with("_total"),
                    "gauge must not end with `_total`: {}",
                    spec.name
                );
            }
        }
    }

    #[test]
    fn units_and_types_are_from_closed_sets() {
        for spec in METRIC_SPECS {
            assert!(UNITS.contains(&spec.unit), "bad unit `{}`", spec.unit);
            assert!(
                VALUE_TYPES.contains(&spec.value_type),
                "bad value type `{}`",
                spec.value_type
            );
        }
    }

    #[test]
    fn collection_kinds_are_from_closed_set() {
        for spec in METRIC_SPECS {
            assert!(
                collection_kind::is_valid(spec.collection_kind),
                "bad collection kind `{}`",
                spec.collection_kind
            );
        }
    }

    #[test]
    fn collection_kind_closed_set_is_unique_and_maps_every_domain_to_target_kind() {
        let mut seen = BTreeSet::new();
        for kind in collection_kind::ALL {
            assert!(seen.insert(*kind), "duplicate collection kind `{kind}`");
            assert!(collection_kind::is_valid(kind), "{kind}");
            assert!(
                collection_kind::target_kind(kind).is_some(),
                "{kind} 缺少 target_kind 映射"
            );
        }
        assert!(!collection_kind::is_valid("bogus"));
        assert!(collection_kind::target_kind("bogus").is_none());
    }

    #[test]
    fn fact_key_is_unit_neutral() {
        for spec in METRIC_SPECS {
            for banned in ["_kb", "_pages", "_percent"] {
                assert!(
                    !spec.fact_key.ends_with(banned),
                    "fact key must be unit neutral: {}",
                    spec.fact_key
                );
            }
        }
    }

    #[test]
    fn mysql_metrics_keep_the_documented_names() {
        // 同 Kafka：线名是查询与看板的契约，改一行就会让面板静默变空。
        for (fact_key, name, unit, value_type) in [
            ("mysql.up", "mysql_up", "1", "gauge_i64"),
            (
                "mysql.uptime.seconds",
                "mysql_uptime_seconds",
                "s",
                "gauge_i64",
            ),
            (
                "mysql.connections.current",
                "mysql_connections_current",
                "1",
                "gauge_i64",
            ),
            (
                "mysql.connections.max",
                "mysql_connections_max",
                "1",
                "gauge_i64",
            ),
            (
                "mysql.threads.running",
                "mysql_threads_running",
                "1",
                "gauge_i64",
            ),
            (
                "mysql.queries.total",
                "mysql_queries_total",
                "1",
                "counter_i64",
            ),
            (
                "mysql.slow_queries.total",
                "mysql_slow_queries_total",
                "1",
                "counter_i64",
            ),
            (
                "mysql.aborted_connects.total",
                "mysql_aborted_connects_total",
                "1",
                "counter_i64",
            ),
            (
                "mysql.bytes_received.total",
                "mysql_received_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "mysql.bytes_sent.total",
                "mysql_sent_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "mysql.innodb.buffer_pool.page_count",
                "mysql_innodb_buffer_pool_pages",
                "1",
                "gauge_i64",
            ),
            (
                "mysql.innodb.buffer_pool.page_free_count",
                "mysql_innodb_buffer_pool_pages_free",
                "1",
                "gauge_i64",
            ),
            (
                "mysql.innodb.buffer_pool.size_bytes",
                "mysql_innodb_buffer_pool_size_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "mysql.replication.lag_seconds",
                "mysql_replication_lag_seconds",
                "s",
                "gauge_f64",
            ),
            (
                "mysql.replication.running",
                "mysql_replication_running",
                "1",
                "gauge_i64",
            ),
        ] {
            let spec = find_metric_spec("mysql_metrics", fact_key).expect("spec");
            assert_eq!(spec.name, name, "`{fact_key}` 的线名被改动了");
            assert_eq!(spec.unit, unit, "`{name}` 的单位被改动了");
            assert_eq!(spec.value_type, value_type, "`{name}` 的值类型被改动了");
            assert!(
                spec.dynamic_labels.is_empty(),
                "`{name}` 的身份走 instance，不应带动态 label"
            );
        }
    }

    #[test]
    fn doris_metrics_keep_the_documented_names() {
        for (fact_key, name, unit) in [
            ("doris.be.up", "doris_be_up", "1"),
            ("doris.be.capacity_bytes", "doris_be_capacity_bytes", "By"),
            ("doris.be.available_bytes", "doris_be_available_bytes", "By"),
            ("doris.be.tablets", "doris_be_tablets", "1"),
        ] {
            let spec = find_metric_spec("doris_metrics", fact_key).expect("spec");
            assert_eq!(spec.name, name, "`{fact_key}` 的线名被改动了");
            assert_eq!(spec.unit, unit, "`{name}` 的单位被改动了");
            assert_eq!(
                spec.dynamic_labels,
                &["be"],
                "`{name}` 必须按 BE 拆开（一台 FE 管多台 BE）"
            );
        }
    }

    #[test]
    fn pg_metrics_keep_the_documented_names() {
        for (fact_key, name, unit, value_type) in [
            ("pg.up", "pg_up", "1", "gauge_i64"),
            ("pg.uptime.seconds", "pg_uptime_seconds", "s", "gauge_i64"),
            (
                "pg.connections.current",
                "pg_connections_current",
                "1",
                "gauge_i64",
            ),
            ("pg.connections.max", "pg_connections_max", "1", "gauge_i64"),
            (
                "pg.xact.commit.total",
                "pg_xact_commit_total",
                "1",
                "counter_i64",
            ),
            (
                "pg.xact.rollback.total",
                "pg_xact_rollback_total",
                "1",
                "counter_i64",
            ),
            (
                "pg.deadlocks.total",
                "pg_deadlocks_total",
                "1",
                "counter_i64",
            ),
            (
                "pg.temp.bytes.total",
                "pg_temp_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "pg.disk.read_bytes.total",
                "pg_disk_read_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "pg.cache.hit_bytes.total",
                "pg_cache_hit_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "pg.database.size_bytes",
                "pg_database_size_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "pg.replication.lag_seconds",
                "pg_replication_lag_seconds",
                "s",
                "gauge_f64",
            ),
            (
                "pg.replication.running",
                "pg_replication_running",
                "1",
                "gauge_i64",
            ),
        ] {
            let spec = find_metric_spec("pg_metrics", fact_key).expect("spec");
            assert_eq!(spec.name, name, "`{fact_key}` 的线名被改动了");
            assert_eq!(spec.unit, unit, "`{name}` 的单位被改动了");
            assert_eq!(spec.value_type, value_type, "`{name}` 的值类型被改动了");
            assert!(spec.dynamic_labels.is_empty(), "`{name}` 的身份走 instance");
        }
    }

    #[test]
    fn kafka_broker_metrics_keep_the_documented_names() {
        // 线名是查询与看板的契约：改名不会报错，只会让既有面板静默变空。
        for (fact_key, name) in [
            ("kafka.broker.up", "kafka_broker_up"),
            (
                "kafka.broker.is_controller",
                "kafka_broker_role_is_controller",
            ),
            ("kafka.partition.count", "kafka_partition_count"),
            (
                "kafka.partition.under_replicated",
                "kafka_partition_under_replicated",
            ),
            ("kafka.partition.offline", "kafka_partition_offline"),
            ("kafka.log_dir.size_bytes", "kafka_log_dir_size_bytes"),
            ("kafka.log_dir.usable_bytes", "kafka_log_dir_usable_bytes"),
            ("kafka.consumergroup.lag", "kafka_consumergroup_lag"),
            ("kafka.consumergroup.state", "kafka_consumergroup_state"),
        ] {
            let spec = find_metric_spec("kafka_broker_metrics", fact_key).expect("spec");
            assert_eq!(spec.name, name, "`{fact_key}` 的线名被改动了");
            if name.ends_with("_bytes") {
                assert_eq!(spec.unit, "By", "`{name}` 是字节量");
            } else {
                assert_eq!(spec.unit, "1", "`{name}` 是无量纲计数");
            }
            assert_eq!(spec.value_type, "gauge_i64", "`{name}` 是可上可下的读数");
        }
    }

    #[test]
    fn kafka_consumergroup_series_are_labeled_by_group_and_topic() {
        // lag 必须按 topic 拆开才能定位积压源；state 是枚举一热（group + state）。
        let lag = find_metric_spec("kafka_broker_metrics", "kafka.consumergroup.lag").expect("lag");
        assert_eq!(lag.dynamic_labels, &["group", "topic"]);
        let state =
            find_metric_spec("kafka_broker_metrics", "kafka.consumergroup.state").expect("state");
        assert_eq!(state.dynamic_labels, &["group", "state"]);
        // 身份仍走 instance：这两条都不参与 instance 的构成。
        assert!(lag.const_labels.is_empty());
        assert!(state.const_labels.is_empty());
    }

    #[test]
    fn registry_keys_and_names_are_unique() {
        // 同一个指标名可以因常量 label（如 `disk_role`）而有多行，
        // 因此唯一键是 `(name, const_labels)`，不是单独的名字。
        let mut keys = BTreeSet::new();
        let mut series = BTreeSet::new();
        for spec in METRIC_SPECS {
            assert!(
                keys.insert((spec.collection_kind, spec.fact_key)),
                "duplicate key {spec:?}"
            );
            assert!(
                series.insert((spec.name, spec.const_labels)),
                "duplicate series key {spec:?}"
            );
        }
    }

    #[test]
    fn one_name_has_one_unit_per_collection_kind() {
        let mut units: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
        for spec in METRIC_SPECS {
            units
                .entry((spec.collection_kind, spec.name))
                .or_default()
                .insert(spec.unit);
        }
        for ((kind, name), seen) in units {
            assert_eq!(seen.len(), 1, "{kind}/{name} has multiple units: {seen:?}");
        }
    }

    #[test]
    fn const_labels_are_closed_and_dynamic_labels_are_declared() {
        const ALLOWED_CONST: &[&str] = &["disk_role"];
        for spec in METRIC_SPECS {
            for (key, value) in spec.const_labels {
                assert!(ALLOWED_CONST.contains(key), "unknown const label `{key}`");
                assert!(!value.is_empty(), "empty const label value for `{key}`");
            }
            for key in spec.dynamic_labels {
                assert!(
                    matches!(
                        *key,
                        "cpu"
                            | "mode"
                            | "device"
                            | "mountpoint"
                            | "fstype"
                            | "disk_kind"
                            | "state"
                            | "group"
                            | "topic"
                            | "be"
                            | "wait_type"
                            | "op"
                            | "backend"
                            | "table"
                            | "slot"
                            | "host_name"
                            | "host_ip"
                            | "os"
                            | "arch"
                            | "kernel"
                    ),
                    "unknown dynamic label `{key}`"
                );
            }
        }
    }

    #[test]
    fn const_and_dynamic_labels_never_share_a_key() {
        // 同名 label 既被常量写入又来自事实，会得到两条身份相同的序列。
        for spec in METRIC_SPECS {
            for (key, _) in spec.const_labels {
                assert!(
                    !spec.dynamic_labels.contains(key),
                    "`{key}` is both const and dynamic in {}",
                    spec.name
                );
            }
        }
    }

    /// 线名与口径是查询侧契约：`system_cpu_usage_ratio` 是整机口径，核维度已在窗口内平均。
    #[test]
    fn cpu_usage_ratio_is_the_documented_gauge() {
        let spec = find_metric_spec("host_metrics", "host.cpu.usage_ratio").expect("spec");
        assert_eq!(spec.name, "system_cpu_usage_ratio");
        assert_eq!(spec.unit, "1");
        assert_eq!(spec.value_type, "gauge_f64");
        assert!(
            spec.dynamic_labels.is_empty(),
            "整机口径不得带 cpu / mode，否则一条主机裂成多条序列"
        );
    }

    /// IOPS 是**逐设备的速率 gauge**：必须有 `device` 维度（否则多盘叠成一条），
    /// 且不得带 `disk_role` 常量 label（同一个盘会同时属于角色汇总和逐盘视图，拆开会重复计数）。
    #[test]
    fn disk_iops_metrics_are_per_device_speed_gauges() {
        for (fact_key, name) in [
            ("host.disk.read_iops", "system_disk_read_iops"),
            ("host.disk.write_iops", "system_disk_write_iops"),
        ] {
            let spec = find_metric_spec("host_metrics", fact_key).expect("iops spec");
            assert_eq!(spec.name, name);
            assert_eq!(spec.unit, "1/s");
            assert_eq!(spec.value_type, "gauge_f64");
            assert_eq!(spec.dynamic_labels, &["device"]);
            assert!(
                spec.const_labels.is_empty(),
                "{name} 不得带常量 label（会与 per-device 序列重复）"
            );
            assert_eq!(spec.semconv_ref, "system.disk.operations");
        }
    }

    /// 互联网流量是**逐网卡的累计计数器**：`By` / `counter_i64` / `device`。
    /// 名字必须带 `internet` —— 口径是「一端公网」的流量，不是整机网卡总量，
    /// 用 `system_network_*` 裸名会让读者对不上流采集的范围。
    #[test]
    fn internet_traffic_is_counted_per_device() {
        for (fact_key, name) in [
            (
                "host.net.internet_receive_bytes",
                "system_network_internet_receive_bytes_total",
            ),
            (
                "host.net.internet_transmit_bytes",
                "system_network_internet_transmit_bytes_total",
            ),
        ] {
            let spec = find_metric_spec("host_metrics", fact_key).expect("internet traffic spec");
            assert_eq!(spec.name, name);
            assert_eq!(spec.unit, "By");
            assert_eq!(spec.value_type, "counter_i64");
            assert_eq!(spec.dynamic_labels, &["device"]);
            assert!(spec.const_labels.is_empty());
            assert_eq!(spec.semconv_ref, "system.network.io");
        }
    }

    /// 指定网卡的全流量与互联网流量**同一形状、不同口径**：`By` / `counter_i64` / `device`。
    ///
    /// 这一族必须存在：采集端（`wist-agentd`）两个面都产出 fact，注册表缺一条
    /// 就会被 `push_metric_sample` **静默丢弃**（`find_metric_spec` 返回 `None` 直接 return），
    /// 现场表现为「流记录有、指标一条没有」（2026-12-11 现场）。
    #[test]
    fn interface_traffic_is_counted_per_device() {
        for (fact_key, name) in [
            (
                "host.net.interface_receive_bytes",
                "system_network_interface_receive_bytes_total",
            ),
            (
                "host.net.interface_transmit_bytes",
                "system_network_interface_transmit_bytes_total",
            ),
        ] {
            let spec = find_metric_spec("host_metrics", fact_key).expect("interface traffic spec");
            assert_eq!(spec.name, name);
            assert_eq!(spec.unit, "By");
            assert_eq!(spec.value_type, "counter_i64");
            assert_eq!(spec.dynamic_labels, &["device"]);
            assert!(spec.const_labels.is_empty());
            assert_eq!(spec.semconv_ref, "system.network.io");
        }
    }

    #[test]
    fn nic_counters_are_cumulative_per_device_and_not_flow_bytes() {
        for (fact_key, name, unit, semconv_ref) in [
            (
                "host.net.nic.receive_bytes",
                "system_network_nic_receive_bytes_total",
                "By",
                "system.network.io",
            ),
            (
                "host.net.nic.transmit_bytes",
                "system_network_nic_transmit_bytes_total",
                "By",
                "system.network.io",
            ),
            (
                "host.net.nic.receive_packets",
                "system_network_nic_receive_packets_total",
                "1",
                "system.network.packets",
            ),
            (
                "host.net.nic.transmit_packets",
                "system_network_nic_transmit_packets_total",
                "1",
                "system.network.packets",
            ),
            (
                "host.net.nic.receive_errors",
                "system_network_nic_receive_errors_total",
                "1",
                "system.network.errors",
            ),
            (
                "host.net.nic.transmit_errors",
                "system_network_nic_transmit_errors_total",
                "1",
                "system.network.errors",
            ),
            (
                "host.net.nic.receive_discards",
                "system_network_nic_receive_discards_total",
                "1",
                "system.network.dropped",
            ),
            (
                "host.net.nic.transmit_discards",
                "system_network_nic_transmit_discards_total",
                "1",
                "system.network.dropped",
            ),
        ] {
            let spec = find_metric_spec("host_metrics", fact_key).expect("NIC counter spec");
            assert_eq!(spec.name, name);
            assert_eq!(spec.unit, unit);
            assert_eq!(spec.value_type, "counter_i64");
            assert_eq!(spec.dynamic_labels, &["device"]);
            assert!(spec.const_labels.is_empty());
            assert_eq!(spec.semconv_ref, semconv_ref);
        }
    }

    /// 文件系统身份是**一条 1 值 info 序列**：携带设备与介质类型，但**不得**混进
    /// 容量 / inode 测量序列（否则给它们加 label 会断历史，还会与 I/O 的 `device` 维度重复）。
    #[test]
    fn filesystem_info_carries_device_and_media_type() {
        let spec = find_metric_spec("host_metrics", "host.filesystem.info").expect("spec");
        assert_eq!(spec.name, "system_filesystem_info");
        assert_eq!(spec.unit, "1");
        assert_eq!(spec.value_type, "gauge_i64");
        assert!(spec.const_labels.is_empty());
        assert_eq!(
            spec.dynamic_labels,
            &["mountpoint", "fstype", "device", "disk_kind"]
        );
    }

    #[test]
    fn ratio_metrics_are_dimensionless_ratio_suffix() {
        for spec in METRIC_SPECS {
            if !spec.name.ends_with("_ratio") {
                continue;
            }
            assert_eq!(spec.unit, "1", "ratio must be dimensionless: {}", spec.name);
        }
    }

    /// 系统面（host / process / container）的规范名**逐个钉住**。
    ///
    /// mysql / pg / kafka / doris 四个非系统面已经有同样的用例；这三个面是最早被页面读的，
    /// 之前只有形状断言（snake_case、后缀与单位一致）—— 把 `system_cpu_seconds_total`
    /// 改成 `system_cpu_time_total` 那种 “名字仍然合规” 的改动完全不会被发现。
    #[test]
    fn system_metrics_keep_the_documented_names() {
        for (kind, fact_key, name, unit, value_type) in [
            (
                "host_metrics",
                "host.info",
                "system_host_info",
                "1",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.loadavg.1m",
                "system_load_average_1m",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.loadavg.5m",
                "system_load_average_5m",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.loadavg.15m",
                "system_load_average_15m",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.cpu.seconds",
                "system_cpu_seconds_total",
                "s",
                "counter_f64",
            ),
            (
                "host_metrics",
                "host.cpu.usage_ratio",
                "system_cpu_usage_ratio",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.uptime.seconds",
                "system_uptime_seconds",
                "s",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.memory.total_bytes",
                "system_memory_total_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.memory.available_bytes",
                "system_memory_available_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.memory.usage_ratio",
                "system_memory_usage_ratio",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.memory.swap_total_bytes",
                "system_memory_swap_total_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.memory.swap_free_bytes",
                "system_memory_swap_free_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.disk.system.usage_ratio",
                "system_disk_usage_ratio",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.disk.system.total_bytes",
                "system_disk_total_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.disk.system.available_bytes",
                "system_disk_available_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.disk.data.usage_ratio",
                "system_disk_usage_ratio",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.disk.data.total_bytes",
                "system_disk_total_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.disk.data.available_bytes",
                "system_disk_available_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.disk.data.mounts",
                "system_disk_mounts",
                "1",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.disk.read_bytes",
                "system_disk_read_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.disk.written_bytes",
                "system_disk_written_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.disk.reads",
                "system_disk_reads_total",
                "1",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.disk.writes",
                "system_disk_writes_total",
                "1",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.disk.io_time_seconds",
                "system_disk_io_time_seconds_total",
                "s",
                "counter_f64",
            ),
            (
                "host_metrics",
                "host.disk.read_iops",
                "system_disk_read_iops",
                "1/s",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.disk.write_iops",
                "system_disk_write_iops",
                "1/s",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.filesystem.usage_ratio",
                "system_filesystem_usage_ratio",
                "1",
                "gauge_f64",
            ),
            (
                "host_metrics",
                "host.filesystem.total_bytes",
                "system_filesystem_total_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.filesystem.available_bytes",
                "system_filesystem_available_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.filesystem.inodes",
                "system_filesystem_inodes",
                "1",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.filesystem.inodes_free",
                "system_filesystem_inodes_free",
                "1",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.filesystem.info",
                "system_filesystem_info",
                "1",
                "gauge_i64",
            ),
            (
                "host_metrics",
                "host.net.internet_receive_bytes",
                "system_network_internet_receive_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.internet_transmit_bytes",
                "system_network_internet_transmit_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.interface_receive_bytes",
                "system_network_interface_receive_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.interface_transmit_bytes",
                "system_network_interface_transmit_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.receive_bytes",
                "system_network_nic_receive_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.transmit_bytes",
                "system_network_nic_transmit_bytes_total",
                "By",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.receive_packets",
                "system_network_nic_receive_packets_total",
                "1",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.transmit_packets",
                "system_network_nic_transmit_packets_total",
                "1",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.receive_errors",
                "system_network_nic_receive_errors_total",
                "1",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.transmit_errors",
                "system_network_nic_transmit_errors_total",
                "1",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.receive_discards",
                "system_network_nic_receive_discards_total",
                "1",
                "counter_i64",
            ),
            (
                "host_metrics",
                "host.net.nic.transmit_discards",
                "system_network_nic_transmit_discards_total",
                "1",
                "counter_i64",
            ),
            (
                "process_metrics",
                "process.memory.rss_bytes",
                "process_memory_rss_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "process_metrics",
                "process.cpu.seconds",
                "process_cpu_seconds_total",
                "s",
                "counter_f64",
            ),
            (
                "process_metrics",
                "process.state",
                "process_state",
                "1",
                "gauge_i64",
            ),
            (
                "process_metrics",
                "process.pid",
                "process_pid",
                "1",
                "gauge_i64",
            ),
            (
                "container_metrics",
                "process.memory.rss_bytes",
                "container_memory_rss_bytes",
                "By",
                "gauge_i64",
            ),
            (
                "container_metrics",
                "process.cpu.seconds",
                "container_cpu_seconds_total",
                "s",
                "counter_f64",
            ),
            (
                "container_metrics",
                "process.state",
                "container_state",
                "1",
                "gauge_i64",
            ),
            (
                "container_metrics",
                "container.pid",
                "container_pid",
                "1",
                "gauge_i64",
            ),
        ] {
            let spec = find_metric_spec(kind, fact_key).expect("spec");
            assert_eq!(spec.name, name, "`{kind}` / `{fact_key}` 的线名被改动了");
            assert_eq!(spec.unit, unit, "`{name}` 的单位被改动了");
            assert_eq!(spec.value_type, value_type, "`{name}` 的值类型被改动了");
        }
    }

    /// 系统盘 / 数据盘是**同一个线名 + `disk_role` label**，不是两个名字。
    ///
    /// 拆成两个名字会让“按角色看容量”与“按机器看总量”变成两套口径，也容易在规范化层
    /// 一条覆盖掉另一条。这条把「靠 label 区分」这个设计钉住。
    #[test]
    fn disk_role_splits_the_series_without_renaming_them() {
        let system =
            find_metric_spec("host_metrics", "host.disk.system.usage_ratio").expect("system");
        let data = find_metric_spec("host_metrics", "host.disk.data.usage_ratio").expect("data");
        assert_eq!(system.name, data.name, "两个角色必须共用同一个线名");
        assert_eq!(system.const_labels, &[("disk_role", "system")]);
        assert_eq!(data.const_labels, &[("disk_role", "data")]);
    }
}
