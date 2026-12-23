use sysinfo::{
    CpuRefreshKind, DiskRefreshKind, Disks, MemoryRefreshKind, Networks, Process,
    ProcessRefreshKind, ProcessesToUpdate, System,
};

/// Point-in-time snapshot of system resources.
#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub cpu_usage_percent: f32,
    pub total_memory_bytes: u64,
    pub used_memory_bytes: u64,
    pub available_memory_bytes: u64,
    pub disks: Vec<DiskSnapshot>,
    pub net_rx_bytes: u64,
    pub net_tx_bytes: u64,
    pub top_processes: Vec<ProcessSnapshot>,
}

impl SystemSnapshot {
    pub fn memory_usage_percent(&self) -> f32 {
        if self.total_memory_bytes == 0 {
            return 0.0;
        }
        (self.used_memory_bytes as f64 / self.total_memory_bytes as f64 * 100.0) as f32
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskSnapshot {
    pub name: String,
    pub mount_point: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
}

impl DiskSnapshot {
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.available_bytes)
    }

    pub fn usage_percent(&self) -> f32 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        (self.used_bytes() as f64 / self.total_bytes as f64 * 100.0) as f32
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessSnapshot {
    pub pid: u32,
    pub name: String,
    pub memory_bytes: u64,
    pub cpu_usage: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressure {
    Normal,
    Elevated,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryDiagnosis {
    pub pressure: MemoryPressure,
    pub top_consumer_name: Option<String>,
    pub top_consumer_bytes: u64,
    pub note: String,
}

/// Diagnoses RAM usage pressure and identifies the largest consuming process.
pub fn diagnose_memory(snapshot: &SystemSnapshot) -> MemoryDiagnosis {
    let pct = snapshot.memory_usage_percent();
    let pressure = if pct >= 90.0 {
        MemoryPressure::Critical
    } else if pct >= 75.0 {
        MemoryPressure::Elevated
    } else {
        MemoryPressure::Normal
    };

    let top = snapshot.top_processes.first();
    let top_consumer_name = top.map(|p| p.name.clone());
    let top_consumer_bytes = top.map(|p| p.memory_bytes).unwrap_or(0);

    let note = match pressure {
        MemoryPressure::Normal => "Memory usage is healthy. Avoid forcing OS cache drops.".to_string(),
        MemoryPressure::Elevated => "Memory pressure is elevated. Review top consuming processes.".to_string(),
        MemoryPressure::Critical => {
            "Memory pressure is critical. Consider closing heavy unused apps.".to_string()
        }
    };

    MemoryDiagnosis {
        pressure,
        top_consumer_name,
        top_consumer_bytes,
        note,
    }
}

/// Stateful cross-platform resource monitor backed by `sysinfo`.
pub struct SystemMonitor {
    system: System,
    disks: Disks,
    networks: Networks,
}

impl SystemMonitor {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage());
        system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        let disks = Disks::new_with_refreshed_list_specifics(
            DiskRefreshKind::nothing().with_storage(),
        )?;
        let networks = Networks::new_with_refreshed_list()?;
        Ok(Self {
            system,
            disks,
            networks,
        })
    }

    /// Refreshes CPU, memory, disks, networks, and top `top_n` memory-consuming processes.
    pub fn refresh(&mut self, top_n: usize) -> SystemSnapshot {
        self.system
            .refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage());
        self.system
            .refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_memory().with_cpu(),
        );
        self.disks
            .refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
        self.networks.refresh(true);

        let disks = self
            .disks
            .iter()
            .map(|d| DiskSnapshot {
                name: d.name().to_string_lossy().into_owned(),
                mount_point: d.mount_point().to_string_lossy().into_owned(),
                total_bytes: d.total_space(),
                available_bytes: d.available_space(),
            })
            .collect();

        let (net_rx_bytes, net_tx_bytes) = self.networks.iter().fold((0u64, 0u64), |acc, (_, data)| {
            (
                acc.0.saturating_add(data.received()),
                acc.1.saturating_add(data.transmitted()),
            )
        });

        let top_processes = if top_n == 0 {
            Vec::new()
        } else {
            let mut proc_refs: Vec<&Process> = self.system.processes().values().collect();
            let cmp = |a: &&Process, b: &&Process| {
                b.memory()
                    .cmp(&a.memory())
                    .then_with(|| a.pid().as_u32().cmp(&b.pid().as_u32()))
            };
            if top_n < proc_refs.len() {
                proc_refs.select_nth_unstable_by(top_n, cmp);
                proc_refs.truncate(top_n);
            }
            proc_refs.sort_unstable_by(cmp);
            proc_refs
                .into_iter()
                .map(|p| ProcessSnapshot {
                    pid: p.pid().as_u32(),
                    name: p.name().to_string_lossy().into_owned(),
                    memory_bytes: p.memory(),
                    cpu_usage: p.cpu_usage(),
                })
                .collect()
        };

        SystemSnapshot {
            cpu_usage_percent: self.system.global_cpu_usage(),
            total_memory_bytes: self.system.total_memory(),
            used_memory_bytes: self.system.used_memory(),
            available_memory_bytes: self.system.available_memory(),
            disks,
            net_rx_bytes,
            net_tx_bytes,
            top_processes,
        }
    }
}
