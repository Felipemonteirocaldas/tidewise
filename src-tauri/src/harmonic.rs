//! Harmonic analysis and prediction of ocean tides.
//!
//! A tide is modelled as a mean level plus a sum of cosines at known astronomical frequencies:
//! `h(t) = Z0 + sum_k A_k cos(w_k (t - t0) - g_k)`. The amplitudes `A_k` and phases `g_k` are fitted to an
//! hourly sea-level record by linear least squares, and the fitted model can then be evaluated at any time.
//!
//! Which constituents can be fitted depends on the record length: two frequencies closer than `360 / T`
//! degrees per hour (the Rayleigh criterion) cannot be told apart in a record of `T` hours. The fit therefore
//! keeps only constituents that are resolvable, in priority order, and folds the rest into their neighbours.
//!
//! Limits: no nodal (18.6-year) corrections and no astronomical arguments. Phases are relative to the middle of
//! the fitted record, so the model is valid for weeks to a few months around that record, not for decades.

use crate::linalg::{least_squares, LinAlgError};
use serde::Serialize;
use std::f64::consts::PI;

pub struct Constituent {
    pub name: &'static str,
    /// Angular speed in degrees per hour.
    pub speed: f64,
}

/// Candidate constituents in priority order (largest expected influence first).
pub const CATALOG: &[Constituent] = &[
    Constituent { name: "M2", speed: 28.984_104_2 },
    Constituent { name: "S2", speed: 30.000_000_0 },
    Constituent { name: "N2", speed: 28.439_729_5 },
    Constituent { name: "K1", speed: 15.041_068_6 },
    Constituent { name: "O1", speed: 13.943_035_6 },
    Constituent { name: "Q1", speed: 13.398_660_9 },
    Constituent { name: "L2", speed: 29.528_478_9 },
    Constituent { name: "2N2", speed: 27.895_354_8 },
    Constituent { name: "M4", speed: 57.968_208_4 },
    Constituent { name: "MS4", speed: 58.984_104_2 },
    Constituent { name: "MN4", speed: 57.423_833_7 },
    Constituent { name: "M6", speed: 86.952_312_7 },
    Constituent { name: "K2", speed: 30.082_137_3 },
    Constituent { name: "P1", speed: 14.958_931_4 },
    Constituent { name: "T2", speed: 29.958_933_3 },
    Constituent { name: "NU2", speed: 28.512_583_1 },
    Constituent { name: "MU2", speed: 27.968_208_4 },
];

