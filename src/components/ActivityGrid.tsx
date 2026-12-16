import { clock, dayLabel, hourOfDay } from '../format';
import type { Overview } from '../types';

interface Props {
  overview: Overview;
  dayIndex: number;
}

const DAY = 86_400;

function tone(score: number | null) {
  if (score === null) return 'na';
  if (score === 0) return 'zero';
  if (score >= 8) return 'great';
  if (score >= 6) return 'good';
  if (score >= 4) return 'fair';
  return 'poor';
}

export function ActivityGrid({ overview, dayIndex }: Props) {
  const offset = overview.utcOffsetSeconds;
  const day = overview.days[dayIndex];
  const hours = Array.from({ length: 24 }, (_, h) => h);

  return (
    <div className="activity-grid">
      <div className="grid-head">
        <span />
        {hours.map(h => (
          <span key={h} className="hour-tick">{h % 3 === 0 ? String(h).padStart(2, '0') : ''}</span>
        ))}
        <span className="best-head">Best 3 h</span>
      </div>
      {overview.activities.map(a => {
        const row = a.hours.filter(s => s.time >= day.dayStart && s.time < day.dayStart + DAY);
        const best = a.bestWindows.find(w => w.dayStart === day.dayStart);
        return (
          <div key={a.id} className="grid-row">
            <span className="activity-name">{a.label}</span>
            {hours.map(h => {
              const cell = row.find(s => hourOfDay(s.time, offset) === h);
              const score = cell?.score ?? null;
              const why = cell?.reasons.length ? cell.reasons.join(', ') : 'no limiting factor';
              return (
                <span key={h} className={`cell ${tone(score)}`} title={`${a.label}, ${String(h).padStart(2, '0')}:00 · ${score ?? 'n/a'}/10 · ${why}`}>
                  {score ?? '–'}
                </span>
              );
            })}
            <span className="best">
              {best ? `${clock(best.start, offset)}–${clock(best.end, offset)} · ${best.average.toFixed(1)}` : 'n/a'}
            </span>
          </div>
        );
      })}
      <p className="legend">
        Scores run 0–10 per hour and come from simple rules of thumb (rain, wind, UV, waves, tide). {dayLabel(day.dayStart, offset)} shown.
        They are not a safety assessment: check local conditions and official warnings before going out.
      </p>
    </div>
  );
}
