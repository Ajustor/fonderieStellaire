//! Acte II, fin : le Big Bang (3e niveau de prestige) et le Grand Attracteur.
//!
//! Le Big Bang remet à zéro les Big Crunch contre des particules primordiales.
//! Elles donnent un bonus permanent, et se dépensent (sans perdre ce bonus)
//! pour forger les générateurs primordiaux et bâtir le Grand Attracteur,
//! étape par étape, en temps réel (même jeu fermé). Sa dernière étape clôt
//! l'Acte II.

/// Effet d'une étape achevée du Grand Attracteur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttractorEffect {
    /// Production multipliée.
    Production(f64),
    /// Fragments multipliés.
    Fragments(f64),
    /// Hors-ligne : rendement minimal (1.0 = 100 %).
    Offline(f64),
    /// Bonus de matière noire multiplié (×(1 + crunches) devient plus fort).
    DarkMatter(f64),
    /// L'éveil : fin de l'Acte II (et production multipliée).
    Awakening(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttractorStage {
    pub index: usize,
    pub name: &'static str,
    /// Ce que ça apporte, en clair.
    pub description: &'static str,
    /// Coût en particules primordiales.
    pub cost: u32,
    /// Durée de construction, en secondes de temps réel.
    pub build_secs: f64,
    pub effect: AttractorEffect,
}

/// Multiplicateur de production de `particles` particules primordiales :
/// ×10 par particule jusqu'au seuil (40), puis l'exposant ne croît plus qu'en
/// logarithme : la 41e rapporte encore ×9, la 50e ×3,3, la 140e ×1,2 ; même
/// des milliers de particules restent loin de l'infini.
pub fn particle_production_for(particles: u32) -> f64 {
    use crate::catalog::balance::{PARTICLE_KNEE, PARTICLE_PRODUCTION};
    let p = f64::from(particles);
    let knee = f64::from(PARTICLE_KNEE);
    let exponent = if p <= knee {
        p
    } else {
        knee + 10.0 * (1.0 + (p - knee) / 10.0).ln()
    };
    PARTICLE_PRODUCTION.powf(exponent)
}

/// Particules gagnées par un Big Bang déclenché avec `crunches` Big Crunch :
/// `per_ten` particules pour 10 Big Crunch, arrondi en dessous.
pub fn particles_for(crunches: u32, per_ten: u32) -> u32 {
    crunches * per_ten / 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_bonus_slows_down_after_the_knee() {
        use crate::catalog::balance::PARTICLE_KNEE;
        assert_eq!(particle_production_for(3), 1000.0);
        let knee = particle_production_for(PARTICLE_KNEE);
        assert!((knee / 1e40 - 1.0).abs() < 1e-9);
        // Chaque particule rapporte encore, mais de moins en moins.
        let mut prev = knee;
        let mut prev_gain = 10.0;
        for p in PARTICLE_KNEE + 1..PARTICLE_KNEE + 200 {
            let v = particle_production_for(p);
            let gain = v / prev;
            assert!(gain > 1.0 && gain <= prev_gain + 1e-9, "{p} : ×{gain}");
            prev = v;
            prev_gain = gain;
        }
        // Des centaines de Big Bang n'approchent pas l'infini.
        assert!(particle_production_for(100_000) < 1e140);
        assert!(particle_production_for(u32::MAX).is_finite());
    }

    #[test]
    fn particles_grow_with_crunches() {
        assert_eq!(particles_for(10, 3), 3);
        assert_eq!(particles_for(15, 3), 4);
        assert_eq!(particles_for(20, 3), 6);
        assert_eq!(particles_for(9, 3), 2);
    }
}
