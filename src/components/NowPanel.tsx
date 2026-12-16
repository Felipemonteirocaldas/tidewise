import { centimeters, clock, compass, meters, weatherLabel } from '../format';
import type { Overview } from '../types';

const TREND = { rising: 'Rising', falling: 'Falling', slack: 'Slack' } as const;

export function NowPanel({ overview }: { overview: Overview }) {
  const n = overview.now;
  const offset = overview.utcOffsetSeconds;
  const stat = (label: string, value: string, hint?: string) => (
    <div className="stat">
      <span className="stat-label">{label}</span>
      <span className="stat-value">{value}</span>
      {hint && <span className="stat-hint">{hint}</span>}
    </div>
  );
  return (
    <section className="panel now">
      <div className="now-main">
        <span className="temp">{Math.round(n.temperatureC)}°</span>
        <div>
          <div className="now-title">{weatherLabel(n.weatherCode)}</div>
          <div className="muted">{overview.beach.name} · {overview.beach.municipality}</div>
        </div>
      </div>
      <div className="stats">
        {stat('Tide now', meters(n.tideHeightM), `${TREND[n.tideTrend]} · ${centimeters(Math.abs(n.tideRateMPerHour))}/h`)}
        {stat('Next high', n.nextHigh ? clock(n.nextHigh.time, offset) : '–', n.nextHigh ? meters(n.nextHigh.heightM) : undefined)}
        {stat('Next low', n.nextLow ? clock(n.nextLow.time, offset) : '–', n.nextLow ? meters(n.nextLow.heightM) : undefined)}
        {stat('Wind', `${Math.round(n.windSpeedKmh)} km/h`, compass(n.windDirectionDeg))}
        {stat('Waves', n.waveHeightM === null ? '–' : `${n.waveHeightM.toFixed(1)} m`, n.wavePeriodS === null ? undefined : `${n.wavePeriodS.toFixed(0)} s period`)}
        {stat('Sea temp.', n.seaSurfaceTempC === null ? '–' : `${n.seaSurfaceTempC.toFixed(1)}°C`)}
        {stat('UV index', n.uvIndex.toFixed(1))}
        {stat('Moon', n.moon.phase, `${Math.round(n.moon.illumination * 100)}% lit`)}
      </div>
    </section>
  );
}
