const pad = (n: number) => String(n).padStart(2, '0');
const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const COMPASS = ['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'];

/** Reads the local calendar fields of a Unix time at a fixed UTC offset (the beach's own time zone). */
function fields(t: number, offsetSeconds: number) {
  const d = new Date((t + offsetSeconds) * 1000);
  return { h: d.getUTCHours(), m: d.getUTCMinutes(), wd: d.getUTCDay(), day: d.getUTCDate(), month: d.getUTCMonth() + 1 };
}

export const clock = (t: number, offset: number) => {
  const f = fields(t, offset);
  return `${pad(f.h)}:${pad(f.m)}`;
};

export const hourOfDay = (t: number, offset: number) => fields(t, offset).h;

export const dayLabel = (t: number, offset: number) => {
  const f = fields(t, offset);
  return `${WEEKDAYS[f.wd]} ${pad(f.day)}/${pad(f.month)}`;
};

export const compass = (deg: number) => COMPASS[Math.round(((deg % 360) + 360) % 360 / 45) % 8];

export function ageLabel(seconds: number): string {
  if (seconds < 90) return 'just now';
  if (seconds < 3600) return `${Math.round(seconds / 60)} min ago`;
  if (seconds < 86_400) return `${Math.round(seconds / 3600)} h ago`;
  return `${Math.round(seconds / 86_400)} d ago`;
}

export function weatherLabel(code: number): string {
  if (code === 0) return 'Clear sky';
  if (code === 1) return 'Mostly clear';
  if (code === 2) return 'Partly cloudy';
  if (code === 3) return 'Overcast';
  if (code === 45 || code === 48) return 'Fog';
  if (code >= 51 && code <= 57) return 'Drizzle';
  if (code >= 61 && code <= 67) return 'Rain';
  if (code >= 80 && code <= 82) return 'Showers';
  if (code >= 95) return 'Thunderstorm';
  return 'Variable';
}

export const meters = (m: number) => `${m >= 0 ? '+' : '−'}${Math.abs(m).toFixed(2)} m`;
export const centimeters = (m: number) => `${(m * 100).toFixed(1)} cm`;
