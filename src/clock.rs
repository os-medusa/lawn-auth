// SPDX-License-Identifier: GPL-3.0-only
//! Local, display-only clock. The host still owns the screen and its snapshot.
//! No system clock writes, locale files, external service, or auth state.

use lawn_toolkit::base::locale::{CalendarDate, ClockTime, DateTime, FormatType, Locale};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Follow the (possibly host-selected) Toolkit locale or explicitly choose
/// an hour cycle for this presentation. The date always follows that locale.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HourCycle {
    #[default]
    Locale,
    TwelveHour,
    TwentyFourHour,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ClockLabels {
    pub time: String,
    pub date: String,
}

impl ClockLabels {
    fn from_local(
        date: CalendarDate,
        time: ClockTime,
        locale: &Locale,
        cycle: HourCycle,
    ) -> Option<Self> {
        if !(1..=9999).contains(&date.year) || !date.is_valid() || !time.is_valid() {
            return None;
        }
        let locale_twenty_four = locale.uses_twenty_four_hour_time();
        let twenty_four = match cycle {
            HourCycle::Locale => locale_twenty_four,
            HourCycle::TwelveHour => false,
            HourCycle::TwentyFourHour => true,
        };
        let pattern = locale.time_format(FormatType::Short);
        // Keep the actual locale's punctuation, ordering, and digits where
        // its short time pattern is minute-resolution (the POSIX fallback
        // includes seconds). Otherwise use the shared Toolkit formatter with
        // a minute-only pattern and its localized digits/day-period text.
        let pattern_matches_cycle = if twenty_four {
            pattern.contains('H') && !pattern.contains(['a', 'A'])
        } else {
            pattern.contains('h') && pattern.contains(['a', 'A'])
        };
        let mut time_text = if locale_twenty_four == twenty_four
            && pattern_matches_cycle
            && pattern.contains('m')
            && !pattern.contains(['s', 'z', 't'])
        {
            locale.format_time(time, FormatType::Short)
        } else {
            locale.format_time_pattern(time, if twenty_four { "HH:mm" } else { "h:mm Ap" })
        };
        if time_text.trim().is_empty() {
            time_text = if twenty_four {
                format!("{:02}:{:02}", time.hour, time.minute)
            } else {
                let hour = (time.hour + 11) % 12 + 1;
                let period = if time.hour < 12 { "AM" } else { "PM" };
                format!("{hour}:{:02} {period}", time.minute)
            };
        }
        let mut date_text = locale.format_date(date, FormatType::Long);
        if date_text.trim().is_empty() {
            date_text = format!("{:04}-{:02}-{:02}", date.year, date.month, date.day);
        }
        Some(Self {
            time: time_text,
            date: date_text,
        })
    }
}

pub(crate) struct ClockReading {
    pub labels: Option<ClockLabels>,
    pub next: Duration,
}

const SECOND: i128 = 1_000_000_000;
const MINUTE: i128 = 60 * SECOND;

fn delay_to_minute(nanos: i128, local_second: Option<i32>) -> Duration {
    let fraction = nanos.rem_euclid(SECOND);
    let elapsed = local_second.map_or_else(
        || nanos.rem_euclid(MINUTE),
        |second| i128::from(second) * SECOND + fraction,
    );
    Duration::from_nanos((MINUTE - elapsed) as u64)
}

