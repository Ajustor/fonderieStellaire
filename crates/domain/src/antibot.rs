//! Détection des clics automatiques (auto-clickers, scripts) à partir des
//! instants des récoltes manuelles. Seuls les appuis comptent : la récolte
//! continue (touche maintenue) a sa propre cadence et n'est pas surveillée.
//!
//! Trois signaux, réglés pour ne pas prendre un humain pour un bot :
//! - **trop rapide** : plus de 20 clics par seconde en moyenne sur 100 clics
//!   (un humain tient ≈ 10 à 15 clics/s quelques secondes) ;
//! - **trop régulier** : sur 100 clics à 1 clic/s ou plus, des intervalles
//!   presque identiques (écart-type < 3 % de la moyenne ; un humain est
//!   autour de 10 à 25 %) ;
//! - **sans fin** : des clics sans pause de plus de 30 s pendant 2 h.

use std::collections::VecDeque;

/// Clics observés pour juger la cadence et la régularité.
pub const WINDOW: usize = 100;
/// Clics par seconde au-delà desquels on ne peut plus être humain.
pub const MAX_HUMAN_RATE: f64 = 20.0;
/// Cadence à partir de laquelle la régularité est jugée.
pub const REGULAR_MIN_RATE: f64 = 1.0;
/// Coefficient de variation des intervalles en dessous duquel c'est une machine.
pub const MAX_MACHINE_CV: f64 = 0.03;
/// Pause qui interrompt une série de clics (secondes).
pub const ENDURANCE_GAP: f64 = 30.0;
/// Durée d'une série de clics sans pause qui trahit un script (secondes).
pub const ENDURANCE_SECS: f64 = 2.0 * 3600.0;

/// Période sur laquelle on compte les signaux récents (secondes).
pub const RECENT_SECS: u64 = 7 * 86_400;
/// Surchauffe (récolte manuelle coupée) selon les signaux des 7 derniers
/// jours, celui-ci compris : 10 min, puis 1 h, puis 24 h.
pub fn overheat_for(recent: usize) -> f64 {
    match recent {
        0 | 1 => 10.0 * 60.0,
        2 => 3600.0,
        _ => 24.0 * 3600.0,
    }
}

/// Ce qui a trahi le bot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotSignal {
    TooFast,
    TooRegular,
    Endless,
}

impl BotSignal {
    pub fn label(self) -> &'static str {
        match self {
            BotSignal::TooFast => "cadence impossible pour un humain",
            BotSignal::TooRegular => "clics réglés comme une horloge",
            BotSignal::Endless => "clics sans pause pendant des heures",
        }
    }
}

/// Surveille les instants des récoltes manuelles (horloge monotone, en
/// secondes). Un signal n'est donné qu'une fois par série : il faut une
/// nouvelle fenêtre complète (ou une pause) pour le donner de nouveau.
#[derive(Clone, Debug, Default)]
pub struct ClickMonitor {
    times: VecDeque<f64>,
    /// Début de la série de clics en cours (sans pause de plus de 30 s).
    streak_start: Option<f64>,
    endless_reported: bool,
}

impl ClickMonitor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Un clic à l'instant `t` ; renvoie le signal s'il trahit un bot.
    pub fn click(&mut self, t: f64) -> Option<BotSignal> {
        if !t.is_finite() {
            return None;
        }
        if let Some(&last) = self.times.back() {
            if t < last {
                // Horloge revenue en arrière : on repart de zéro.
                self.reset();
            } else if t - last > ENDURANCE_GAP {
                self.streak_start = None;
                self.endless_reported = false;
            }
        }
        self.streak_start.get_or_insert(t);
        self.times.push_back(t);
        if self.times.len() > WINDOW + 1 {
            self.times.pop_front();
        }

        if let Some(start) = self.streak_start {
            if !self.endless_reported && t - start >= ENDURANCE_SECS {
                self.endless_reported = true;
                return Some(BotSignal::Endless);
            }
        }
        if self.times.len() <= WINDOW {
            return None;
        }
        let signal = self.judge();
        if signal.is_some() {
            // Une fenêtre neuve avant le prochain signal.
            let last = *self.times.back().unwrap_or(&t);
            self.times.clear();
            self.times.push_back(last);
        }
        signal
    }

    fn judge(&self) -> Option<BotSignal> {
        let intervals: Vec<f64> = self
            .times
            .iter()
            .zip(self.times.iter().skip(1))
            .map(|(a, b)| b - a)
            .collect();
        let n = intervals.len() as f64;
        let mean = intervals.iter().sum::<f64>() / n;
        if mean <= 0.0 {
            return Some(BotSignal::TooFast);
        }
        if 1.0 / mean > MAX_HUMAN_RATE {
            return Some(BotSignal::TooFast);
        }
        if 1.0 / mean >= REGULAR_MIN_RATE {
            let var = intervals.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / n;
            if var.sqrt() / mean < MAX_MACHINE_CV {
                return Some(BotSignal::TooRegular);
            }
        }
        None
    }

    fn reset(&mut self) {
        self.times.clear();
        self.streak_start = None;
        self.endless_reported = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hasard déterministe pour simuler la main d'un humain.
    fn jitter(i: u64) -> f64 {
        let mut x = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5EED;
        x ^= x >> 31;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 29;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    fn signals(times: impl IntoIterator<Item = f64>) -> Vec<BotSignal> {
        let mut m = ClickMonitor::new();
        times.into_iter().filter_map(|t| m.click(t)).collect()
    }

    #[test]
    fn a_fast_human_is_not_a_bot() {
        // 8 clics/s avec ±20 % d'irrégularité, pendant 5 minutes.
        let mut t = 0.0;
        let times: Vec<f64> = (0..2400)
            .map(|i| {
                t += 0.125 * (0.8 + 0.4 * jitter(i));
                t
            })
            .collect();
        assert!(signals(times).is_empty());
    }

    #[test]
    fn a_human_session_with_pauses_is_not_endless() {
        // 4 h de jeu : 5 min de clics, 1 min de pause, en boucle.
        let mut t = 0.0;
        let mut times = Vec::new();
        for i in 0..(4 * 3600 * 3) as u64 {
            t += 0.33 * (0.7 + 0.6 * jitter(i));
            if i % 900 == 0 {
                t += 60.0;
            }
            times.push(t);
        }
        assert!(signals(times).is_empty());
    }

    #[test]
    fn an_auto_clicker_is_caught() {
        // Réglé comme une horloge : 10 clics/s exactement.
        let found = signals((1..=200).map(|i| i as f64 * 0.1));
        assert_eq!(found.first(), Some(&BotSignal::TooRegular));
        // Trop rapide : 50 clics/s, même un peu irrégulier.
        let mut t = 0.0;
        let found = signals((0..200).map(|i| {
            t += 0.02 * (0.7 + 0.6 * jitter(i));
            t
        }));
        assert_eq!(found.first(), Some(&BotSignal::TooFast));
    }

    #[test]
    fn a_script_clicking_for_hours_is_caught_once() {
        // 2 clics/s, irréguliers, sans pause pendant 3 h.
        let mut t = 0.0;
        let found = signals((0..(3 * 3600 * 2) as u64).map(|i| {
            t += 0.5 * (0.6 + 0.8 * jitter(i));
            t
        }));
        assert_eq!(found, [BotSignal::Endless]);
    }

    #[test]
    fn a_slow_but_perfect_clicker_is_caught() {
        let found = signals((1..=150).map(|i| i as f64 * 0.5));
        assert_eq!(found.first(), Some(&BotSignal::TooRegular));
    }
}
