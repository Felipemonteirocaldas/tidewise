import { useState } from 'react';
import { clock, meters } from '../format';
import type { Overview } from '../types';

const W = 900, H = 300;
const M = { l: 46, r: 16, t: 20, b: 28 };
const DAY = 86_400;

interface Props {
  overview: Overview;
  dayIndex: number;
}

export function TideChart({ overview, dayIndex }: Props) {
  const [hover, setHover] = useState<number | null>(null);
  const day = overview.days[dayIndex];
  const offset = overview.utcOffsetSeconds;
  const t0 = day.dayStart, t1 = t0 + DAY;

  const all = overview.tide.curve;
  const lo = all.reduce((m, p) => Math.min(m, p.h), Infinity);
  const hi = all.reduce((m, p) => Math.max(m, p.h), -Infinity);
  const yMin = Math.floor(lo * 2) / 2, yMax = Math.ceil(hi * 2) / 2;

  const x = (t: number) => M.l + ((t - t0) / DAY) * (W - M.l - M.r);
  const y = (h: number) => M.t + ((yMax - h) / (yMax - yMin)) * (H - M.t - M.b);
  const points = all.filter(p => p.t >= t0 && p.t <= t1);
  const line = points.map((p, i) => `${i ? 'L' : 'M'}${x(p.t).toFixed(1)},${y(p.h).toFixed(1)}`).join('');
  const area = `${line}L${x(points[points.length - 1].t).toFixed(1)},${y(yMin)}L${x(points[0].t).toFixed(1)},${y(yMin)}Z`;

  const extremes = overview.tide.extremes.filter(e => e.time >= t0 && e.time < t1);
  const showNow = overview.now.time >= t0 && overview.now.time < t1;
  const ticks: number[] = [];
  for (let v = yMin; v <= yMax + 1e-9; v += 0.5) ticks.push(v);

  const hovered = hover === null ? null : points.reduce((best, p) => (Math.abs(p.t - hover) < Math.abs(best.t - hover) ? p : best), points[0]);

  const onMove = (e: React.MouseEvent<SVGSVGElement>) => {
    const box = e.currentTarget.getBoundingClientRect();
    const svgX = ((e.clientX - box.left) / box.width) * W;
    const t = t0 + ((svgX - M.l) / (W - M.l - M.r)) * DAY;
    setHover(Math.max(t0, Math.min(t1, t)));
  };

  return (
    <svg className="tide-chart" viewBox={`0 0 ${W} ${H}`} role="img" aria-label="Predicted tide height for the selected day"
      onMouseMove={onMove} onMouseLeave={() => setHover(null)}>
      {day.sunrise !== null && <rect className="night" x={M.l} y={M.t} width={Math.max(0, x(day.sunrise) - M.l)} height={H - M.t - M.b} />}
      {day.sunset !== null && <rect className="night" x={x(day.sunset)} y={M.t} width={Math.max(0, W - M.r - x(day.sunset))} height={H - M.t - M.b} />}

      {ticks.map(v => (
        <g key={v}>
          <line className={Math.abs(v) < 1e-9 ? 'msl' : 'grid'} x1={M.l} x2={W - M.r} y1={y(v)} y2={y(v)} />
          <text className="axis" x={M.l - 8} y={y(v) + 4} textAnchor="end">{v.toFixed(1)}</text>
        </g>
      ))}
      {[0, 3, 6, 9, 12, 15, 18, 21, 24].map(h => (
        <text key={h} className="axis" x={x(t0 + h * 3600)} y={H - 8} textAnchor="middle">{String(h % 24).padStart(2, '0')}h</text>
      ))}

      <path className="tide-area" d={area} />
      <path className="tide-line" d={line} />

      {extremes.map(e => (
        <g key={e.time}>
          <circle className={`extreme ${e.kind}`} cx={x(e.time)} cy={y(e.heightM)} r={4} />
          <text className="extreme-label" x={x(e.time)} y={y(e.heightM) + (e.kind === 'high' ? -10 : 18)} textAnchor="middle">
            {clock(e.time, offset)} · {meters(e.heightM)}
          </text>
        </g>
      ))}

      {showNow && <line className="now" x1={x(overview.now.time)} x2={x(overview.now.time)} y1={M.t} y2={H - M.b} />}
      {hovered && (
        <g>
          <line className="cursor" x1={x(hovered.t)} x2={x(hovered.t)} y1={M.t} y2={H - M.b} />
          <circle className="cursor-dot" cx={x(hovered.t)} cy={y(hovered.h)} r={4} />
          <text className="tooltip" x={W - M.r} y={M.t - 6} textAnchor="end">{clock(hovered.t, offset)} · {meters(hovered.h)}</text>
        </g>
      )}
      <text className="axis" x={M.l} y={M.t - 6}>m above mean sea level</text>
    </svg>
  );
}
