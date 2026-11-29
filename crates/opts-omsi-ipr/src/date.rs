//! RFC 1123 HTTP-date parsing and the calendar checks behind it.

use crate::{HttpDate, Weekday};

pub(crate) const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Parses one trimmed line as an RFC 1123 date. Returns the reason on failure.
pub(crate) fn parse_http_date(text: &str) -> Result<HttpDate, &'static str> {
    let parts: Vec<&str> = text.split(' ').collect();
    if parts.len() != 6 {
        return Err("expected six fields separated by single spaces");
    }
    let [wd, day, month, year, time, zone] =
        [parts[0], parts[1], parts[2], parts[3], parts[4], parts[5]];
    if zone != "GMT" {
        return Err("the zone is not GMT");
    }
    let weekday = parse_weekday(wd)?;
    let day = two_digits(day).ok_or("the day is not two digits")?;
    let month_index = MONTHS
        .iter()
        .position(|m| *m == month)
        .ok_or("the month is not a three-letter English name")?;
    let month = u8::try_from(month_index + 1).map_err(|_| "month out of range")?;
    if year.len() != 4 || !year.bytes().all(|b| b.is_ascii_digit()) {
        return Err("the year is not four digits");
    }
    let year: u16 = year.parse().map_err(|_| "the year is out of range")?;
    let (hour, minute, second) = parse_time(time)?;

    if day == 0 || day > days_in_month(year, month) {
        return Err("the day does not exist in that month");
    }
    let date = HttpDate {
        weekday,
        day,
        month,
        year,
        hour,
        minute,
        second,
    };
    if weekday_of(year, month, day) != weekday {
        return Err("the weekday does not match the calendar date");
    }
    Ok(date)
}

fn parse_weekday(token: &str) -> Result<Weekday, &'static str> {
    Ok(match token {
        "Mon," => Weekday::Mon,
        "Tue," => Weekday::Tue,
        "Wed," => Weekday::Wed,
        "Thu," => Weekday::Thu,
        "Fri," => Weekday::Fri,
        "Sat," => Weekday::Sat,
        "Sun," => Weekday::Sun,
        _ => return Err("the weekday is not a three-letter English name followed by a comma"),
    })
}

fn parse_time(token: &str) -> Result<(u8, u8, u8), &'static str> {
    let fields: Vec<&str> = token.split(':').collect();
    if fields.len() != 3 {
        return Err("the time is not HH:MM:SS");
    }
    let hour = two_digits(fields[0]).ok_or("the hour is not two digits")?;
    let minute = two_digits(fields[1]).ok_or("the minute is not two digits")?;
    let second = two_digits(fields[2]).ok_or("the second is not two digits")?;
    if hour > 23 || minute > 59 || second > 59 {
        return Err("the time is out of range");
    }
    Ok((hour, minute, second))
}

/// Exactly two ASCII digits as a number; anything else is `None`.
fn two_digits(text: &str) -> Option<u8> {
    if text.len() != 2 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn is_leap(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Day of the week of a proleptic Gregorian date (Sakamoto's method).
fn weekday_of(year: u16, month: u8, day: u8) -> Weekday {
    const OFFSET: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = i32::from(year) - i32::from(month < 3);
    let index = (y + y / 4 - y / 100 + y / 400 + OFFSET[usize::from(month - 1)] + i32::from(day))
        .rem_euclid(7);
    // Sakamoto's method counts from Sunday = 0.
    match index {
        0 => Weekday::Sun,
        1 => Weekday::Mon,
        2 => Weekday::Tue,
        3 => Weekday::Wed,
        4 => Weekday::Thu,
        5 => Weekday::Fri,
        _ => Weekday::Sat,
    }
}
