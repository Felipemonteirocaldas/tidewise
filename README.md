# Tidewise

A desktop app for tide, weather and beach-activity forecasts on the coast of Pernambuco, Brazil. Rust does the computing; a React/TypeScript frontend draws the results; Tauri 2 ties them together.

## What it does

- **Tide model.** Fits a harmonic model (12 constituents such as M2, S2, K1, O1) by least squares (Householder QR) to about 92 days of hourly sea level, then predicts the next 7 days offline. Constituents closer than the Rayleigh limit `360 / record_hours` are folded into their neighbours, and the app reports the fit error and a hold-out error (predicting the last 7 days from the rest).
- **Astronomy.** Sunrise, sunset and moon phase are computed locally.
- **Activities.** Hourly 0–10 scores and the best 3-hour window per day for beach, surfing, fishing, seaside walk, reef natural pools (best near low tide) and jangada trips. These are rules of thumb defined in `src-tauri/src/scoring.rs`, not a safety criterion.
- **Offline.** Responses are cached in SQLite; stale data is used when the network is down. A demo mode uses invented data.
- 13 beaches from Itamaracá to Tamandaré, plus Fernando de Noronha.

## Running without internet

On a machine with internet, export the data to a file:

```bash
node scripts/export-dataset.mjs                 # all beaches -> tidewise-dataset.json
node scripts/export-dataset.mjs boa-viagem      # or only some beach ids
```

Copy the file to the offline machine, then in the app click **Import dataset file…** and tick **Offline (no network)**. The app then never touches the network. The forecast covers 7 days from the export date, so re-export when it runs out; the tide model needs only the 92 days of sea level and keeps predicting beyond that.

The offline machine also needs the app built beforehand (`npm run tauri build`, copy the installer) and the WebView2 runtime. Build dependencies (npm and Cargo) cannot be downloaded there: build on a connected machine or vendor them first.

## Data and limits

Weather and sea data come from [Open-Meteo](https://open-meteo.com) (forecast and marine APIs, no key). Its free tier is for **non-commercial** use; commercial use needs a paid plan.

The tide is a statistical model of a ~9 km model grid cell, with heights relative to modelled mean sea level. It is **not** the Brazilian Navy (DHN) tide table and must not be used for navigation. There is no nodal correction, so the model is meant for weeks around the fitted record, not decades. Beach coordinates are approximate.

## Develop

Requirements: Node 20+, Rust stable, and on Windows the Visual Studio C++ Build Tools and WebView2.

```bash
npm install
npm run tauri dev      # run the app
npm run test:rust      # Rust unit tests
npm run build          # type-check and build the frontend
npm run tauri build    # installer
```

## Layout

```
src-tauri/src/
  harmonic.rs   least-squares tide fit, prediction, high/low water
  linalg.rs     Householder QR solver
  astro.rs      sunrise/sunset, moon phase
  scoring.rs    activity rules and best windows
  provider.rs   Open-Meteo URLs and parsers
  service.rs    builds the overview from raw data
  cache.rs      SQLite cache
  demo.rs       invented data
src/            React frontend
```

## Status and open work

This is a working first version, not a finished product. Known gaps:

- The app has been unit-tested in Rust and type-checked in the frontend, but not run end to end against the live APIs in the desktop window.
- No frontend tests, no error-boundary or empty states beyond a plain message.
- Tide model: no nodal corrections; no comparison against a reference station; heights are not in chart datum.
- Beaches: approximate coordinates, fixed list (no search, favourites or user-added places).
- Scoring: thresholds are untuned heuristics with no validation against observations.
- Missing: unit settings (°C/°F, m/ft), light theme, notifications, export, installer signing and auto-update.

## License

MIT. See [LICENSE](LICENSE).
