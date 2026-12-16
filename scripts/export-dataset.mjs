// Exports Open-Meteo data for offline use. Run on a machine WITH internet, then import the file in Tidewise.
//
//   node scripts/export-dataset.mjs                      all beaches -> tidewise-dataset.json
//   node scripts/export-dataset.mjs boa-viagem carmo     only these beach ids
//   node scripts/export-dataset.mjs --out my-file.json
//
// The request URLs mirror src-tauri/src/provider.rs; keep them in sync. Open-Meteo's free tier is non-commercial.
import { readFileSync, writeFileSync } from 'node:fs';

const args = process.argv.slice(2);
const outIndex = args.indexOf('--out');
const out = outIndex >= 0 ? args.splice(outIndex, 2)[1] : 'tidewise-dataset.json';

const source = readFileSync(new URL('../src-tauri/src/beaches.rs', import.meta.url), 'utf8');
const beaches = [...source.matchAll(/beach\("([^"]+)",\s*"[^"]+",\s*"[^"]+",\s*(-?[\d.]+),\s*(-?[\d.]+)\)/g)].map(m => ({
  id: m[1], lat: Number(m[2]), lon: Number(m[3]),
}));
const wanted = args.length ? beaches.filter(b => args.includes(b.id)) : beaches;
if (!wanted.length) throw new Error(`no matching beaches; known ids: ${beaches.map(b => b.id).join(', ')}`);

const weatherUrl = (lat, lon) =>
  `https://api.open-meteo.com/v1/forecast?latitude=${lat}&longitude=${lon}` +
  '&hourly=temperature_2m,precipitation_probability,wind_speed_10m,wind_direction_10m,uv_index,weather_code' +
  '&timeformat=unixtime&timezone=auto&forecast_days=7';
const marineUrl = (lat, lon) =>
  `https://marine-api.open-meteo.com/v1/marine?latitude=${lat}&longitude=${lon}` +
  '&hourly=wave_height,wave_period,sea_surface_temperature,sea_level_height_msl' +
  '&timeformat=unixtime&timezone=auto&past_days=92&forecast_days=7';

const get = async url => {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${r.status} ${r.statusText} for ${url}`);
  return r.json();
};

const datasets = [];
for (const b of wanted) {
  process.stdout.write(`${b.id} ... `);
  datasets.push({ beachId: b.id, weather: await get(weatherUrl(b.lat, b.lon)), marine: await get(marineUrl(b.lat, b.lon)) });
  console.log('ok');
}
writeFileSync(out, JSON.stringify({ version: 1, exportedAt: Math.floor(Date.now() / 1000), datasets }));
console.log(`wrote ${out} (${datasets.length} beaches). Forecasts cover 7 days from today: re-export when they run out.`);
