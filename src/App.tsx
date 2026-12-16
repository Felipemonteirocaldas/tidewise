import { useCallback, useEffect, useState } from 'react';
import { getOverview, listBeaches } from './api';
import { ActivityGrid } from './components/ActivityGrid';
import { ModelPanel } from './components/ModelPanel';
import { NowPanel } from './components/NowPanel';
import { TideChart } from './components/TideChart';
import { ageLabel, clock, dayLabel } from './format';
import type { Beach, Overview } from './types';

export default function App() {
  const [beaches, setBeaches] = useState<Beach[]>([]);
  const [beachId, setBeachId] = useState('boa-viagem');
  const [demo, setDemo] = useState(false);
  const [overview, setOverview] = useState<Overview | null>(null);
  const [dayIndex, setDayIndex] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listBeaches().then(setBeaches).catch(e => setError(String(e)));
  }, []);

  const load = useCallback(async (refresh: boolean) => {
    setLoading(true);
    setError(null);
    try {
      setOverview(await getOverview(beachId, refresh, demo));
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [beachId, demo]);

  useEffect(() => {
    setDayIndex(0);
    void load(false);
  }, [load]);

  const offset = overview?.utcOffsetSeconds ?? 0;
  const day = overview?.days[dayIndex];

  return (
    <div className="app">
      <aside className="sidebar">
        <h1>Tidewise</h1>
        <p className="tagline">Tides, weather and beach conditions on the Pernambuco coast</p>
        <nav aria-label="Beaches">
          {beaches.map(b => (
            <button key={b.id} className={b.id === beachId ? 'beach active' : 'beach'} onClick={() => setBeachId(b.id)}>
              <span>{b.name}</span>
              <small>{b.municipality}</small>
            </button>
          ))}
        </nav>
        <label className="demo-toggle">
          <input type="checkbox" checked={demo} onChange={e => setDemo(e.target.checked)} />
          Demo data (invented, offline)
        </label>
      </aside>

      <main>
        <header className="status-bar">
          <span className={`badge ${overview?.source ?? ''}`}>
            {overview?.source === 'demo' ? 'Demo data' : overview?.source === 'cache' ? `Cached ${ageLabel(overview.cacheAgeSeconds ?? 0)}` : overview ? 'Live' : '…'}
          </span>
          {overview && <span className="muted">Updated {clock(overview.generatedAt, offset)} local time</span>}
          <button onClick={() => load(true)} disabled={loading}>{loading ? 'Loading…' : 'Refresh'}</button>
        </header>

        {error && <div className="error" role="alert">{error}</div>}
        {!overview && !error && <div className="muted pad">Loading forecast…</div>}

        {overview && day && (
          <>
            <NowPanel overview={overview} />

            <div className="day-tabs" role="tablist">
              {overview.days.map((d, i) => (
                <button key={d.dayStart} role="tab" aria-selected={i === dayIndex} className={i === dayIndex ? 'active' : ''} onClick={() => setDayIndex(i)}>
                  {i === 0 ? 'Today' : dayLabel(d.dayStart, offset)}
                </button>
              ))}
            </div>

            <section className="panel">
              <div className="panel-head">
                <h2>Tide · {dayLabel(day.dayStart, offset)}</h2>
                <span className="muted">
                  {day.sunrise !== null && day.sunset !== null && <>Sun {clock(day.sunrise, offset)}–{clock(day.sunset, offset)} · </>}
                  {day.moon.phase} · range {day.tideRangeM.toFixed(2)} m
                </span>
              </div>
              <TideChart overview={overview} dayIndex={dayIndex} />
            </section>

            <section className="panel">
              <h2>Activities</h2>
              <ActivityGrid overview={overview} dayIndex={dayIndex} />
            </section>

            <ModelPanel overview={overview} />
          </>
        )}
      </main>
    </div>
  );
}