/// Sample the wall clock once. Recompute the delay on every wake, rather than
/// adding one minute to a cached value (which would drift or miss a wall-clock
/// correction). The local seconds also cover historical non-minute UTC offsets.
pub(crate) fn read_at(now: SystemTime, cycle: HourCycle, locale: &Locale) -> ClockReading {
    let nanos = match now.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i128,
        Err(e) => -(e.duration().as_nanos() as i128),
    };
    let seconds = nanos.div_euclid(SECOND);
    // Guard the shared native calendar conversion from pathological wall
    // times outside civil years 1..=9999. Display falls back to the host's
    // labels when the operating system cannot provide a valid local date.
    let localized = (-62_135_596_800..253_402_300_800)
        .contains(&seconds)
        .then(|| DateTime::from_seconds_since_epoch(seconds as i64));
    let labels = localized
        .as_ref()
        .and_then(|local| ClockLabels::from_local(local.date, local.time, locale, cycle));
    let local_second = localized
        .as_ref()
        .filter(|local| local.time.is_valid() && local.date.is_valid())
        .map(|local| local.time.second);
    ClockReading {
        labels,
        next: delay_to_minute(nanos, local_second),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(hour: i32, minute: i32) -> ClockTime {
        ClockTime {
            hour,
            minute,
            second: 59,
            millisecond: 0,
        }
    }
    fn date() -> CalendarDate {
        CalendarDate {
            year: 2026,
            month: 12,
            day: 31,
        }
    }
    fn labels(locale: &Locale, hour: i32, minute: i32, cycle: HourCycle) -> ClockLabels {
        ClockLabels::from_local(date(), local(hour, minute), locale, cycle).unwrap()
    }

    #[test]
    fn minute_only_posix_fallback_and_explicit_hour_cycles() {
        let c = Locale::new("C");
        assert_eq!(labels(&c, 0, 5, HourCycle::Locale).time, "00:05");
        assert_eq!(labels(&c, 0, 5, HourCycle::TwelveHour).time, "12:05 AM");
        assert_eq!(labels(&c, 12, 5, HourCycle::TwelveHour).time, "12:05 PM");
        assert_eq!(labels(&c, 23, 5, HourCycle::TwelveHour).time, "11:05 PM");
        assert_eq!(labels(&c, 23, 5, HourCycle::TwentyFourHour).time, "23:05");
        assert_eq!(
            labels(&c, 23, 5, HourCycle::Locale).date,
            "Thursday, 31 December 2026"
        );
        let invalid = CalendarDate {
            year: 2026,
            month: 2,
            day: 30,
        };
        assert!(ClockLabels::from_local(invalid, local(21, 37), &c, HourCycle::Locale).is_none());
    }

    #[test]
    fn shared_icu_locale_date_and_preferred_cycle() {
        let us = Locale::new("en_US");
        let ru = Locale::new("ru_RU");
        let english = labels(&us, 13, 5, HourCycle::Locale);
        assert!(
            english.time.starts_with("1:05") && english.time.contains("PM"),
            "{english:?}"
        );
        assert!(
            english.date.contains("Thursday") && english.date.contains("December"),
            "{english:?}"
        );
        let russian = labels(&ru, 13, 5, HourCycle::Locale);
        assert_eq!(russian.time, "13:05");
        assert!(
            russian.date.to_lowercase().contains("четверг")
                && russian.date.to_lowercase().contains("декабр"),
            "{russian:?}"
        );
        assert_eq!(labels(&us, 13, 5, HourCycle::TwentyFourHour).time, "13:05");
        let regional = Locale::regional(
            "en_US",
            &lawn_toolkit::base::locale::RegionalPreferences {
                region: "US".into(),
                twenty_four_hour: Some(true),
                ..Default::default()
            },
        );
        assert_eq!(labels(&regional, 13, 5, HourCycle::Locale).time, "13:05");
        let fallback = labels(&Locale::new("not a locale"), 23, 5, HourCycle::Locale);
        assert_eq!(fallback.time, "23:05");
        assert!(!fallback.date.is_empty());
    }

    #[test]
    fn minute_boundary_is_fresh_after_forward_and_backward_corrections() {
        let millis = |ms: i128, second| delay_to_minute(ms * 1_000_000, second);
        assert_eq!(millis(0, Some(0)), Duration::from_secs(60));
        assert_eq!(millis(59_750, Some(59)), Duration::from_millis(250));
        assert_eq!(millis(14_403_250, Some(3)), Duration::from_millis(56_750));
        assert_eq!(millis(1000, Some(1)), Duration::from_secs(59));
        assert_eq!(millis(-250, Some(59)), Duration::from_millis(250));
        // Legacy local UTC offsets can be non-minute-aligned.
        assert_eq!(millis(2_250, Some(32)), Duration::from_millis(27_750));
        // Invalid local calendar falls back to the epoch minute schedule.
        assert_eq!(millis(-250, None), Duration::from_millis(250));
    }

    #[test]
    fn system_local_time_and_dst() {
        // A fresh subprocess gives libc the named TZ at startup. Do not
        // mutate global environment or locale in a multi-threaded process.
        const CASE: &str = "LAWN_AUTH_CLOCK_TEST_ZONE";
        if let Ok(case) = std::env::var(CASE) {
            let c = Locale::new("C");
            let time = |seconds| {
                read_at(
                    UNIX_EPOCH + Duration::from_secs(seconds),
                    HourCycle::Locale,
                    &c,
                )
                .labels
                .unwrap()
            };
            match case.as_str() {
                "yekaterinburg" => {
                    let value = time(1_798_743_780); // 2026-12-31 19:03 UTC
                    assert_eq!(value.time, "00:03");
                    assert_eq!(value.date, "Friday, 1 January 2027");
                }
                "new_york" => {
                    assert_eq!(time(1_741_503_599).time, "01:59");
                    assert_eq!(time(1_741_503_600).time, "03:00");
                    assert_eq!(time(1_762_063_199).time, "01:59");
                    assert_eq!(time(1_762_063_200).time, "01:00");
                }
                _ => panic!("unexpected fixture zone"),
            }
            return;
        }
        for (tz, case) in [
            ("Asia/Yekaterinburg", "yekaterinburg"),
            ("America/New_York", "new_york"),
        ] {
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "clock::tests::system_local_time_and_dst",
                    "--nocapture",
                ])
                .env("TZ", tz)
                .env(CASE, case)
                .output()
                .unwrap();
            let out = String::from_utf8_lossy(&result.stdout);
            let err = String::from_utf8_lossy(&result.stderr);
            assert!(
                result.status.success() && out.contains("1 passed; 0 failed"),
                "{tz}: {out}\n{err}"
            );
        }
    }
}
