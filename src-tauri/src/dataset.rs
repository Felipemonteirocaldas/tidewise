//! Offline dataset files: raw Open-Meteo responses for one or more beaches, exported on a machine with internet
//! (see `scripts/export-dataset.mjs`) and imported on a machine without. Imported data goes into the same cache the
//! live path uses, so everything downstream is unchanged.
//!
//! File format (version 1):
//! `{ "version": 1, "exportedAt": <unix s>, "datasets": [ { "beachId": "...", "weather": {..}, "marine": {..} } ] }`

use crate::beaches;
use crate::cache::Cache;
use crate::error::AppError;
use crate::provider::{parse_marine, parse_weather};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DatasetFile {
    version: u32,
    exported_at: i64,
    datasets: Vec<BeachDataset>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BeachDataset {
    beach_id: String,
    weather: serde_json::Value,
    marine: serde_json::Value,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub imported: Vec<String>,
    pub exported_at: i64,
}

pub fn cache_keys(beach_id: &str) -> (String, String) {
    (format!("weather:{beach_id}"), format!("marine:{beach_id}"))
}

/// Validates the whole file first and writes nothing unless every beach in it is usable.
pub fn import(cache: &Cache, content: &str) -> Result<ImportSummary, AppError> {
    let file: DatasetFile = serde_json::from_str(content)?;
    if file.version != 1 {
        return Err(AppError::Parse(format!("unsupported dataset version {}", file.version)));
    }
    if file.datasets.is_empty() {
        return Err(AppError::NoData("the dataset file contains no beaches".into()));
    }
    let mut ready = Vec::new();
    for d in &file.datasets {
        let beach = beaches::find(&d.beach_id).ok_or_else(|| AppError::UnknownBeach(d.beach_id.clone()))?;
        let (weather, marine) = (d.weather.to_string(), d.marine.to_string());
        parse_weather(&weather).map_err(|e| AppError::Parse(format!("{}: {e}", beach.name)))?;
        let sea = parse_marine(&marine)?;
        if sea.hours.iter().filter(|h| h.sea_level_m.is_some()).count() < 48 {
            return Err(AppError::NoData(format!("{}: fewer than 48 hours of sea level", beach.name)));
        }
        ready.push((beach.id, weather, marine));
    }
    for (id, weather, marine) in &ready {
        let (wk, mk) = cache_keys(id);
        cache.put(&wk, file.exported_at, weather)?;
        cache.put(&mk, file.exported_at, marine)?;
    }
    Ok(ImportSummary { imported: ready.iter().map(|r| r.0.to_string()).collect(), exported_at: file.exported_at })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::Cache;

    fn marine_json(hours: usize) -> String {
        let times: Vec<String> = (0..hours).map(|i| (i * 3600).to_string()).collect();
        let levels: Vec<String> = (0..hours).map(|i| format!("{:.3}", (i as f64 / 2.0).sin())).collect();
        format!(r#"{{"utc_offset_seconds":-10800,"hourly":{{"time":[{}],"sea_level_height_msl":[{}]}}}}"#, times.join(","), levels.join(","))
    }

    const WEATHER: &str = r#"{"utc_offset_seconds":-10800,"hourly":{"time":[0,3600],"temperature_2m":[27,28],"precipitation_probability":[0,0],"wind_speed_10m":[10,11]}}"#;

    fn file(beach: &str, marine_hours: usize) -> String {
        format!(
            r#"{{"version":1,"exportedAt":1700000000,"datasets":[{{"beachId":"{beach}","weather":{WEATHER},"marine":{}}}]}}"#,
            marine_json(marine_hours)
        )
    }

    fn cache() -> Cache {
        Cache::open(std::path::Path::new(":memory:")).unwrap()
    }

    #[test]
    fn valid_file_lands_in_the_cache_under_the_live_keys() {
        let c = cache();
        let summary = import(&c, &file("boa-viagem", 100)).unwrap();
        assert_eq!(summary, ImportSummary { imported: vec!["boa-viagem".into()], exported_at: 1_700_000_000 });
        let (wk, mk) = cache_keys("boa-viagem");
        assert_eq!(c.get(&wk).unwrap().unwrap().0, 1_700_000_000);
        assert!(c.get(&mk).unwrap().is_some());
    }

    #[test]
    fn bad_files_are_rejected_and_write_nothing() {
        let c = cache();
        for bad in [file("nowhere", 100), file("boa-viagem", 10), "not json".to_string(), r#"{"version":2,"exportedAt":0,"datasets":[]}"#.to_string(), r#"{"version":1,"exportedAt":0,"datasets":[]}"#.to_string()] {
            assert!(import(&c, &bad).is_err());
        }
        assert!(c.get(&cache_keys("boa-viagem").0).unwrap().is_none());
    }
}
