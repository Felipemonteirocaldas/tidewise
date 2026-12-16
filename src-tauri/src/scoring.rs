//! Activity scores. These are rules of thumb defined in this file, not a scientific or safety criterion:
//! always check local conditions and official warnings before going to sea.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TideTrend {
    Rising,
    Falling,
    Slack,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Beach,
    Surf,
    Fishing,
    Walk,
    NaturalPools,
    Jangada,
}

impl Activity {
    pub const ALL: [Activity; 6] =
        [Activity::Beach, Activity::NaturalPools, Activity::Jangada, Activity::Surf, Activity::Fishing, Activity::Walk];

    pub fn id(self) -> &'static str {
        match self {
            Activity::Beach => "beach",
            Activity::Surf => "surf",
            Activity::Fishing => "fishing",
            Activity::Walk => "walk",
            Activity::NaturalPools => "pools",
            Activity::Jangada => "jangada",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Activity::Beach => "Beach day",
            Activity::Surf => "Surfing",
            Activity::Fishing => "Fishing",
            Activity::Walk => "Seaside walk",
            Activity::NaturalPools => "Reef natural pools",
            Activity::Jangada => "Jangada trip",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScoreInput {
    pub temperature_c: f64,
    pub rain_pct: f64,
    pub wind_kmh: f64,
    pub uv: f64,
    pub wave_height_m: Option<f64>,
    pub wave_period_s: Option<f64>,
    pub tide_trend: Option<TideTrend>,
    /// 0 = mean low water, 1 = mean high water.
    pub tide_level: Option<f64>,
    pub daylight: bool,
    /// Within one hour of sunrise or sunset.
    pub near_sun_edge: bool,
    /// Within two days of a new or full moon.
    pub moon_near_new_or_full: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    /// 0 to 10. `None` when a required measurement is missing.
    pub value: Option<u8>,
    pub reasons: Vec<&'static str>,
}

struct Tally {
    score: f64,
    reasons: Vec<&'static str>,
}

impl Tally {
    fn new(base: f64) -> Self {
        Tally { score: base, reasons: Vec::new() }
    }
    fn penalty(&mut self, amount: f64, why: &'static str) {
        if amount > 0.0 {
            self.score -= amount;
            self.reasons.push(why);
        }
    }
    fn bonus(&mut self, amount: f64, why: &'static str) {
        self.score += amount;
        self.reasons.push(why);
    }
    fn finish(self) -> Score {
        Score { value: Some(self.score.round().clamp(0.0, 10.0) as u8), reasons: self.reasons }
    }
}

fn rain_penalty(pct: f64) -> f64 {
    if pct >= 70.0 {
        6.0
    } else if pct >= 40.0 {
        3.0
    } else if pct >= 20.0 {
        1.0
    } else {
        0.0
    }
}

pub fn score(activity: Activity, i: &ScoreInput) -> Score {
    match activity {
        Activity::Surf if i.wave_height_m.is_none() => return Score { value: None, reasons: vec!["no wave data"] },
        Activity::NaturalPools if i.tide_level.is_none() => return Score { value: None, reasons: vec!["no tide data"] },
        _ => {}
    }
    if !i.daylight {
        return Score { value: Some(0), reasons: vec!["no daylight"] };
    }
    let wave = i.wave_height_m.unwrap_or(0.0);
    let rain = rain_penalty(i.rain_pct);

    match activity {
        Activity::Beach => {
            let mut t = Tally::new(10.0);
            t.penalty(rain, "rain likely");
            t.penalty(if i.temperature_c < 22.0 { ((22.0 - i.temperature_c) / 2.0).min(4.0) } else { 0.0 }, "cool air");
            t.penalty(if i.temperature_c > 34.0 { 2.0 } else { 0.0 }, "extreme heat");
            t.penalty(if i.wind_kmh > 35.0 { 4.0 } else if i.wind_kmh > 25.0 { 2.0 } else { 0.0 }, "strong wind");
            t.penalty(if i.uv >= 11.0 { 2.0 } else if i.uv >= 8.0 { 1.0 } else { 0.0 }, "very high UV");
            t.penalty(if wave > 2.0 { 2.0 } else { 0.0 }, "rough sea");
            t.finish()
        }
        Activity::Surf => {
            let period = i.wave_period_s.unwrap_or(0.0);
            let base = if wave < 0.5 { 1.0 } else if wave < 1.0 { 4.0 } else if wave <= 2.5 { 9.0 } else if wave <= 3.5 { 6.0 } else { 3.0 };
            let mut t = Tally::new(base);
            if wave < 1.0 {
                t.reasons.push("small waves");
            }
            if wave > 2.5 {
                t.reasons.push("very large waves");
            }
            t.penalty(if period < 6.0 { 2.0 } else { 0.0 }, "short wave period");
            if period >= 10.0 && (1.0..=2.5).contains(&wave) {
                t.bonus(1.0, "long wave period");
            }
            t.penalty(if i.wind_kmh > 35.0 { 5.0 } else if i.wind_kmh > 25.0 { 3.0 } else { 0.0 }, "strong wind");
            t.penalty((rain / 2.0).round(), "rain likely");
            t.finish()
        }
        Activity::Fishing => {
            let mut t = Tally::new(6.0);
            match i.tide_trend {
                Some(TideTrend::Rising) | Some(TideTrend::Falling) => t.bonus(2.0, "tide moving"),
                Some(TideTrend::Slack) => t.penalty(1.0, "slack tide"),
                None => {}
            }
            if i.moon_near_new_or_full {
                t.bonus(1.0, "near new or full moon");
            }
            if i.near_sun_edge {
                t.bonus(1.0, "dawn or dusk");
            }
            t.penalty(if i.wind_kmh > 30.0 { 3.0 } else if i.wind_kmh > 20.0 { 1.0 } else { 0.0 }, "strong wind");
            t.penalty(if i.rain_pct >= 70.0 { 3.0 } else if i.rain_pct >= 40.0 { 1.0 } else { 0.0 }, "rain likely");
            t.finish()
        }
        Activity::Walk => {
            let away = (i.temperature_c - 23.0).abs();
            let mut t = Tally::new(10.0);
            t.penalty(rain, "rain likely");
            t.penalty(if away > 5.0 { ((away - 5.0) / 2.0).min(4.0) } else { 0.0 }, "temperature far from comfortable");
            t.penalty(if i.uv >= 8.0 { 2.0 } else { 0.0 }, "high UV");
            t.penalty(if i.wind_kmh > 30.0 { 2.0 } else { 0.0 }, "strong wind");
            t.finish()
        }
        Activity::NaturalPools => {
            // The pools sit behind the reef and are only reachable and calm around low water.
            let level = i.tide_level.unwrap_or(1.0);
            let mut t = Tally::new(10.0);
            t.penalty(if level > 0.6 { 8.0 } else if level > 0.4 { 5.0 } else if level > 0.25 { 2.0 } else { 0.0 }, "tide too high for the reef");
            t.penalty(if wave > 1.5 { 3.0 } else if wave > 1.0 { 1.0 } else { 0.0 }, "choppy sea");
            t.penalty(rain, "rain likely");
            t.penalty(if i.uv >= 11.0 { 1.0 } else { 0.0 }, "very high UV");
            t.penalty(if i.wind_kmh > 30.0 { 2.0 } else { 0.0 }, "strong wind");
            t.finish()
        }
        Activity::Jangada => {
            let mut t = Tally::new(10.0);
            t.penalty(if wave > 2.0 { 6.0 } else if wave > 1.5 { 4.0 } else if wave > 1.2 { 1.0 } else { 0.0 }, "large swell");
            t.penalty(if i.wind_kmh > 35.0 { 6.0 } else if i.wind_kmh > 25.0 { 3.0 } else { 0.0 }, "strong wind");
            t.penalty(rain, "rain likely");
            t.penalty(if i.wave_period_s.is_some_and(|p| p < 5.0) { 1.0 } else { 0.0 }, "short swell period");
            t.penalty(if i.uv >= 11.0 { 1.0 } else { 0.0 }, "very high UV");
            t.finish()
        }
    }
}

/// Best run of `size` consecutive scored hours: `(start_index, average)`. Ties go to the earliest start.
pub fn best_window(values: &[Option<u8>], size: usize) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    if size == 0 || values.len() < size {
        return None;
    }
    for start in 0..=values.len() - size {
        let window = &values[start..start + size];
        if window.iter().any(|v| v.is_none()) {
            continue;
        }
        let average = window.iter().flatten().map(|&v| v as f64).sum::<f64>() / size as f64;
        if best.is_none_or(|(_, b)| average > b) {
            best = Some((start, average));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calm_day() -> ScoreInput {
        ScoreInput {
            temperature_c: 28.0,
            rain_pct: 5.0,
            wind_kmh: 12.0,
            uv: 6.0,
            wave_height_m: Some(0.6),
            wave_period_s: Some(8.0),
            tide_trend: Some(TideTrend::Rising),
            tide_level: Some(0.1),
            daylight: true,
            near_sun_edge: false,
            moon_near_new_or_full: false,
        }
    }

    fn value(a: Activity, i: &ScoreInput) -> u8 {
        score(a, i).value.expect("score available")
    }

    #[test]
    fn nothing_scores_at_night_but_missing_data_is_reported_first() {
        let mut i = calm_day();
        i.daylight = false;
        for a in Activity::ALL {
            assert_eq!(value(a, &i), 0, "{a:?}");
        }
        i.wave_height_m = None;
        assert_eq!(score(Activity::Surf, &i).value, None);
    }

    #[test]
    fn a_calm_clear_day_is_ideal_for_the_beach_and_the_walk() {
        let i = calm_day();
        assert_eq!(value(Activity::Beach, &i), 10);
        assert_eq!(value(Activity::Walk, &i), 10);
        assert_eq!(value(Activity::Jangada, &i), 10);
    }

    #[test]
    fn rain_lowers_everything_that_is_outdoors() {
        let mut i = calm_day();
        i.rain_pct = 80.0;
        assert!(value(Activity::Beach, &i) <= 4);
        assert!(value(Activity::Walk, &i) <= 4);
        assert!(value(Activity::NaturalPools, &i) < 10);
    }

    #[test]
    fn natural_pools_follow_the_tide() {
        let mut i = calm_day();
        i.tide_level = Some(0.05);
        let low = value(Activity::NaturalPools, &i);
        i.tide_level = Some(0.5);
        let mid = value(Activity::NaturalPools, &i);
        i.tide_level = Some(0.95);
        let high = value(Activity::NaturalPools, &i);
        assert_eq!(low, 10);
        assert!(mid < low && high < mid, "{low} {mid} {high}");
        assert!(high <= 2);
        i.tide_level = None;
        assert_eq!(score(Activity::NaturalPools, &i).value, None);
    }

    #[test]
    fn surf_needs_size_and_period() {
        let mut i = calm_day();
        i.wave_height_m = Some(1.5);
        i.wave_period_s = Some(11.0);
        assert!(value(Activity::Surf, &i) >= 9);
        i.wave_height_m = Some(0.3);
        assert!(value(Activity::Surf, &i) <= 2);
        i.wave_height_m = Some(4.0);
        i.wave_period_s = Some(11.0);
        assert!(value(Activity::Surf, &i) <= 6);
    }

    #[test]
    fn fishing_prefers_a_moving_tide() {
        let mut i = calm_day();
        i.tide_trend = Some(TideTrend::Rising);
        let moving = value(Activity::Fishing, &i);
        i.tide_trend = Some(TideTrend::Slack);
        let slack = value(Activity::Fishing, &i);
        assert!(moving > slack, "{moving} {slack}");
        i.tide_trend = Some(TideTrend::Rising);
        i.moon_near_new_or_full = true;
        i.near_sun_edge = true;
        assert_eq!(value(Activity::Fishing, &i), 10);
    }

    #[test]
    fn jangada_avoids_big_swell_and_wind() {
        let mut i = calm_day();
        i.wave_height_m = Some(2.2);
        assert!(value(Activity::Jangada, &i) <= 4);
        i.wave_height_m = Some(0.6);
        i.wind_kmh = 40.0;
        assert!(value(Activity::Jangada, &i) <= 4);
    }

    #[test]
    fn best_window_picks_the_highest_average_and_skips_gaps() {
        let v = [Some(2), Some(3), Some(9), Some(9), Some(8), Some(1), None, Some(10), Some(10), Some(10)];
        // The window 7..10 is the best but needs a full run of scored hours; index 6 is None.
        assert_eq!(best_window(&v, 3).map(|(s, _)| s), Some(7));
        let v = [Some(5), Some(5), Some(5), Some(5)];
        assert_eq!(best_window(&v, 3), Some((0, 5.0))); // ties go to the earliest
        assert_eq!(best_window(&[None, Some(1), Some(2)], 3), None);
        assert_eq!(best_window(&[Some(1)], 3), None);
    }
}
