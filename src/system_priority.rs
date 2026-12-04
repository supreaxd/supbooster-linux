//! System-wide priority, night low-performance mode and sleep inhibition.
//!
//! The Windows build created a custom power plan with a 30% CPU cap. Linux
//! exposes the equivalent through `powerprofilesctl` (Power Profiles Daemon,
//! used by GNOME and KDE). When that daemon is unavailable only the per-thread
//! nice level is applied, which needs no privileges.

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Night low-performance mode is active.
static LOW_PERF_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Keeps `systemd-inhibit` alive while boosting is active.
static SLEEP_INHIBITOR: Mutex<Option<Child>> = Mutex::new(None);
static SLEEP_INHIBIT_WARNED: AtomicBool = AtomicBool::new(false);

fn set_nice(nice: i32) -> bool {
    let mut all_ok = unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, nice) == 0 };

    // Linux nice values are per-thread, not per-process. Apply the change to
    // every thread that already exists so the worker pool is throttled too.
    // Threads spawned later inherit the nice value from their creator.
    if let Ok(tasks) = std::fs::read_dir("/proc/self/task") {
        for task in tasks.flatten() {
            let Some(tid) = task
                .file_name()
                .to_str()
                .and_then(|tid| tid.parse::<libc::id_t>().ok())
            else {
                continue;
            };
            if unsafe { libc::setpriority(libc::PRIO_PROCESS, tid, nice) } != 0
                && std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
            {
                all_ok = false;
            }
        }
    }

    all_ok
}

/// Sets the process nice level: "Normal" = 0, "BelowNormal" = 10, "Idle" = 19.
///
/// Linux only lets an unprivileged process raise its nice value, not lower it
/// again. A failed change is logged and takes effect after the next restart.
pub fn set_process_priority(priority: &str) {
    let nice = match priority {
        "BelowNormal" => 10,
        "Idle" => 19,
        _ => 0,
    };
    if !set_nice(nice) {
        crate::logger::log_warn(&format!(
            "Could not set process priority to nice {nice}; an unprivileged process can only \
             raise its nice value. Restart SupBoost to apply the configured priority."
        ));
    }
}

/// Night low-performance mode is active.
pub fn is_low_performance_active() -> bool {
    LOW_PERF_ACTIVE.load(Ordering::SeqCst)
}

mod power_profiles {
    use super::*;

    const TARGET: &str = "power-saver";
    const FALLBACK: &str = "balanced";

