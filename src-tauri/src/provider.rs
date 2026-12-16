//! Open-Meteo forecast and marine APIs: request URLs and response parsing. No network code lives here, so the
//! parsers are tested against fixed JSON.
//!
//! Open-Meteo's free tier is for non-commercial use; a commercial product needs one of its paid plans.

use crate::error::AppError;
use serde::Deserialize;

/// Days of recorded sea level requested for fitting the tide model.
pub const MARINE_PAST_DAYS: u32 = 92;
pub const FORECAST_DAYS: u32 = 7;

pub fn forecast_url(lat: f64, lon: f64) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &hourly=temperature_2m,precipitation_probability,wind_speed_10m,wind_direction_10m,uv_index,weather_code\
         &timeformat=unixtime&timezone=auto&forecast_days={FORECAST_DAYS}"
    )
}

pub fn marine_url(lat: f64, lon: f64) -> String {
    format!(
        "https://marine-api.open-meteo.com/v1/marine?latitude={lat}&longitude={lon}\
         &hourly=wave_height,wave_period,sea_surface_temperature,sea_level_height_msl\
         &timeformat=unixtime&timezone=auto&past_days={MARINE_PAST_DAYS}&forecast_days={FORECAST_DAYS}"
    )
}

#[derive(Debug, Clone)]
pub struct WeatherHour {
    pub time: i64,
    pub temperature_c: f64,
    pub precipitation_probability: f64,
    pub wind_speed_kmh: f64,
    pub wind_direction_deg: f64,
    pub uv_index: f64,
    pub weather_code: i32,
}

#[derive(Debug, Clone)]
pub struct WeatherData {
    pub utc_offset_s: i32,
    pub hours: Vec<WeatherHour>,
}

#[derive(Debug, Clone)]
pub struct MarineHour {
    pub time: i64,
    pub wave_height_m: Option<f64>,
    pub wave_period_s: Option<f64>,
    pub sea_surface_temp_c: Option<f64>,
    pub sea_level_m: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct MarineData {
    pub hours: Vec<MarineHour>,
}

#[derive(Deserialize)]
struct ForecastResponse {
    utc_offset_seconds: i32,
    hourly: ForecastHourly,
}

#[derive(Deserialize)]
struct ForecastHourly {
    time: Vec<i64>,
    #[serde(default)]
    temperature_2m: Vec<Option<f64>>,
    #[serde(default)]
    precipitation_probability: Vec<Option<f64>>,
    #[serde(default)]
    wind_speed_10m: Vec<Option<f64>>,
    #[serde(default)]
    wind_direction_10m: Vec<Option<f64>>,
    #[serde(default)]
    uv_index: Vec<Option<f64>>,
    #[serde(default)]
    weather_code: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct MarineResponse {
    hourly: MarineHourly,
}

#[derive(Deserialize)]
struct MarineHourly {
    time: Vec<i64>,
    #[serde(default)]
    wave_height: Vec<Option<f64>>,
    #[serde(default)]
    wave_period: Vec<Option<f64>>,
    #[serde(default)]
    sea_surface_temperature: Vec<Option<f64>>,
    #[serde(default)]
    sea_level_height_msl: Vec<Option<f64>>,
}

fn at(series: &[Option<f64>], i: usize) -> Option<f64> {
    series.get(i).copied().flatten()
}

/// Hours without temperature, rain probability or wind speed are dropped rather than filled with zeros.
pub fn parse_weather(body: &str) -> Result<WeatherData, AppError> {
    let r: ForecastResponse = serde_json::from_str(body)?;
    let h = &r.hourly;
    let hours: Vec<WeatherHour> = h
        .time
        .iter()
        .enumerate()
        .filter_map(|(i, &time)| {
            Some(WeatherHour {
                time,
                temperature_c: at(&h.temperature_2m, i)?,
                precipitation_probability: at(&h.precipitation_probability, i)?,
                wind_speed_kmh: at(&h.wind_speed_10m, i)?,
                wind_direction_deg: at(&h.wind_direction_10m, i).unwrap_or(0.0),
                uv_index: at(&h.uv_index, i).unwrap_or(0.0),
                weather_code: at(&h.weather_code, i).unwrap_or(0.0) as i32,
            })
        })
        .collect();
    if hours.is_empty() {
        return Err(AppError::NoData("the forecast response contained no usable hours".into()));
    }
    Ok(WeatherData { utc_offset_s: r.utc_offset_seconds, hours })
}

pub fn parse_marine(body: &str) -> Result<MarineData, AppError> {
    let r: MarineResponse = serde_json::from_str(body)?;
    let h = &r.hourly;
    let hours = h
        .time
        .iter()
        .enumerate()
        .map(|(i, &time)| MarineHour {
            time,
            wave_height_m: at(&h.wave_height, i),
            wave_period_s: at(&h.wave_period, i),
            sea_surface_temp_c: at(&h.sea_surface_temperature, i),
            sea_level_m: at(&h.sea_level_height_msl, i),
        })
        .collect();
    Ok(MarineData { hours })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_carry_coordinates_and_unix_time() {
        let url = forecast_url(-8.125, -34.892);
        assert!(url.contains("latitude=-8.125") && url.contains("longitude=-34.892") && url.contains("timeformat=unixtime"));
        let marine = marine_url(-8.5, -35.0);
        assert!(marine.contains("past_days=92") && marine.contains("sea_level_height_msl"));
    }

    #[test]
    fn weather_hours_with_gaps_are_dropped_not_zero_filled() {
        let body = r#"{"utc_offset_seconds":-10800,"hourly":{
            "time":[1000,4600,8200],
            "temperature_2m":[27.5,null,28.1],
            "precipitation_probability":[10,20,30],
            "wind_speed_10m":[11.0,12.0,13.0],
            "wind_direction_10m":[90,95,100],
            "uv_index":[0,1.5,3.0],
            "weather_code":[1,2,80]}}"#;
        let data = parse_weather(body).unwrap();
        assert_eq!(data.utc_offset_s, -10_800);
        assert_eq!(data.hours.len(), 2);
        assert_eq!(data.hours[1].time, 8200);
        assert_eq!(data.hours[1].weather_code, 80);
        assert_eq!(parse_marine(r#"{"hourly":{"time":[]}}"#).unwrap().hours.len(), 0);
        assert!((data.hours[1].precipitation_probability - 30.0).abs() < 1e-12);
    }

    #[test]
    fn marine_nulls_stay_missing() {
        let body = r#"{"utc_offset_seconds":-10800,"hourly":{
            "time":[1000,4600],
            "wave_height":[1.2,null],
            "wave_period":[8.5,9.0],
            "sea_surface_temperature":[27.0,27.1],
            "sea_level_height_msl":[0.31,null]}}"#;
        let data = parse_marine(body).unwrap();
        assert_eq!(data.hours[0].sea_level_m, Some(0.31));
        assert_eq!(data.hours[1].sea_level_m, None);
        assert_eq!(data.hours[1].wave_height_m, None);
    }

    #[test]
    fn missing_variables_and_bad_json_are_errors_or_empty() {
        let body = r#"{"utc_offset_seconds":0,"hourly":{"time":[1,2]}}"#;
        assert!(matches!(parse_weather(body), Err(AppError::NoData(_))));
        assert!(parse_marine(body).unwrap().hours.iter().all(|h| h.sea_level_m.is_none()));
        assert!(matches!(parse_weather("not json"), Err(AppError::Parse(_))));
    }
}
