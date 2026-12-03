//! Start-up measurement for `--bench-startup` (docs/spike/GOAL-SPIKE.md, Z5; method in
//! docs/spike/MESSMETHODE.md).
//!
//! All times are milliseconds since t0, the start of the process. t0 comes
//! from the operating system (Windows `GetProcessTimes`, macOS `proc_pidinfo`,
//! Linux `/proc/self/stat`). Linux only counts in clock ticks (10 ms), so there
//! a timestamp the benchmark harness takes right before starting the process
//! is preferred when it is given (`STRAX_BENCH_T0_NS`, nanoseconds since the
//! Unix epoch); it is a little earlier than the real start, so the results err
//! on the slow side.

use std::cell::Cell;
use std::fmt::Write as _;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Environment variable with the harness timestamp.
pub const T0_VARIABLE: &str = "STRAX_BENCH_T0_NS";

/// The moment the process started, as an `Instant`.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    t0: Instant,
    /// Where t0 comes from: "os", "harness" or "main" (nothing better known).
    pub source: &'static str,
}

impl Clock {
    /// Call first thing in `main`.
    pub fn start() -> Self {
        let now = Instant::now();
        let harness = cfg!(target_os = "linux")
            .then(harness_age)
            .flatten()
            .map(|age| (age, "harness"));
        let (age, source) = harness
            .or_else(|| process_age().map(|age| (age, "os")))
            .unwrap_or((Duration::ZERO, "main"));
        Self {
            t0: now.checked_sub(age).unwrap_or(now),
            source,
        }
    }

    /// Milliseconds from t0 to `at`.
    pub fn ms(&self, at: Instant) -> f64 {
        at.saturating_duration_since(self.t0).as_secs_f64() * 1000.0
    }
}

/// Time since the harness timestamp.
fn harness_age() -> Option<Duration> {
    let nanos: u64 = std::env::var(T0_VARIABLE).ok()?.parse().ok()?;
    SystemTime::now()
        .duration_since(UNIX_EPOCH + Duration::from_nanos(nanos))
        .ok()
}

/// Time since the operating system started this process.
#[cfg(target_os = "linux")]
fn process_age() -> Option<Duration> {
    // Field 22 of /proc/self/stat is the start time in clock ticks after
    // boot (CLOCK_BOOTTIME). The command name in field 2 may contain spaces,
    // so fields are counted after its closing parenthesis.
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let after_name = &stat[stat.rfind(')')? + 2..];
    let start_ticks: u64 = after_name.split(' ').nth(19)?.parse().ok()?;
    // SAFETY: sysconf only reads a system constant.
    let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if ticks_per_second <= 0 {
        return None;
    }
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `now` is a valid, writable timespec for the duration of the call.
    if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut now) } != 0 {
        return None;
    }
    let now = Duration::new(now.tv_sec as u64, now.tv_nsec as u32);
    let start = Duration::from_secs_f64(start_ticks as f64 / ticks_per_second as f64);
    now.checked_sub(start)
}

#[cfg(target_os = "macos")]
fn process_age() -> Option<Duration> {
    let mut info: libc::proc_bsdinfo = unsafe_zeroed_bsdinfo();
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: the buffer is a proc_bsdinfo of exactly `size` bytes, as the
    // PROC_PIDTBSDINFO flavour requires.
    let written = unsafe {
        libc::proc_pidinfo(
            std::process::id() as libc::c_int,
            libc::PROC_PIDTBSDINFO,
            0,
            (&mut info as *mut libc::proc_bsdinfo).cast(),
            size,
        )
    };
    if written != size {
        return None;
    }
    let start = UNIX_EPOCH
        + Duration::from_secs(info.pbi_start_tvsec)
        + Duration::from_micros(info.pbi_start_tvusec);
    SystemTime::now().duration_since(start).ok()
}

#[cfg(target_os = "macos")]
fn unsafe_zeroed_bsdinfo() -> libc::proc_bsdinfo {
    // SAFETY: proc_bsdinfo is a plain C struct of integers and byte arrays,
    // for which all-zero bytes are a valid value.
    unsafe { std::mem::zeroed() }
}

#[cfg(windows)]
fn process_age() -> Option<Duration> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    let zero = || FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut exited, mut kernel, mut user, mut now) =
        (zero(), zero(), zero(), zero(), zero());
    // SAFETY: GetCurrentProcess returns a pseudo handle that needs no closing;
    // all out-pointers are valid FILETIME values on the stack.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    };
    if ok == 0 {
        return None;
    }
    // SAFETY: `now` is a valid, writable FILETIME.
    unsafe { GetSystemTimePreciseAsFileTime(&mut now) };
    let ticks =
        |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    // FILETIME counts 100-nanosecond intervals.
    let age = ticks(now).checked_sub(ticks(created))?;
    Some(Duration::from_nanos(age * 100))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn process_age() -> Option<Duration> {
    None
}

