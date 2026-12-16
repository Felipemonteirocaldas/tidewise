//! Small calendar helpers on Unix seconds. No time-zone database: callers pass the UTC offset they were given.

pub const DAY: i64 = 86_400;
pub const HOUR: i64 = 3_600;

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month as i64 + 9) % 12; // March = 0
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Unix seconds of a UTC date and time.
#[cfg(test)]
pub fn unix(year: i64, month: u32, day: u32, hour: i64, minute: i64) -> i64 {
    days_from_civil(year, month, day) * DAY + hour * HOUR + minute * 60
}

/// Unix seconds of the local midnight that starts the local day containing `t`.
pub fn local_midnight(t: i64, utc_offset_s: i64) -> i64 {
    (t + utc_offset_s).div_euclid(DAY) * DAY - utc_offset_s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_known_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 1, 1), 10_957);
        // 2000 was a leap year, 1900 was not.
        assert_eq!(days_from_civil(2000, 3, 1) - days_from_civil(2000, 2, 28), 2);
        assert_eq!(days_from_civil(1900, 3, 1) - days_from_civil(1900, 2, 28), 1);
        assert_eq!(unix(2000, 1, 6, 18, 14), 947_182_440);
    }

    #[test]
    fn local_midnight_respects_offset() {
        let t = unix(2026, 12, 16, 13, 0);
        let midnight = local_midnight(t, -3 * HOUR);
        assert_eq!(midnight, unix(2026, 12, 16, 3, 0)); // 00:00 at UTC-3
        assert_eq!(local_midnight(midnight, -3 * HOUR), midnight);
        assert_eq!(local_midnight(midnight - 1, -3 * HOUR), midnight - DAY);
    }
}
