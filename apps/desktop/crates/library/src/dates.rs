//! Times as people say them, in this PC's time zone.

use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

const DAYS_IN_WEEK: i64 = 7;
const SECONDS_IN_MINUTE: i64 = 60;

/// `Never`, `Just now`, `14:02`, `Yesterday`, `3 days ago`, then a date.
pub fn when(time: Option<&str>) -> String {
    when_seen_from(time, &ZonedDateTime::now())
}

pub fn is_today(time: &str) -> bool {
    let now = ZonedDateTime::now();
    local(time, now.time_zone()).is_some_and(|date| date.date() == now.date())
}

/// A day still to come: `today`, `Friday`, or `28 Dec`.
pub fn upcoming_day(time: &str) -> String {
    upcoming_day_seen_from(time, &ZonedDateTime::now())
}

fn when_seen_from(time: Option<&str>, now: &ZonedDateTime) -> String {
    let Some(time) = time else {
        return "Never".into();
    };
    let Some(date) = local(time, now.time_zone()) else {
        return time.into();
    };
    match days_between(&date, now) {
        ..=0 if now.timestamp().as_second() - date.timestamp().as_second() < SECONDS_IN_MINUTE => {
            "Just now".into()
        }
        ..=0 => date.strftime("%H:%M").to_string(),
        1 => "Yesterday".into(),
        days if days < DAYS_IN_WEEK => format!("{days} days ago"),
        _ => calendar_date(&date, now),
    }
}

fn upcoming_day_seen_from(time: &str, now: &ZonedDateTime) -> String {
    let Some(date) = local(time, now.time_zone()) else {
        return time.into();
    };
    match days_between(now, &date) {
        ..=0 => "today".into(),
        days if days < DAYS_IN_WEEK => date.strftime("%A").to_string(),
        _ => calendar_date(&date, now),
    }
}

fn local(time: &str, zone: &TimeZone) -> Option<ZonedDateTime> {
    let time: Timestamp = time.parse().ok()?;
    Some(time.to_zoned_datetime(zone.clone()))
}

/// Counted in dates, so clocks going forward don't matter.
fn days_between(earlier: &ZonedDateTime, later: &ZonedDateTime) -> i64 {
    let days = earlier.date().duration_until(later.date());
    days.as_hours() / 24
}

fn calendar_date(date: &ZonedDateTime, now: &ZonedDateTime) -> String {
    let format = if date.year() == now.year() {
        "%-d %b"
    } else {
        "%-d %b %Y"
    };
    date.strftime(format).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> ZonedDateTime {
        "2026-12-28T15:30:00+05:30[Asia/Kolkata]".parse().unwrap()
    }

    #[test]
    fn says_when_something_was() {
        let cases = [
            (None, "Never"),
            (Some("2026-12-28T09:59:30Z"), "Just now"),
            (Some("2026-12-28T08:32:00Z"), "14:02"),
            // Late in the evening in London is already the next day here.
            (Some("2026-12-27T20:00:00Z"), "01:30"),
            (Some("2026-12-27T10:00:00Z"), "Yesterday"),
            (Some("2026-12-25T10:00:00Z"), "3 days ago"),
            (Some("2026-12-01T10:00:00Z"), "1 Dec"),
            (Some("2025-03-09T10:00:00Z"), "9 Mar 2025"),
        ];
        for (time, words) in cases {
            assert_eq!(when_seen_from(time, &now()), words, "{time:?}");
        }
    }

    #[test]
    fn says_which_day_is_coming() {
        let cases = [
            ("2026-12-28T17:00:00Z", "today"),
            ("2027-01-01T10:00:00Z", "Friday"),
            ("2027-01-20T10:00:00Z", "20 Jan 2027"),
        ];
        for (time, words) in cases {
            assert_eq!(upcoming_day_seen_from(time, &now()), words, "{time}");
        }
    }
}