/// Resident memory of this process in MiB.
#[cfg(target_os = "linux")]
pub fn rss_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    let kib: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024.0)
}

#[cfg(target_os = "macos")]
pub fn rss_mb() -> Option<f64> {
    // SAFETY: proc_taskinfo is a plain C struct of integers; all-zero bytes
    // are a valid value.
    let mut info: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_taskinfo>() as libc::c_int;
    // SAFETY: the buffer is a proc_taskinfo of exactly `size` bytes, as the
    // PROC_PIDTASKINFO flavour requires.
    let written = unsafe {
        libc::proc_pidinfo(
            std::process::id() as libc::c_int,
            libc::PROC_PIDTASKINFO,
            0,
            (&mut info as *mut libc::proc_taskinfo).cast(),
            size,
        )
    };
    (written == size).then(|| info.pti_resident_size as f64 / (1024.0 * 1024.0))
}

#[cfg(windows)]
pub fn rss_mb() -> Option<f64> {
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: PROCESS_MEMORY_COUNTERS is a plain C struct of integers; all-zero
    // bytes are a valid value.
    let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
    counters.cb = size;
    // SAFETY: the pseudo handle needs no closing; `counters` is valid and
    // `size` is its size.
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) };
    (ok != 0).then(|| counters.WorkingSetSize as f64 / (1024.0 * 1024.0))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn rss_mb() -> Option<f64> {
    None
}

/// What the editor widget notes while drawing: the first frame with text and
/// the frame after it, by which time the first one has been presented.
#[derive(Debug, Default)]
pub struct FrameProbe {
    /// The first redraw of the window, with or without text.
    pub first_redraw: Cell<Option<Instant>>,
    pub first_text_draw: Cell<Option<Instant>>,
    pub presented: Cell<Option<Instant>>,
    /// "wgpu" or "tiny-skia": the renderer that actually drew.
    pub renderer: Cell<Option<&'static str>>,
}

impl FrameProbe {
    /// Waits for the next frame with text again, e.g. one showing the tabs a
    /// second start asked for.
    pub fn arm(&self) {
        self.first_text_draw.set(None);
        self.presented.set(None);
    }
}

/// One flat JSON object, written by hand to avoid a serialisation dependency.
#[derive(Debug, Default)]
pub struct Json(String);

impl Json {
    pub fn text(&mut self, key: &str, value: &str) -> &mut Self {
        self.key(key);
        self.0.push('"');
        for ch in value.chars() {
            match ch {
                '"' => self.0.push_str("\\\""),
                '\\' => self.0.push_str("\\\\"),
                ch if ch.is_control() => {
                    let _ = write!(self.0, "\\u{:04x}", u32::from(ch));
                }
                ch => self.0.push(ch),
            }
        }
        self.0.push('"');
        self
    }

    pub fn number(&mut self, key: &str, value: Option<f64>) -> &mut Self {
        self.key(key);
        match value {
            Some(value) if value.is_finite() => {
                let _ = write!(self.0, "{value:.2}");
            }
            _ => self.0.push_str("null"),
        }
        self
    }

    /// A JSON `true` or `false`.
    pub fn flag(&mut self, key: &str, value: bool) -> &mut Self {
        self.key(key);
        self.0.push_str(if value { "true" } else { "false" });
        self
    }

    fn key(&mut self, key: &str) {
        self.0.push(if self.0.is_empty() { '{' } else { ',' });
        let _ = write!(self.0, "\"{key}\":");
    }

    pub fn finish(&mut self) -> String {
        let mut line = std::mem::take(&mut self.0);
        if line.is_empty() {
            line.push('{');
        }
        line.push('}');
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_start_lies_before_main() {
        let clock = Clock::start();
        let ms = clock.ms(Instant::now());
        assert!(ms >= 0.0);
        if clock.source == "os" {
            // The test binary has been running for a moment, but not for minutes.
            assert!(ms < 600_000.0, "{ms} ms");
        }
    }

    #[test]
    fn resident_memory_is_reported() {
        if cfg!(any(target_os = "linux", target_os = "macos", windows)) {
            let mb = rss_mb().expect("rss");
            assert!(mb > 0.5 && mb < 100_000.0, "{mb} MiB");
        }
    }

    #[test]
    fn json_escapes_text_and_writes_null_for_missing_numbers() {
        let line = Json::default()
            .text("adapter", "GPU \"X\"\\1")
            .number("t_ms", Some(12.346))
            .number("missing", None)
            .finish();
        assert_eq!(
            line,
            r#"{"adapter":"GPU \"X\"\\1","t_ms":12.35,"missing":null}"#
        );
    }
}