const MIN_SAMPLES: usize = 48;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Term {
    pub name: &'static str,
    pub speed_deg_per_hour: f64,
    pub amplitude_m: f64,
    /// Phase lag in degrees, relative to the model epoch, in [0, 360).
    pub phase_deg: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Excluded {
    pub name: &'static str,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ExtremeKind {
    High,
    Low,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Extreme {
    pub time: i64,
    pub height_m: f64,
    pub kind: ExtremeKind,
}

#[derive(Debug, Clone)]
pub struct TideModel {
    /// Unix seconds that phases are relative to (the middle of the fitted record).
    pub epoch: i64,
    pub mean_m: f64,
    pub terms: Vec<Term>,
}

impl TideModel {
    fn height_at(&self, hours: f64) -> f64 {
        self.mean_m
            + self
                .terms
                .iter()
                .map(|k| k.amplitude_m * (k.speed_deg_per_hour.to_radians() * hours - k.phase_deg.to_radians()).cos())
                .sum::<f64>()
    }

    /// Time derivative in metres per hour.
    fn rate_at(&self, hours: f64) -> f64 {
        -self
            .terms
            .iter()
            .map(|k| {
                let w = k.speed_deg_per_hour.to_radians();
                k.amplitude_m * w * (w * hours - k.phase_deg.to_radians()).sin()
            })
            .sum::<f64>()
    }

    fn hours(&self, t: i64) -> f64 {
        (t - self.epoch) as f64 / 3600.0
    }

    /// Height in metres above mean sea level at Unix time `t`.
    pub fn height(&self, t: i64) -> f64 {
        self.height_at(self.hours(t))
    }

    /// Rate of change in metres per hour at Unix time `t` (positive while the tide rises).
    pub fn rate(&self, t: i64) -> f64 {
        self.rate_at(self.hours(t))
    }

    /// High and low waters in `[from, to]`, found as roots of the analytic derivative and refined to about a second.
    pub fn extremes(&self, from: i64, to: i64) -> Vec<Extreme> {
        const STEP: i64 = 300;
        let mut found = Vec::new();
        let mut t0 = from;
        let mut r0 = self.rate(t0);
        while t0 < to {
            let t1 = (t0 + STEP).min(to);
            let r1 = self.rate(t1);
            let kind = if r0 > 0.0 && r1 <= 0.0 {
                Some(ExtremeKind::High)
            } else if r0 < 0.0 && r1 >= 0.0 {
                Some(ExtremeKind::Low)
            } else {
                None
            };
            if let Some(kind) = kind {
                let (mut lo, mut hi) = (self.hours(t0), self.hours(t1));
                for _ in 0..40 {
                    let mid = 0.5 * (lo + hi);
                    if (self.rate_at(mid) > 0.0) == (self.rate_at(lo) > 0.0) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let root = 0.5 * (lo + hi);
                found.push(Extreme {
                    time: self.epoch + (root * 3600.0).round() as i64,
                    height_m: self.height_at(root),
                    kind,
                });
            }
            t0 = t1;
            r0 = r1;
        }
        found
    }
}

#[derive(Debug)]
pub enum FitError {
    TooFewSamples(usize),
    Numerical(LinAlgError),
}

impl std::fmt::Display for FitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FitError::TooFewSamples(n) => write!(f, "only {n} sea-level samples, need at least {MIN_SAMPLES}"),
            FitError::Numerical(e) => write!(f, "least-squares fit failed: {e}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FitReport {
    pub model: TideModel,
    pub samples: usize,
    pub record_hours: f64,
    /// Root-mean-square residual over the whole record, in metres.
    pub rmse_m: f64,
    /// Error of a model fitted without the last `holdout_hours`, measured on those hours.
    pub holdout_rmse_m: Option<f64>,
    pub holdout_hours: f64,
    pub excluded: Vec<Excluded>,
}

/// Keeps the constituents that a record of `record_hours` can resolve, in priority order.
pub fn select_constituents(record_hours: f64) -> (Vec<&'static Constituent>, Vec<Excluded>) {
    let rayleigh = 360.0 / record_hours.max(1.0);
    let mut chosen: Vec<&'static Constituent> = Vec::new();
    let mut excluded = Vec::new();
    for c in CATALOG {
        match chosen.iter().find(|k| (k.speed - c.speed).abs() < rayleigh) {
            Some(near) => excluded.push(Excluded {
                name: c.name,
                reason: format!(
                    "unresolved from {} in a {:.0}-day record ({:.3} < {:.3} deg/h); folded into {}",
                    near.name,
                    record_hours / 24.0,
                    (near.speed - c.speed).abs(),
                    rayleigh,
                    near.name
                ),
            }),
            None => chosen.push(c),
        }
    }
    (chosen, excluded)
}

fn fit_terms(samples: &[(i64, f64)], epoch: i64, record_hours: f64) -> Result<(TideModel, Vec<Excluded>), FitError> {
    let (mut chosen, mut excluded) = select_constituents(record_hours);
    // Keep at least four samples per unknown.
    while !chosen.is_empty() && 1 + 2 * chosen.len() > samples.len() / 4 {
        let dropped = chosen.pop().expect("non-empty");
        excluded.push(Excluded { name: dropped.name, reason: "not enough samples to fit it".into() });
    }
    let (m, n) = (samples.len(), 1 + 2 * chosen.len());
    let mut a = vec![0.0; m * n];
    let mut b = Vec::with_capacity(m);
    for (i, &(t, h)) in samples.iter().enumerate() {
        let x = (t - epoch) as f64 / 3600.0;
        a[i * n] = 1.0;
        for (k, c) in chosen.iter().enumerate() {
            let w = c.speed.to_radians() * x;
            a[i * n + 1 + 2 * k] = w.cos();
            a[i * n + 2 + 2 * k] = w.sin();
        }
        b.push(h);
    }
    let x = least_squares(a, m, n, b).map_err(FitError::Numerical)?;
    let terms = chosen
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let (cos_part, sin_part) = (x[1 + 2 * k], x[2 + 2 * k]);
            Term {
                name: c.name,
                speed_deg_per_hour: c.speed,
                amplitude_m: cos_part.hypot(sin_part),
                phase_deg: sin_part.atan2(cos_part).rem_euclid(2.0 * PI).to_degrees(),
            }
        })
        .collect();
    Ok((TideModel { epoch, mean_m: x[0], terms }, excluded))
}

fn rmse(model: &TideModel, samples: &[(i64, f64)]) -> f64 {
    let sum: f64 = samples.iter().map(|&(t, h)| (model.height(t) - h).powi(2)).sum();
    (sum / samples.len() as f64).sqrt()
}

/// Fits a tide model to `(unix_seconds, height_m)` samples. When the record is long enough, a model fitted without
/// the last `holdout_hours` is also scored on those hours, which measures how well the model predicts ahead.
pub fn fit(samples: &[(i64, f64)], holdout_hours: f64) -> Result<FitReport, FitError> {
    if samples.len() < MIN_SAMPLES {
        return Err(FitError::TooFewSamples(samples.len()));
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by_key(|s| s.0);
    let (first, last) = (sorted[0].0, sorted[sorted.len() - 1].0);
    let record_hours = (last - first) as f64 / 3600.0;

    let mut holdout_rmse_m = None;
    let mut used_holdout = 0.0;
    if holdout_hours > 0.0 && record_hours > holdout_hours * 4.0 {
        let split = last - (holdout_hours * 3600.0) as i64;
        let train: Vec<_> = sorted.iter().copied().filter(|s| s.0 <= split).collect();
        let test: Vec<_> = sorted.iter().copied().filter(|s| s.0 > split).collect();
        if train.len() >= MIN_SAMPLES && !test.is_empty() {
            let (t_first, t_last) = (train[0].0, train[train.len() - 1].0);
            let (model, _) = fit_terms(&train, (t_first + t_last) / 2, (t_last - t_first) as f64 / 3600.0)?;
            holdout_rmse_m = Some(rmse(&model, &test));
            used_holdout = holdout_hours;
        }
    }

    let (model, excluded) = fit_terms(&sorted, (first + last) / 2, record_hours)?;
    Ok(FitReport {
        rmse_m: rmse(&model, &sorted),
        model,
        samples: sorted.len(),
        record_hours,
        holdout_rmse_m,
        holdout_hours: used_holdout,
        excluded,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 3600;

    /// Deterministic roughly-normal noise (sum of uniforms) from a linear congruential generator.
    struct Noise(u64);
    impl Noise {
        fn uniform(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        fn normal(&mut self, sigma: f64) -> f64 {
            sigma * ((0..12).map(|_| self.uniform()).sum::<f64>() - 6.0)
        }
    }

    /// (speed deg/h, amplitude m, phase deg relative to the record's middle)
    type Truth = (f64, f64, f64);

    fn synth(truth: &[Truth], mean: f64, start: i64, n: usize, sigma: f64) -> (Vec<(i64, f64)>, i64) {
        let times: Vec<i64> = (0..n as i64).map(|i| start + i * HOUR).collect();
        let epoch = (times[0] + times[n - 1]) / 2;
        let mut noise = Noise(42);
        let samples = times
            .iter()
            .map(|&t| {
                let x = (t - epoch) as f64 / 3600.0;
                let tide: f64 = truth.iter().map(|&(s, a, g)| a * (s.to_radians() * x - g.to_radians()).cos()).sum();
                (t, mean + tide + noise.normal(sigma))
            })
            .collect();
        (samples, epoch)
    }

    fn speed(name: &str) -> f64 {
        CATALOG.iter().find(|c| c.name == name).unwrap().speed
    }

    fn phase_error(a: f64, b: f64) -> f64 {
        let d = (a - b).rem_euclid(360.0);
        d.min(360.0 - d)
    }

    #[test]
    fn fit_recovers_known_constituents_from_noisy_data() {
        let truth = [
            (speed("M2"), 0.72, 40.0),
            (speed("S2"), 0.25, 100.0),
            (speed("N2"), 0.15, 10.0),
            (speed("K1"), 0.10, 200.0),
            (speed("O1"), 0.08, 300.0),
        ];
        let (samples, _) = synth(&truth, 0.05, 1_700_000_000, 93 * 24, 0.02);
        let report = fit(&samples, 0.0).unwrap();
        assert!((report.model.mean_m - 0.05).abs() < 0.005, "mean {}", report.model.mean_m);
        for (s, a, g) in truth {
            let term = report.model.terms.iter().find(|t| (t.speed_deg_per_hour - s).abs() < 1e-9).unwrap();
            assert!((term.amplitude_m - a).abs() < 0.005, "{} amplitude {} vs {}", term.name, term.amplitude_m, a);
            assert!(phase_error(term.phase_deg, g) < 3.0, "{} phase {} vs {}", term.name, term.phase_deg, g);
        }
        assert!((report.rmse_m - 0.02).abs() < 0.004, "rmse {}", report.rmse_m);
    }

    #[test]
    fn holdout_error_matches_the_noise_for_a_stable_tide() {
        let truth = [(speed("M2"), 0.7, 20.0), (speed("S2"), 0.24, 70.0), (speed("K1"), 0.1, 150.0)];
        let (samples, _) = synth(&truth, 0.0, 1_700_000_000, 93 * 24, 0.03);
        let report = fit(&samples, 7.0 * 24.0).unwrap();
        let holdout = report.holdout_rmse_m.expect("record is long enough");
        assert!(holdout > 0.02 && holdout < 0.045, "holdout rmse {holdout}");
        assert_eq!(report.holdout_hours, 168.0);
    }

    #[test]
    fn too_short_records_are_rejected() {
        let samples: Vec<_> = (0..20).map(|i| (i * HOUR, 0.0)).collect();
        assert!(matches!(fit(&samples, 0.0), Err(FitError::TooFewSamples(20))));
    }

    #[test]
    fn rayleigh_selection_for_a_93_day_record() {
        let (chosen, excluded) = select_constituents(93.0 * 24.0);
        let names: Vec<_> = chosen.iter().map(|c| c.name).collect();
        for kept in ["M2", "S2", "N2", "K1", "O1", "Q1", "L2", "2N2", "M4", "MS4", "MN4", "M6"] {
            assert!(names.contains(&kept), "{kept} should be resolvable, got {names:?}");
        }
        // Each of these lies within 0.09 deg/h of a kept constituent, below 360/2232 = 0.161 deg/h.
        for dropped in ["K2", "P1", "T2", "NU2", "MU2"] {
            assert!(!names.contains(&dropped), "{dropped} must be folded into a neighbour");
            assert!(excluded.iter().any(|e| e.name == dropped));
        }
    }

    #[test]
    fn selected_constituents_are_always_resolvable() {
        for hours in [48.0, 72.0, 15.0 * 24.0, 30.0 * 24.0, 93.0 * 24.0] {
            let (chosen, _) = select_constituents(hours);
            let rayleigh = 360.0 / hours;
            for (i, a) in chosen.iter().enumerate() {
                for b in &chosen[i + 1..] {
                    assert!((a.speed - b.speed).abs() >= rayleigh, "{} and {} at {hours} h", a.name, b.name);
                }
            }
        }
    }

    #[test]
    fn unresolved_companion_does_not_break_the_fit() {
        // K2 sits 0.082 deg/h from S2: invisible in 93 days, so it must be absorbed without blowing up.
        let truth = [(speed("M2"), 0.7, 30.0), (speed("S2"), 0.25, 80.0), (speed("K2"), 0.07, 120.0)];
        let (samples, _) = synth(&truth, 0.0, 1_700_000_000, 93 * 24, 0.0);
        let report = fit(&samples, 0.0).unwrap();
        assert!(report.rmse_m < 0.06, "rmse {}", report.rmse_m);
        assert!(report.excluded.iter().any(|e| e.name == "K2"));
    }

    #[test]
    fn extremes_of_a_single_m2_tide_are_exact() {
        let m2 = speed("M2");
        let model = TideModel {
            epoch: 1_700_000_000,
            mean_m: 0.1,
            terms: vec![Term { name: "M2", speed_deg_per_hour: m2, amplitude_m: 0.8, phase_deg: 30.0 }],
        };
        let half_period_s = 180.0 / m2 * 3600.0;
        let found = model.extremes(model.epoch, model.epoch + 48 * HOUR);
        assert!(found.len() >= 7, "{} extremes in 48 h", found.len());
        for pair in found.windows(2) {
            assert_ne!(pair[0].kind, pair[1].kind, "highs and lows must alternate");
            assert!(((pair[1].time - pair[0].time) as f64 - half_period_s).abs() < 5.0);
        }
        for e in &found {
            let expected = if e.kind == ExtremeKind::High { 0.9 } else { -0.7 };
            assert!((e.height_m - expected).abs() < 1e-6);
        }
        // First high water: cos(w x - g) = 1  =>  x = g / w, measured from the epoch.
        let first_high = found.iter().find(|e| e.kind == ExtremeKind::High).unwrap();
        let x = 30.0 / m2;
        let candidates = [x, x + 360.0 / m2];
        assert!(candidates.iter().any(|c| ((first_high.time - model.epoch) as f64 - c * 3600.0).abs() < 5.0));
    }
}
