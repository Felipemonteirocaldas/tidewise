// Mirrors the camelCase JSON returned by the Rust commands (src-tauri/src/model.rs).

export type Source = 'live' | 'cache' | 'demo';
export type TideTrend = 'rising' | 'falling' | 'slack';

export interface Beach {
  id: string;
  name: string;
  municipality: string;
  latitude: number;
  longitude: number;
}

export interface Extreme {
  time: number;
  heightM: number;
  kind: 'high' | 'low';
}

export interface MoonInfo {
  cycle: number;
  illumination: number;
  ageDays: number;
  phase: string;
}

export interface Term {
  name: string;
  speedDegPerHour: number;
  amplitudeM: number;
  phaseDeg: number;
}

export interface Excluded {
  name: string;
  reason: string;
}

export interface NowSummary {
  time: number;
  temperatureC: number;
  windSpeedKmh: number;
  windDirectionDeg: number;
  uvIndex: number;
  weatherCode: number;
  waveHeightM: number | null;
  wavePeriodS: number | null;
  seaSurfaceTempC: number | null;
  tideHeightM: number;
  tideRateMPerHour: number;
  tideTrend: TideTrend;
  nextHigh: Extreme | null;
  nextLow: Extreme | null;
  moon: MoonInfo;
}

export interface DayInfo {
  dayStart: number;
  sunrise: number | null;
  sunset: number | null;
  moon: MoonInfo;
  tideRangeM: number;
}

export interface TidePoint {
  t: number;
  h: number;
}

export interface ModelSummary {
  meanM: number;
  terms: Term[];
  excluded: Excluded[];
  samples: number;
  recordDays: number;
  rmseM: number;
  holdoutRmseM: number | null;
  holdoutDays: number;
  fitEnd: number;
}

export interface HourScore {
  time: number;
  score: number | null;
  reasons: string[];
}

export interface BestWindow {
  dayStart: number;
  start: number;
  end: number;
  average: number;
}

export interface ActivityForecast {
  id: string;
  label: string;
  hours: HourScore[];
  bestWindows: BestWindow[];
}

export interface Overview {
  beach: Beach;
  generatedAt: number;
  source: Source;
  cacheAgeSeconds: number | null;
  utcOffsetSeconds: number;
  now: NowSummary;
  days: DayInfo[];
  hourly: unknown[];
  tide: { curve: TidePoint[]; extremes: Extreme[]; model: ModelSummary };
  activities: ActivityForecast[];
}
