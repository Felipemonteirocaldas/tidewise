import { centimeters } from '../format';
import type { Overview } from '../types';

export function ModelPanel({ overview }: { overview: Overview }) {
  const m = overview.tide.model;
  const maxAmp = Math.max(...m.terms.map(t => t.amplitudeM));
  return (
    <section className="panel model">
      <h2>How this tide is computed</h2>
      <p>
        A harmonic model is fitted to {m.samples.toLocaleString('en-US')} hourly sea-level samples ({m.recordDays.toFixed(0)} days)
        from the Open-Meteo marine model, then extended offline over the forecast. Residual error on the fitted record is{' '}
        {centimeters(m.rmseM)} RMS
        {m.holdoutRmseM !== null && <>; predicting the last {m.holdoutDays.toFixed(0)} days from the rest gave {centimeters(m.holdoutRmseM)} RMS</>}.
      </p>
      <table>
        <thead>
          <tr><th>Constituent</th><th>Speed (°/h)</th><th>Amplitude</th><th>Phase</th><th /></tr>
        </thead>
        <tbody>
          {m.terms.map(t => (
            <tr key={t.name}>
              <td>{t.name}</td>
              <td>{t.speedDegPerHour.toFixed(4)}</td>
              <td>{centimeters(t.amplitudeM)}</td>
              <td>{t.phaseDeg.toFixed(0)}°</td>
              <td className="bar-cell"><span className="bar" style={{ width: `${(t.amplitudeM / maxAmp) * 100}%` }} /></td>
            </tr>
          ))}
        </tbody>
      </table>
      {m.excluded.length > 0 && (
        <details>
          <summary>{m.excluded.length} constituents folded into neighbours</summary>
          <ul>{m.excluded.map(e => <li key={e.name}><strong>{e.name}</strong>: {e.reason}</li>)}</ul>
        </details>
      )}
      <p className="disclaimer">
        Not for navigation. Heights are relative to modelled mean sea level, not to the chart datum used in the Brazilian Navy
        (DHN) tide tables, and the grid cell can sit 5–15 km offshore. Always check the official tables before going to sea.
      </p>
    </section>
  );
}
