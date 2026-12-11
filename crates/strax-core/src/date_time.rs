//! Date and time to insert into the text (GOAL.md, M23). The user
//! interface asks the operating system for the moment and the offset of
//! local time; the calendar and the formats are here.

/// A moment and the offset of local time at that moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    /// Seconds since 1970-01-01 00:00:00 UTC.
    pub seconds: i64,
    /// Local time minus UTC, in minutes (`60` for CET, `-300` for EST).
    pub offset_minutes: i32,
}

/// A way to write date and time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateFormat {
    /// `2026-12-11`
    Date,
    /// `2026-12-11 14:03`
    DateTime,
    /// `2026-12-11T14:03:27+01:00`
    Iso8601,
    /// `11.12.2026 14:03`
    DottedDateTime,
    /// `12/11/2026 2:03 PM`
    UsDateTime,
    /// `Fri, 11 Dec 2026 14:03:27 +0100`, as in e-mail headers (RFC 2822).
    Rfc2822,
    /// `14:03:27`
    Time,
    /// `1765458207`: seconds since 1970 in UTC.
    UnixSeconds,
}

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

impl DateFormat {
    /// Every format, in the order the menu lists them.
    pub const ALL: [DateFormat; 8] = [
        DateFormat::Date,
        DateFormat::DateTime,
        DateFormat::Iso8601,
        DateFormat::DottedDateTime,
        DateFormat::UsDateTime,
        DateFormat::Rfc2822,
        DateFormat::Time,
        DateFormat::UnixSeconds,
    ];

    /// `moment` in this format, in local time.
    pub fn write(self, moment: LocalTime) -> String {
        let local = moment.seconds + i64::from(moment.offset_minutes) * 60;
        let days = local.div_euclid(86_400);
        let second_of_day = local.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        let (hour, minute, second) = (
            second_of_day / 3600,
            second_of_day / 60 % 60,
            second_of_day % 60,
        );
        let date = format!("{year:04}-{month:02}-{day:02}");
        match self {
            DateFormat::Date => date,
            DateFormat::DateTime => format!("{date} {hour:02}:{minute:02}"),
            DateFormat::Iso8601 => format!(
                "{date}T{hour:02}:{minute:02}:{second:02}{}",
                offset(moment.offset_minutes, true)
            ),
            DateFormat::DottedDateTime => {
                format!("{day:02}.{month:02}.{year:04} {hour:02}:{minute:02}")
            }
            DateFormat::UsDateTime => {
                let half = if hour < 12 { "AM" } else { "PM" };
                let clock_hour = match hour % 12 {
                    0 => 12,
                    hour => hour,
                };
                format!("{month:02}/{day:02}/{year:04} {clock_hour}:{minute:02} {half}")
            }
            DateFormat::Rfc2822 => {
                // 1970-01-01 was a Thursday.
                let weekday = WEEKDAYS[(days + 3).rem_euclid(7) as usize];
                let month_name = MONTHS[month as usize - 1];
                format!(
                    "{weekday}, {day:02} {month_name} {year:04} {hour:02}:{minute:02}:{second:02} {}",
                    offset(moment.offset_minutes, false)
                )
            }
            DateFormat::Time => format!("{hour:02}:{minute:02}:{second:02}"),
            DateFormat::UnixSeconds => moment.seconds.to_string(),
        }
    }
}

/// `+01:00` (with `colon`) or `+0100`.
fn offset(minutes: i32, colon: bool) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let minutes = minutes.unsigned_abs();
    let separator = if colon { ":" } else { "" };
    format!("{sign}{:02}{separator}{:02}", minutes / 60, minutes % 60)
}

/// Year, month and day of a day counted from 1970-01-01, in the
/// proleptic Gregorian calendar (the algorithm of Howard Hinnant,
/// "chrono-Compatible Low-Level Date Algorithms").
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}
