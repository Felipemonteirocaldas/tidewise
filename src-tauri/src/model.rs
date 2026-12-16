//! Types sent to the frontend. All times are Unix seconds; the frontend formats them with `utc_offset_seconds`.

use crate::astro::MoonInfo;
use crate::beaches::Beach;
use crate::harmonic::{Excluded, Extreme, Term};
use crate::scoring::TideTrend;
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DataSource {
    Live,
    Cache,
    Demo,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyPoint {
    pub time: i64,
    pub temperature_c: f64,
    pub precipitation_probability: f64,
    pub wind_speed_kmh: f64,
    pub wind_direction_deg: f64,
    pub uv_index: f64,
    pub weather_code: i32,
    pub wave_height_m: Option<f64>,
    pub wave_period_s: Option<f64>,
    pub sea_surface_temp_c: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NowSummary {
    pub time: i64,
    pub temperature_c: f64,
    pub wind_speed_kmh: f64,
    pub wind_direction_deg: f64,
    pub uv_index: f64,
    pub weather_code: i32,
    pub wave_height_m: Option<f64>,
    pub wave_period_s: Option<f64>,
    pub sea_surface_temp_c: Option<f64>,
    pub tide_height_m: f64,
    pub tide_rate_m_per_hour: f64,
    pub tide_trend: TideTrend,
    pub next_high: Option<Extreme>,
    pub next_low: Option<Extreme>,
    pub moon: MoonInfo,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayInfo {
    pub day_start: i64,
    pub sunrise: Option<i64>,
    pub sunset: Option<i64>,
    pub moon: MoonInfo,
    pub tide_range_m: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TidePoint {
    pub t: i64,
    pub h: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelSummary {
    pub mean_m: f64,
    pub terms: Vec<Term>,
    pub excluded: Vec<Excluded>,
    pub samples: usize,
    pub record_days: f64,
    pub rmse_m: f64,
    pub holdout_rmse_m: Option<f64>,
    pub holdout_days: f64,
    /// Unix time of the last sea-level sample used for the fit.
    pub fit_end: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TideReport {
    pub curve: Vec<TidePoint>,
    pub extremes: Vec<Extreme>,
    pub model: ModelSummary,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HourScore {
    pub time: i64,
    pub score: Option<u8>,
    pub reasons: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BestWindow {
    pub day_start: i64,
    pub start: i64,
    pub end: i64,
    pub average: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityForecast {
    pub id: &'static str,
    pub label: &'static str,
    pub hours: Vec<HourScore>,
    pub best_windows: Vec<BestWindow>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub beach: Beach,
    pub generated_at: i64,
    pub source: DataSource,
    pub cache_age_seconds: Option<i64>,
    pub utc_offset_seconds: i32,
    pub now: NowSummary,
    pub days: Vec<DayInfo>,
    pub hourly: Vec<HourlyPoint>,
    pub tide: TideReport,
    pub activities: Vec<ActivityForecast>,
}