    fn run(args: &[&str]) -> Option<String> {
        let output = Command::new("powerprofilesctl").args(args).output().ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    fn current() -> Option<String> {
        run(&["get"]).filter(|profile| !profile.is_empty())
    }

    fn set(profile: &str) -> bool {
        run(&["set", profile]).is_some()
    }

    fn restore_path() -> PathBuf {
        crate::paths::ensure_config_dir().join("low_perf_power_restore.txt")
    }

    fn write_restore(previous: &str, target: &str) -> bool {
        std::fs::write(restore_path(), format!("{previous}\n{target}\n")).is_ok()
    }

    fn read_restore() -> Option<(String, String)> {
        let content = std::fs::read_to_string(restore_path()).ok()?;
        let mut lines = content.lines();
        let previous = lines.next()?.trim().to_string();
        let target = lines.next()?.trim().to_string();
        if previous.is_empty() || target.is_empty() {
            None
        } else {
            Some((previous, target))
        }
    }

    fn clear_restore() {
        let _ = std::fs::remove_file(restore_path());
    }

    /// Saves the current profile and switches to power-saver.
    pub fn activate() {
        let current = current();
        if current.as_deref() == Some(TARGET) {
            return;
        }

        if let Some(ref previous) = current {
            if !write_restore(previous, TARGET) {
                crate::logger::log_warn(
                    "⚠ Night mode: could not write the power-profile restore file.",
                );
            }
        }

        if set(TARGET) {
            crate::logger::log_info(
                "🌙 System power profile set to `power-saver` (night low-performance mode).",
            );
        } else {
            clear_restore();
            crate::logger::log_warn(
                "⚠ Night mode: powerprofilesctl is unavailable or rejected `power-saver`; \
                 reduced UI refresh is still active.",
            );
        }
    }

    /// Restores the profile from the restore file, or balanced when we are
    /// still on power-saver without a record.
    pub fn restore() {
        let Some((previous, target)) = read_restore() else {
            if current().as_deref() == Some(TARGET) {
                if set(FALLBACK) {
                    crate::logger::log_info(
                        "☀ Night mode ended without a restore record; switched back to `balanced`.",
                    );
                }
            }
            return;
        };

        let Some(current) = current() else {
            if set(&previous) {
                clear_restore();
                crate::logger::log_info("☀ Previous power profile restored.");
            }
            return;
        };

        if current == previous {
            clear_restore();
            return;
        }
        if current != target {
            // The user selected a profile manually in the meantime; leave it.
            clear_restore();
            return;
        }

        if set(&previous) {
            clear_restore();
            crate::logger::log_info("☀ Previous power profile restored.");
        } else {
            crate::logger::log_warn(
                "⚠ Night mode: could not restore the previous power profile; will retry on next launch.",
            );
        }
    }

    /// Restores a profile left behind by an unclean shutdown.
    pub fn recover_on_startup() {
        let Some((previous, target)) = read_restore() else {
            return;
        };
        match current() {
            Some(current) if current == target => {
                if !set(&previous) {
                    return;
                }
                crate::logger::log_info(
                    "☀ Night mode: previous power profile restored after an unclean shutdown.",
                );
            }
            Some(_) => {
                // The user changed the profile after the crash; the record is stale.
            }
            None => {
                if !set(&previous) {
                    return;
                }
                crate::logger::log_info(
                    "☀ Night mode: previous power profile restored after an unclean shutdown.",
                );
            }
        }
        clear_restore();
    }
}

pub fn recover_power_scheme_on_startup() {
    power_profiles::recover_on_startup();
}

/// Enables or disables night low-performance mode.
///
/// Enabling switches the system power profile to `power-saver` and reduces the
/// UI refresh rate. Process priority is intentionally not changed here:
/// unprivileged Linux processes cannot lower their nice value again, so doing
/// that on a schedule would leave the app throttled for the rest of the day.
pub fn set_low_performance_mode(enable: bool) {
    if enable == is_low_performance_active() {
        if !enable {
            // Complete a restore that was interrupted earlier.
            power_profiles::restore();
        }
        return;
    }

    LOW_PERF_ACTIVE.store(enable, Ordering::SeqCst);

    if enable {
        power_profiles::activate();
        crate::logger::log_info(
            "?? Night low-performance mode ON - power saving profile and reduced UI refresh enabled.",
        );
    } else {
        power_profiles::restore();
        crate::logger::log_info(
            "?? Night low-performance mode OFF - previous power profile restored.",
        );
    }
}

/// [start_min, end_min) aralığında mı? Gece yarısını aşan aralıkları destekler.
/// `start_min == end_min` ise tüm gün aktif sayılır.
pub fn is_within_time_window(start_min: u32, end_min: u32, now_min: u32) -> bool {
    let s = start_min % 1440;
    let e = end_min % 1440;
    let n = now_min % 1440;
    if s == e {
        true
    } else if s < e {
        n >= s && n < e
    } else {
        n >= s || n < e
    }
}

/// Blocks automatic suspend while Steam boosting is active.
///
/// `systemd-inhibit` holds the inhibitor for as long as the child process
/// lives; the child is killed when prevention is disabled or the app exits.
pub fn set_sleep_prevention(enable: bool) {
    let mut guard = match SLEEP_INHIBITOR.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    if enable {
        if guard.is_some() {
            return;
        }
        let mut command = Command::new("systemd-inhibit");
        command
            .args([
                "--what=sleep:idle",
                "--who=SupBoost",
                "--why=Active Steam boosting",
                "--mode=block",
                "sleep",
                "infinity",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        // If SupBoost crashes, the inhibitor process must not keep the system
        // awake forever. PDEATHSIG reaps it when the parent disappears.
        unsafe {
            use std::os::unix::process::CommandExt;
            command.pre_exec(|| {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }

        let child = command.spawn();

        match child {
            Ok(child) => {
                *guard = Some(child);
                crate::logger::log_info("Sleep prevention enabled (systemd-inhibit).");
            }
            Err(e) => {
                if !SLEEP_INHIBIT_WARNED.swap(true, Ordering::SeqCst) {
                    crate::logger::log_warn(&format!(
                        "⚠ Sleep prevention unavailable (systemd-inhibit: {e}); \
                         the system may suspend during boosting."
                    ));
                }
            }
        }
    } else if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
        crate::logger::log_info("Sleep prevention disabled.");
    }
}

/// Tracks how many boosting tasks are running and toggles sleep inhibition.
static ACTIVE_BOOST_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn boost_started() {
    let prev = ACTIVE_BOOST_COUNT.fetch_add(1, Ordering::Relaxed);
    if prev == 0 {
        let settings = crate::data::get_global_settings();
        if settings.prevent_sleep {
            set_sleep_prevention(true);
        }
    }
}

pub fn boost_stopped() {
    let prev = ACTIVE_BOOST_COUNT.fetch_sub(1, Ordering::Relaxed);
    if prev == 1 {
        set_sleep_prevention(false);
    }
}

pub fn active_boost_count() -> u32 {
    ACTIVE_BOOST_COUNT.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::is_within_time_window;

    #[test]
    fn night_window_wraps_midnight() {
        assert!(is_within_time_window(23 * 60, 8 * 60, 23 * 60));
        assert!(is_within_time_window(23 * 60, 8 * 60, 3 * 60));
        assert!(!is_within_time_window(23 * 60, 8 * 60, 12 * 60));
        assert!(!is_within_time_window(23 * 60, 8 * 60, 8 * 60));
    }

    #[test]
    fn same_start_and_end_means_all_day() {
        assert!(is_within_time_window(10 * 60, 10 * 60, 0));
        assert!(is_within_time_window(10 * 60, 10 * 60, 1439));
    }
}
