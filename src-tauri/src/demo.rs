//! Invented data for demonstrations and tests. Nothing here is a measurement or a real forecast.
//! The "sea level" is a sum of fixed constituents, so tests can check that the harmonic fit recovers them.

use crate::provider::{MarineData, MarineHour, WeatherData, WeatherHour};
use crate::timeutil::{days_from_civil, DAY, HOUR};

/// 16 Dec 2026, 13:00 UTC (10:00 at UTC-3).
pub const NOW: i64 = 20_803 * DAY + 13 * HOUR;
pub const UTC_OFFSET_S: i32 = -3 * 3600;

/// (name, speed deg/h, amplitude m, phase deg relative to Unix time zero)
pub const TIDE: &[(&str, f64, f64, f64)] = &[
    ("M2", 28.984_104_2, 0.70, 215.0),
    ("S2", 30.0, 0.24, 80.0),
    ("N2", 28.439_729_5, 0.14, 330.0),
    ("K1", 15.041_068_6, 0.10, 120.0),
    ("O1", 13.943_035_6, 0.07, 40.0),
];
pub const MEAN_LEVEL_M: f64 = 0.05;

pub fn sea_level(t: i64) -> f64 {
    let hours = t as f64 / 3600.0;
    MEAN_LEVEL_M + TIDE.iter().map(|&(_, speed, amp, phase)| amp * (speed.to_radians() * hours - phase.to_radians()).cos()).sum::<f64>()
}

fn local_midnight_of_demo_day() -> i64 {
    debug_assert_eq!(days_from_civil(2026, 12, 16), 20_803);
    20_803 * DAY + 3 * HOUR
}

/// Seven days of weather from local midnight of the demo day. The second day has an afternoon shower.
pub fn weather() -> WeatherData {
    let start = local_midnight_of_demo_day();
    let hours = (0..7 * 24)
        .map(|h| {
            let (day, hr) = (h / 24, (h % 24) as f64);
            let shower = day == 1 && (14..=17).contains(&(h % 24));
            let sun = (6..=18).contains(&(h % 24));
            WeatherHour {
                time: start + h as i64 * HOUR,
                temperature_c: 27.0 + 3.5 * (((hr - 9.0) / 24.0) * std::f64::consts::TAU).sin(),
                precipitation_probability: if shower { 65.0 } else { 8.0 },
                wind_speed_kmh: 16.0 + 6.0 * (((hr - 6.0) / 24.0) * std::f64::consts::TAU).sin(),
                wind_direction_deg: 110.0,
                uv_index: if sun { 9.0 * (((hr - 6.0) / 12.0) * std::f64::consts::PI).sin() } else { 0.0 },
                weather_code: if shower { 80 } else if sun { 1 } else { 0 },
            }
        })
        .collect();
    WeatherData { utc_offset_s: UTC_OFFSET_S, hours }
}

/// 92 days of past and 7 days of future hourly marine data, ending 7 days after local midnight of the demo day.
pub fn marine() -> MarineData {
    let start = local_midnight_of_demo_day();
    let first = start - 92 * DAY;
    let hours = (0..(92 + 7) * 24)
        .map(|h| {
            let time = first + h as i64 * HOUR;
            MarineHour {
                time,
                wave_height_m: Some(1.2 + 0.4 * (time as f64 / 3600.0 * std::f64::consts::TAU / 36.0).sin()),
                wave_period_s: Some(9.0),
                sea_surface_temp_c: Some(27.5),
                sea_level_m: Some(sea_level(time)),
            }
        })
        .collect();
    MarineData { hours }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_series_cover_the_expected_windows() {
        let w = weather();
        assert_eq!(w.hours.len(), 168);
        assert_eq!(w.hours[0].time, local_midnight_of_demo_day());
        assert_eq!(w.hours[1].time - w.hours[0].time, HOUR);
        let m = marine();
        assert_eq!(m.hours.len(), 99 * 24);
        assert!(m.hours.iter().all(|h| h.sea_level_m.is_some()));
        // "Now" falls inside both series.
        assert!(w.hours[0].time <= NOW && NOW < w.hours[167].time);
        assert!(m.hours[0].time < NOW && NOW < m.hours[m.hours.len() - 1].time);
    }
}
