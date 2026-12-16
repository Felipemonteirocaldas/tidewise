//! Tidewise: weather, tide and beach-activity forecasts for the Pernambuco coast.
//!
//! The Rust side does all the computing (harmonic tide model, astronomy, scoring, caching); the web frontend
//! only draws what the commands return.

mod astro;
mod beaches;
mod cache;
mod dataset;
mod demo;
mod error;
mod harmonic;
mod linalg;
mod model;
mod provider;
mod scoring;
mod service;
mod timeutil;

use cache::Cache;
use error::AppError;
use model::{DataSource, Overview};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Manager, State};

/// Fresh responses are reused for this long, then refetched; stale ones are still used when offline.
const CACHE_TTL_SECONDS: i64 = 3 * 3600;

struct AppState {
    cache: Mutex<Cache>,
    http: reqwest::Client,
}

fn unix_now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Returns `(body, age_seconds)`. Uses the cache while fresh, fetches otherwise, and falls back to an old cache
/// entry when the network fails.
async fn fetch_cached(state: &AppState, key: &str, url: &str, force: bool, offline: bool, now: i64) -> Result<(String, i64), AppError> {
    let cached = state.cache.lock().map_err(|_| AppError::Cache("cache lock poisoned".into()))?.get(key)?;
    if offline {
        // Never touches the network: only data already cached or imported from a dataset file.
        return cached
            .map(|(at, body)| (body, now - at))
            .ok_or_else(|| AppError::NoData("no offline data for this beach: import a dataset file first".into()));
    }
    if let Some((at, body)) = &cached {
        if !force && now - at < CACHE_TTL_SECONDS {
            return Ok((body.clone(), now - at));
        }
    }
    let fetched = async {
        let response = state.http.get(url).send().await?.error_for_status()?;
        response.text().await
    }
    .await;
    match fetched {
        Ok(body) => {
            state.cache.lock().map_err(|_| AppError::Cache("cache lock poisoned".into()))?.put(key, now, &body)?;
            Ok((body, 0))
        }
        Err(e) => match cached {
            Some((at, body)) => Ok((body, now - at)),
            None => Err(e.into()),
        },
    }
}

#[tauri::command]
fn list_beaches() -> Vec<beaches::Beach> {
    beaches::BEACHES.to_vec()
}

#[tauri::command]
fn import_dataset(state: State<'_, AppState>, content: String) -> Result<dataset::ImportSummary, String> {
    let cache = state.cache.lock().map_err(|_| "cache lock poisoned".to_string())?;
    dataset::import(&cache, &content).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_overview(state: State<'_, AppState>, beach_id: String, refresh: bool, demo: bool, offline: bool) -> Result<Overview, String> {
    let beach = beaches::find(&beach_id).ok_or_else(|| AppError::UnknownBeach(beach_id.clone()).to_string())?;
    if demo {
        return service::build_overview(beach, &demo::weather(), &demo::marine(), demo::NOW, DataSource::Demo, None)
            .map_err(|e| e.to_string());
    }
    let now = unix_now();
    let load = async {
        let (weather_body, weather_age) =
            fetch_cached(&state, &format!("weather:{}", beach.id), &provider::forecast_url(beach.latitude, beach.longitude), refresh, offline, now).await?;
        let (marine_body, marine_age) =
            fetch_cached(&state, &format!("marine:{}", beach.id), &provider::marine_url(beach.latitude, beach.longitude), refresh, offline, now).await?;
        let age = weather_age.max(marine_age);
        let source = if age < 60 { DataSource::Live } else { DataSource::Cache };
        service::build_overview(
            beach,
            &provider::parse_weather(&weather_body)?,
            &provider::parse_marine(&marine_body)?,
            now,
            source,
            Some(age),
        )
    };
    load.await.map_err(|e: AppError| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let cache = Cache::open(&dir.join("cache.sqlite3"))?;
            let http = reqwest::Client::builder().timeout(Duration::from_secs(20)).user_agent("tidewise/0.1").build()?;
            app.manage(AppState { cache: Mutex::new(cache), http });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![list_beaches, get_overview, import_dataset])
        .run(tauri::generate_context!())
        .expect("error while running Tidewise");
}
