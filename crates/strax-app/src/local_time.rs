//! The moment and the offset of local time from the operating system
//! (GOAL.md, M23, "Datum und Uhrzeit einfügen"). The calendar is in the
//! core ([`strax_core::DateFormat`]).

use std::time::{SystemTime, UNIX_EPOCH};

use strax_core::LocalTime;

/// Now, with the offset of local time the system uses at this moment.
pub fn now() -> LocalTime {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64);
    LocalTime {
        seconds,
        offset_minutes: offset_minutes(seconds),
    }
}

/// Unix: `localtime_r` knows the time zone (`TZ`, `/etc/localtime`) and
/// reports its offset in `tm_gmtoff`.
#[cfg(unix)]
fn offset_minutes(seconds: i64) -> i32 {
    let time = seconds as libc::time_t;
    // SAFETY: an all-zero `tm` is a valid value of this plain C struct.
    let mut local: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: `localtime_r` only reads `time` and writes into `local`,
    // both live for the call; it is the thread-safe variant.
    let filled = unsafe { libc::localtime_r(&time, &mut local) };
    if filled.is_null() {
        return 0;
    }
    (local.tm_gmtoff / 60) as i32
}

/// Windows: the difference between local time and UTC as the system
/// reports both, rounded to whole minutes.
#[cfg(windows)]
fn offset_minutes(_seconds: i64) -> i32 {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
    // SAFETY: an all-zero SYSTEMTIME is a valid value of this plain struct.
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // SAFETY: as above.
    let mut utc: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // SAFETY: both calls only write into the structure they get, which
    // lives for the call.
    unsafe {
        GetLocalTime(&mut local);
        GetSystemTime(&mut utc);
    }
    let minutes = |time: &SYSTEMTIME| {
        let days = days_from_civil(
            i64::from(time.wYear),
            i64::from(time.wMonth),
            i64::from(time.wDay),
        );
        days * 1440 + i64::from(time.wHour) * 60 + i64::from(time.wMinute)
    };
    (minutes(&local) - minutes(&utc)) as i32
}

/// Days from 1970-01-01 (Howard Hinnant's algorithm), for Windows, which
/// reports dates instead of seconds.
#[cfg(windows)]
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offset_of_local_time_is_less_than_a_day() {
        let now = now();
        assert!(now.seconds > 1_700_000_000, "the clock is set");
        assert!(now.offset_minutes.abs() < 24 * 60);
    }
}
