use std::time::Instant;

use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

use crate::app::{msg::Msg, state::MetricsSnapshot};

pub async fn run_sys_collector(mut tx: tokio::sync::mpsc::Sender<Msg>) {
    // sysinfo works best when you refresh on an interval.
    let refresh = RefreshKind::nothing()
        .with_cpu(CpuRefreshKind::everything())
        .with_memory(MemoryRefreshKind::everything());

    let mut sys = System::new_with_specifics(refresh);

    // Prime CPU measurement
    sys.refresh_cpu_all();
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    let mut ticker = tokio::time::interval(std::time::Duration::from_millis(500));
    loop {
        ticker.tick().await;

        sys.refresh_cpu_all();
        sys.refresh_memory();

        let cpu = sys.global_cpu_usage();

        // sysinfo memory is in KiB on most platforms; treat as KiB and convert.
        let total_kib = sys.total_memory();
        let used_kib = sys.used_memory();

        let load = System::load_average();

        let m = MetricsSnapshot {
            cpu_usage: cpu,
            mem_used_mb: (used_kib / 1024) as u64,
            mem_total_mb: (total_kib / 1024) as u64,
            load_1: load.one,
            updated_at: Instant::now(),
        };

        if tx.send(Msg::Metrics(m)).await.is_err() {
            // UI loop dropped receiver => exit
            break;
        }
    }
}
