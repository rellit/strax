//! Inserting date and time (GOAL.md, M23): a moment as seconds since the
//! Unix epoch and the offset of local time, written in several formats.
//! The calendar is computed here, so these tests pin leap years, dates
//! before 1970 and offsets that are not whole hours.

use strax_core::{DateFormat, LocalTime};

fn at(seconds: i64, offset_minutes: i32) -> LocalTime {
    LocalTime {
        seconds,
        offset_minutes,
    }
}

#[test]
fn the_epoch_is_the_first_of_january_1970() {
    assert_eq!(
        DateFormat::Iso8601.write(at(0, 0)),
        "1970-01-01T00:00:00+00:00"
    );
}

#[test]
fn leap_days_are_counted() {
    assert_eq!(DateFormat::Date.write(at(951_782_400, 0)), "2000-02-29");
    assert_eq!(DateFormat::Date.write(at(1_709_208_000, 0)), "2024-02-29");
}

#[test]
fn days_before_1970_are_dated_correctly() {
    assert_eq!(DateFormat::Date.write(at(-86_400, 0)), "1969-12-31");
}

#[test]
fn the_offset_moves_the_local_date_and_time() {
    // 2025-12-11 13:03:27 UTC is 18:33:27 in India (+05:30).
    assert_eq!(
        DateFormat::Iso8601.write(at(1_765_458_207, 330)),
        "2025-12-11T18:33:27+05:30"
    );
    // … and 03:03 the same day in Hawaii (-10:00).
    assert_eq!(
        DateFormat::DateTime.write(at(1_765_458_207, -600)),
        "2025-12-11 03:03"
    );
}

#[test]
fn every_format_writes_the_same_moment() {
    let moment = at(1_765_458_207, 60);
    let written: Vec<String> = DateFormat::ALL
        .iter()
        .map(|format| format.write(moment))
        .collect();
    assert_eq!(
        written,
        [
            "2025-12-11",
            "2025-12-11 14:03",
            "2025-12-11T14:03:27+01:00",
            "11.12.2025 14:03",
            "12/11/2025 2:03 PM",
            "Thu, 11 Dec 2025 14:03:27 +0100",
            "14:03:27",
            "1765458207",
        ]
    );
}

#[test]
fn midnight_and_noon_are_twelve_in_the_us_format() {
    assert_eq!(
        DateFormat::UsDateTime.write(at(0, 0)),
        "01/01/1970 12:00 AM"
    );
    assert_eq!(
        DateFormat::UsDateTime.write(at(12 * 3600, 0)),
        "01/01/1970 12:00 PM"
    );
}
