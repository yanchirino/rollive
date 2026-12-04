use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use super::system_stats::SystemStats;

const BYTES_PER_MB: u64 = 1024 * 1024;

/// Samples CPU and memory of the Rollive process and of the whole machine.
#[derive(Debug)]
pub struct StatsProbe {
    system: System,
    pid: Pid,
}

impl StatsProbe {
    pub fn new() -> Result<Self, sysinfo::Error> {
        Ok(Self {
            system: System::new()?,
            pid: Pid::from_u32(std::process::id()),
        })
    }

    /// CPU is a share of the whole machine (0–100) for both the process and the system; render
    /// numbers are filled by the caller.
    pub fn sample(&mut self) -> SystemStats {
        let refresh = ProcessRefreshKind::nothing().with_cpu().with_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[self.pid]),
            true,
            refresh,
        );
        self.system.refresh_memory();
        self.system.refresh_cpu_usage();
        // sysinfo reports process CPU per core (up to 100 × cores).
        #[allow(clippy::cast_precision_loss, reason = "core counts are tiny")]
        let cores = self.system.cpus().len().max(1) as f32;
        let (cpu_percent, ram_mb) = self.system.process(self.pid).map_or((0.0, 0), |p| {
            (p.cpu_usage() / cores, p.memory() / BYTES_PER_MB)
        });
        SystemStats {
            cpu_percent,
            system_cpu_percent: self.system.global_cpu_usage(),
            ram_mb,
            ram_used_mb: self.system.used_memory() / BYTES_PER_MB,
            ram_total_mb: self.system.total_memory() / BYTES_PER_MB,
            ..SystemStats::default()
        }
    }
}
