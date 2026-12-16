//! Sunrise, sunset and moon phase, computed locally (no network).
//!
//! Sun: NOAA / "sunrise equation" with the standard -0.833 degree horizon (refraction plus the solar disc),
//! accurate to about a minute at low latitudes. Moon: mean synodic month from a known new moon, accurate to
//! roughly half a day, which is enough for fishing and tide-strength heuristics.

use serde::Serialize;

const SYNODIC_DAYS: f64 = 29.530_588_853;
/// Julian day of the new moon of 6 Jan 2000, 18:14 UTC.
const NEW_MOON_JD: f64 = 2_451_550.1;
const PHASES: [&str; 8] = [
    "New moon",
    "Waxing crescent",
    "First quarter",
    "Waxing gibbous",
    "Full moon",
    "Waning gibbous",
    "Last quarter",
    "Waning crescent",
];

pub fn julian_day(unix: i64) -> f64 {
    unix as f64 / 86_400.0 + 2_440_587.5
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoonInfo {
    /// 0 = new moon, 0.5 = full moon.
    pub cycle: f64,
    pub illumination: f64,
    pub age_days: f64,
    pub phase: &'static str,
}

pub fn moon_cycle(unix: i64) -> f64 {
    ((julian_day(unix) - NEW_MOON_JD) / SYNODIC_DAYS).rem_euclid(1.0)
}

pub fn moon_info(unix: i64) -> MoonInfo {
    let cycle = moon_cycle(unix);
    MoonInfo {
        cycle,
        illumination: (1.0 - (2.0 * std::f64::consts::PI * cycle).cos()) / 2.0,
        age_days: cycle * SYNODIC_DAYS,
        phase: PHASES[(cycle * 8.0 + 0.5).floor() as usize % 8],
    }
}

/// Days to the nearest new or full moon (spring tides follow both).
pub fn days_from_new_or_full(unix: i64) -> f64 {
    let c = moon_cycle(unix);
    c.min((c - 0.5).abs()).min(1.0 - c) * SYNODIC_DAYS
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunTimes {
    pub sunrise: Option<i64>,
    pub solar_noon: i64,
    pub sunset: Option<i64>,
}

/// Sun times for the local day that starts at `day_start` (Unix seconds). `lon` is positive towards the east.
/// Sunrise and sunset are `None` during polar day or night.
pub fn sun_times(day_start: i64, lat: f64, lon: f64) -> SunTimes {
    let jd_noon = julian_day(day_start + 43_200);
    // Whole days since J2000 whose solar transit is closest to local noon.
    let n = (jd_noon - 2_451_545.0 - 0.0009 + lon / 360.0).round();
    let j_star = n + 0.0009 - lon / 360.0;
    let m = (357.5291 + 0.985_600_28 * j_star).rem_euclid(360.0).to_radians();
    let c = 1.9148 * m.sin() + 0.0200 * (2.0 * m).sin() + 0.0003 * (3.0 * m).sin();
    let lambda = (m.to_degrees() + c + 180.0 + 102.9372).rem_euclid(360.0).to_radians();
    let transit = 2_451_545.0 + j_star + 0.0053 * m.sin() - 0.0069 * (2.0 * lambda).sin();
    let sin_dec = lambda.sin() * 23.4397_f64.to_radians().sin();
    let cos_dec = (1.0 - sin_dec * sin_dec).sqrt();
    let phi = lat.to_radians();
    let cos_h = ((-0.833_f64).to_radians().sin() - phi.sin() * sin_dec) / (phi.cos() * cos_dec);
    let to_unix = |jd: f64| ((jd - 2_440_587.5) * 86_400.0).round() as i64;
    if !(-1.0..=1.0).contains(&cos_h) {
        return SunTimes { sunrise: None, solar_noon: to_unix(transit), sunset: None };
    }
    let half_day = cos_h.acos().to_degrees() / 360.0;
    SunTimes { sunrise: Some(to_unix(transit - half_day)), solar_noon: to_unix(transit), sunset: Some(to_unix(transit + half_day)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeutil::{local_midnight, unix, HOUR};

    fn assert_phase(t: i64, expected_cycle: f64, label: &str) {
        let c = moon_cycle(t);
        let d = (c - expected_cycle).abs().min(1.0 - (c - expected_cycle).abs());
        assert!(d < 0.03, "{label}: cycle {c:.3}, expected {expected_cycle}");
    }

    #[test]
    fn moon_phase_matches_published_events() {
        // Dates and times from published almanac events (UTC).
        assert_phase(unix(2000, 1, 6, 18, 14), 0.0, "new moon 2000-01-06");
        assert_phase(unix(2000, 1, 21, 4, 40), 0.5, "full moon 2000-01-21");
        assert_phase(unix(2024, 4, 8, 18, 21), 0.0, "new moon 2024-04-08 (total solar eclipse)");
        assert_phase(unix(2025, 3, 14, 6, 55), 0.5, "full moon 2025-03-14 (total lunar eclipse)");
    }

    #[test]
    fn moon_info_is_consistent() {
        let full = moon_info(unix(2000, 1, 21, 4, 40));
        assert_eq!(full.phase, "Full moon");
        assert!(full.illumination > 0.99);
        let new = moon_info(unix(2000, 1, 6, 18, 14));
        assert_eq!(new.phase, "New moon");
        assert!(new.illumination < 0.01);
        assert!(days_from_new_or_full(unix(2000, 1, 21, 4, 40)) < 0.5);
        assert!(days_from_new_or_full(unix(2000, 1, 14, 0, 0)) > 6.0); // roughly first quarter
    }

    const RECIFE: (f64, f64) = (-8.05, -34.9);

    fn day_length_hours(t: SunTimes) -> f64 {
        (t.sunset.unwrap() - t.sunrise.unwrap()) as f64 / 3600.0
    }

    #[test]
    fn recife_in_december_follows_the_geometry() {
        let start = local_midnight(unix(2026, 12, 16, 15, 0), -3 * HOUR);
        let t = sun_times(start, RECIFE.0, RECIFE.1);
        // Solar noon at 34.9 W is about 14:21 UTC (12:00 UTC + 34.9/15 h, minus a small equation-of-time term).
        let noon_utc_minutes = (t.solar_noon - unix(2026, 12, 16, 0, 0)) as f64 / 60.0;
        assert!((noon_utc_minutes - 14.0 * 60.0 - 20.0).abs() < 8.0, "noon {noon_utc_minutes}");
        // Day length from cos H = (sin(-0.833) - sin(lat) sin(dec)) / (cos(lat) cos(dec)) with dec about -23.3 deg.
        let hours = day_length_hours(t);
        assert!(hours > 12.45 && hours < 12.75, "day length {hours}");
        // The two half-days are equal.
        let before = (t.solar_noon - t.sunrise.unwrap()) as f64;
        let after = (t.sunset.unwrap() - t.solar_noon) as f64;
        assert!((before - after).abs() < 2.0);
        // At UTC-3 the local clock reads about 05:03 for sunrise and 17:37 for sunset.
        let local = |x: i64| ((x - start) as f64) / 3600.0;
        assert!((local(t.sunrise.unwrap()) - 5.05).abs() < 0.2, "sunrise {}", local(t.sunrise.unwrap()));
        assert!((local(t.sunset.unwrap()) - 17.6).abs() < 0.2, "sunset {}", local(t.sunset.unwrap()));
    }

    #[test]
    fn southern_winter_days_are_shorter() {
        let december = local_midnight(unix(2026, 12, 21, 15, 0), -3 * HOUR);
        let june = local_midnight(unix(2026, 6, 21, 15, 0), -3 * HOUR);
        let d = day_length_hours(sun_times(december, RECIFE.0, RECIFE.1));
        let j = day_length_hours(sun_times(june, RECIFE.0, RECIFE.1));
        assert!(d > 12.45 && d < 12.75, "december {d}");
        assert!(j > 11.5 && j < 11.8, "june {j}");
    }

    #[test]
    fn equator_at_the_equinox_is_a_little_over_twelve_hours() {
        let start = local_midnight(unix(2026, 3, 20, 12, 0), 0);
        let hours = day_length_hours(sun_times(start, 0.0, 0.0));
        assert!(hours > 12.05 && hours < 12.20, "{hours}"); // refraction and the disc add about 7 minutes
    }

    #[test]
    fn polar_night_has_no_sunrise() {
        let start = local_midnight(unix(2026, 12, 21, 12, 0), 0);
        let t = sun_times(start, 80.0, 15.0);
        assert_eq!((t.sunrise, t.sunset), (None, None));
    }
}
