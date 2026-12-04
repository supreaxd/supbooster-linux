//! System monitor: CPU and RAM usage on Linux.

use std::sync::Mutex;

static LAST_CPU_SAMPLE: Mutex<Option<(u64, u64)>> = Mutex::new(None);

/// Process resident-set RAM usage in MB.
pub fn get_process_memory_mb() -> f64 {
    crate::memory::get_process_memory_mb()
}

/// System-wide CPU usage percentage, sampled from `/proc/stat`.
///
/// The first call after startup has no previous sample and returns 0.0; later
/// calls report usage over the interval since the previous call.
pub fn get_cpu_usage_percent() -> f32 {
    let Ok(stat) = std::fs::read_to_string("/proc/stat") else {
        return 0.0;
    };
    let Some(cpu_line) = stat.lines().next() else {
        return 0.0;
    };
    let values: Vec<u64> = cpu_line
        .split_whitespace()
        .skip(1)
        .filter_map(|value| value.parse::<u64>().ok())
        .collect();
    if values.len() < 4 {
        return 0.0;
    }

    let total: u64 = values.iter().sum();
    // idle + iowait
    let idle = values[3].saturating_add(*values.get(4).unwrap_or(&0));

    let mut guard = match LAST_CPU_SAMPLE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let percent = match *guard {
        Some((last_total, last_idle)) if total > last_total => {
            let delta_total = total - last_total;
            let delta_idle = idle.saturating_sub(last_idle);
            let busy = delta_total.saturating_sub(delta_idle);
            (busy as f64 / delta_total as f64 * 100.0) as f32
        }
        _ => 0.0,
    };
    *guard = Some((total, idle));
    percent.clamp(0.0, 100.0)
}

/// Summary: (CPU %, process RAM MB)
pub fn get_system_summary() -> (f32, f64) {
    (get_cpu_usage_percent(), get_process_memory_mb())
}
