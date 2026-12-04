/// Returns current process resident-set RAM usage in megabytes (Linux `/proc`).
pub fn get_process_memory_mb() -> f64 {
    let Ok(statm) = std::fs::read_to_string("/proc/self/statm") else {
        return 0.0;
    };
    let Some(resident_pages) = statm.split_whitespace().nth(1) else {
        return 0.0;
    };
    let Ok(pages) = resident_pages.parse::<u64>() else {
        return 0.0;
    };
    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if page_size <= 0 {
        return 0.0;
    }
    pages as f64 * page_size as f64 / (1024.0 * 1024.0)
}

/// Returns unused heap pages to the OS without affecting app state.
pub fn trim_working_set() -> bool {
    unsafe { libc::malloc_trim(0) != 0 }
}

/// Runs cache pruning + OS heap trim and returns (before_mb, after_mb).
pub fn optimize_memory_now() -> (f64, f64) {
    let before = get_process_memory_mb();
    crate::inventory::prune_caches();
    let _ = trim_working_set();
    let after = get_process_memory_mb();
    (before, after)
}
