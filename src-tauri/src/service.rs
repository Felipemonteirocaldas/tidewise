//! Turns raw weather and marine data into the overview shown by the app. Pure: no clock, no network.

use crate::astro::{days_from_new_or_full, moon_info, sun_times, SunTimes};
use crate::beaches::Beach;
use crate::error::AppError;
use crate::harmonic::{self, ExtremeKind};
use crate::model::*;
use crate::provider::{MarineData, WeatherData};
use crate::scoring::{best_window, score, Activity, ScoreInput, TideTrend};
use crate::timeutil::{local_midnight, DAY, HOUR};
use std::collections::HashMap;

pub const DAYS: i64 = 7;
const CURVE_STEP: i64 = 600;
const HOLDOUT_HOURS: f64 = 7.0 * 24.0;
/// Below this rate (metres per hour) the tide counts as slack.
const SLACK_RATE: f64 = 0.02;

pub fn build_overview(
    beach: &Beach,
    weather: &WeatherData,
    marine: &MarineData,
    now: i64,
    source: DataSource,
    cache_age_seconds: Option<i64>,
) -> Result<Overview, AppError> {
    let offset = weather.utc_offset_s as i64;
    let start = local_midnight(now, offset);
    let end = start + DAYS * DAY;

    let samples: Vec<(i64, f64)> = marine.hours.iter().filter_map(|h| h.sea_level_m.map(|v| (h.time, v))).collect();
    let fit_end = samples.iter().map(|s| s.0).max().unwrap_or(now);
    let report = harmonic::fit(&samples, HOLDOUT_HOURS)
        .map_err(|e| AppError::NoData(format!("no tide model for {}: {e}", beach.name)))?;
    let model = &report.model;

    let curve: Vec<TidePoint> = (start..=end).step_by(CURVE_STEP as usize).map(|t| TidePoint { t, h: model.height(t) }).collect();
    let extremes: Vec<_> = model.extremes(start, end);
    let highs: Vec<f64> = extremes.iter().filter(|e| e.kind == ExtremeKind::High).map(|e| e.height_m).collect();
    let lows: Vec<f64> = extremes.iter().filter(|e| e.kind == ExtremeKind::Low).map(|e| e.height_m).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let level_bounds = if highs.is_empty() || lows.is_empty() { None } else { Some((mean(&lows), mean(&highs))) };
    // 0 = mean low water, 1 = mean high water; None when the daily range is too small to be meaningful.
    let tide_level = |h: f64| level_bounds.filter(|(lo, hi)| hi - lo > 0.2).map(|(lo, hi)| ((h - lo) / (hi - lo)).clamp(0.0, 1.0));

    let days: Vec<DayInfo> = (0..DAYS)
        .map(|d| {
            let day_start = start + d * DAY;
            let sun = sun_times(day_start, beach.latitude, beach.longitude);
            let heights = curve.iter().filter(|p| p.t >= day_start && p.t < day_start + DAY).map(|p| p.h);
            let (lo, hi) = heights.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
            DayInfo { day_start, sunrise: sun.sunrise, sunset: sun.sunset, moon: moon_info(day_start + 12 * HOUR), tide_range_m: hi - lo }
        })
        .collect();
    let sun_of = |d: &DayInfo| SunTimes { sunrise: d.sunrise, solar_noon: 0, sunset: d.sunset };

    let marine_by_time: HashMap<i64, _> = marine.hours.iter().map(|h| (h.time, h)).collect();
    let mut hourly = Vec::new();
    let mut inputs = Vec::new();
    for w in weather.hours.iter().filter(|w| w.time >= start && w.time < end) {
        let m = marine_by_time.get(&w.time);
        hourly.push(HourlyPoint {
            time: w.time,
            temperature_c: w.temperature_c,
            precipitation_probability: w.precipitation_probability,
            wind_speed_kmh: w.wind_speed_kmh,
            wind_direction_deg: w.wind_direction_deg,
            uv_index: w.uv_index,
            weather_code: w.weather_code,
            wave_height_m: m.and_then(|m| m.wave_height_m),
            wave_period_s: m.and_then(|m| m.wave_period_s),
            sea_surface_temp_c: m.and_then(|m| m.sea_surface_temp_c),
        });

        let middle = w.time + HOUR / 2;
        let day = &days[((w.time - start) / DAY) as usize];
        let sun = sun_of(day);
        let (daylight, near_sun_edge) = match (sun.sunrise, sun.sunset) {
            (Some(rise), Some(set)) => (
                w.time + HOUR > rise && w.time < set,
                (middle - rise).abs() <= HOUR || (middle - set).abs() <= HOUR,
            ),
            _ => (true, false),
        };
        let rate = model.rate(middle);
        let trend = if rate > SLACK_RATE { TideTrend::Rising } else if rate < -SLACK_RATE { TideTrend::Falling } else { TideTrend::Slack };
        inputs.push(ScoreInput {
            temperature_c: w.temperature_c,
            rain_pct: w.precipitation_probability,
            wind_kmh: w.wind_speed_kmh,
            uv: w.uv_index,
            wave_height_m: m.and_then(|m| m.wave_height_m),
            wave_period_s: m.and_then(|m| m.wave_period_s),
            tide_trend: Some(trend),
            tide_level: tide_level(model.height(middle)),
            daylight,
            near_sun_edge,
            moon_near_new_or_full: days_from_new_or_full(middle) <= 2.0,
        });
    }
    if hourly.is_empty() {
        return Err(AppError::NoData("the forecast does not cover today".into()));
    }

    let activities = Activity::ALL
        .iter()
        .map(|&activity| {
            let scores: Vec<_> = inputs.iter().map(|i| score(activity, i)).collect();
            let hours: Vec<HourScore> =
                hourly.iter().zip(&scores).map(|(h, s)| HourScore { time: h.time, score: s.value, reasons: s.reasons.clone() }).collect();
            let best_windows = days
                .iter()
                .filter_map(|day| {
                    let indices: Vec<usize> = (0..hours.len()).filter(|&i| hours[i].time >= day.day_start && hours[i].time < day.day_start + DAY).collect();
                    let values: Vec<Option<u8>> = indices.iter().map(|&i| hours[i].score).collect();
                    best_window(&values, 3).map(|(s, average)| BestWindow {
                        day_start: day.day_start,
                        start: hours[indices[s]].time,
                        end: hours[indices[s]].time + 3 * HOUR,
                        average,
                    })
                })
                .collect();
            ActivityForecast { id: activity.id(), label: activity.label(), hours, best_windows }
        })
        .collect();

    let current = hourly.iter().rev().find(|h| h.time <= now).unwrap_or(&hourly[0]);
    let rate_now = model.rate(now);
    let tide_trend = if rate_now > SLACK_RATE { TideTrend::Rising } else if rate_now < -SLACK_RATE { TideTrend::Falling } else { TideTrend::Slack };
    let now_summary = NowSummary {
        time: current.time,
        temperature_c: current.temperature_c,
        wind_speed_kmh: current.wind_speed_kmh,
        wind_direction_deg: current.wind_direction_deg,
        uv_index: current.uv_index,
        weather_code: current.weather_code,
        wave_height_m: current.wave_height_m,
        wave_period_s: current.wave_period_s,
        sea_surface_temp_c: current.sea_surface_temp_c,
        tide_height_m: model.height(now),
        tide_rate_m_per_hour: rate_now,
        tide_trend,
        next_high: extremes.iter().find(|e| e.kind == ExtremeKind::High && e.time >= now).cloned(),
        next_low: extremes.iter().find(|e| e.kind == ExtremeKind::Low && e.time >= now).cloned(),
        moon: moon_info(now),
    };

    Ok(Overview {
        beach: *beach,
        generated_at: now,
        source,
        cache_age_seconds,
        utc_offset_seconds: weather.utc_offset_s,
        now: now_summary,
        days,
        hourly,
        tide: TideReport {
            curve,
            extremes,
            model: ModelSummary {
                mean_m: model.mean_m,
                terms: model.terms.clone(),
                excluded: report.excluded.clone(),
                samples: report.samples,
                record_days: report.record_hours / 24.0,
                rmse_m: report.rmse_m,
                holdout_rmse_m: report.holdout_rmse_m,
                holdout_days: report.holdout_hours / 24.0,
                fit_end,
            },
        },
        activities,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{beaches, demo};

    fn overview() -> Overview {
        let beach = beaches::find("porto-de-galinhas").unwrap();
        build_overview(beach, &demo::weather(), &demo::marine(), demo::NOW, DataSource::Demo, None).unwrap()
    }

    #[test]
    fn overview_covers_seven_days_with_consistent_series() {
        let o = overview();
        assert_eq!(o.days.len(), 7);
        assert_eq!(o.hourly.len(), 168);
        assert_eq!(o.tide.curve.len(), (7 * 24 * 6 + 1) as usize);
        assert_eq!(o.activities.len(), Activity::ALL.len());
        for a in &o.activities {
            assert_eq!(a.hours.len(), 168);
            assert!(a.best_windows.len() <= 7);
        }
    }

    #[test]
    fn fitted_model_matches_the_invented_tide() {
        let o = overview();
        let model = &o.tide.model;
        assert!(model.rmse_m < 0.01, "rmse {}", model.rmse_m);
        assert!(model.holdout_rmse_m.unwrap() < 0.01);
        assert!((model.mean_m - demo::MEAN_LEVEL_M).abs() < 0.01);
        for &(name, _, amplitude, _) in demo::TIDE {
            let term = model.terms.iter().find(|t| t.name == name).unwrap();
            assert!((term.amplitude_m - amplitude).abs() < 0.01, "{name}: {} vs {amplitude}", term.amplitude_m);
        }
        // Predicted heights follow the invented sea level at arbitrary times, including days ahead of the record end.
        for k in 0..50 {
            let t = demo::NOW + k * 5_000;
            let predicted = o.tide.curve.iter().min_by_key(|p| (p.t - t).abs()).unwrap();
            assert!((predicted.h - demo::sea_level(predicted.t)).abs() < 0.02, "t={t}");
        }
    }

    #[test]
    fn extremes_alternate_and_come_roughly_every_six_hours() {
        let o = overview();
        let e = &o.tide.extremes;
        assert!(e.len() >= 26 && e.len() <= 30, "{} extremes in 7 days", e.len());
        for pair in e.windows(2) {
            assert_ne!(pair[0].kind, pair[1].kind);
            let gap = (pair[1].time - pair[0].time) as f64 / 3600.0;
            assert!(gap > 5.0 && gap < 7.5, "gap {gap} h");
        }
        assert!(o.now.next_high.as_ref().unwrap().time >= demo::NOW);
        assert!(o.now.next_low.as_ref().unwrap().time >= demo::NOW);
    }

    #[test]
    fn scores_respect_daylight_rain_and_tide() {
        let o = overview();
        let beach = o.activities.iter().find(|a| a.id == "beach").unwrap();
        // Local midnight hours score 0 (no daylight); the shower on day 2 lowers the afternoon.
        assert_eq!(beach.hours[0].score, Some(0));
        let dry_noon = beach.hours[12].score.unwrap();
        let rainy = beach.hours[24 + 15].score.unwrap();
        assert!(dry_noon >= 7 && rainy < dry_noon, "dry {dry_noon}, rainy {rainy}");
        // The pools score better near low water than near high water on the same day.
        let pools = o.activities.iter().find(|a| a.id == "pools").unwrap();
        let day0: Vec<_> = pools.hours.iter().take(24).filter(|h| h.score.unwrap_or(0) > 0).collect();
        let best = day0.iter().map(|h| h.score.unwrap()).max().unwrap();
        let worst = day0.iter().map(|h| h.score.unwrap()).min().unwrap();
        assert!(best >= 8 && worst <= 4, "pools best {best}, worst {worst}");
    }

    #[test]
    fn best_windows_fall_inside_their_day() {
        let o = overview();
        for a in &o.activities {
            for w in &a.best_windows {
                assert!(w.start >= w.day_start && w.end <= w.day_start + DAY + 3 * HOUR);
                assert!(w.average > 0.0 && w.average <= 10.0);
            }
        }
    }

    #[test]
    fn missing_sea_level_is_an_error_not_a_guess() {
        let beach = beaches::find("noronha").unwrap();
        let mut marine = demo::marine();
        for h in &mut marine.hours {
            h.sea_level_m = None;
        }
        let err = build_overview(beach, &demo::weather(), &marine, demo::NOW, DataSource::Demo, None).unwrap_err();
        assert!(matches!(err, AppError::NoData(_)));
    }
}
