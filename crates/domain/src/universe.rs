//! Univers parallèles : à chaque Big Crunch, on choisit les règles du cycle
//! suivant. Atteindre l'objectif d'un univers rapporte sa Clé (bonus permanent).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UniverseId(pub usize);

impl UniverseId {
    /// L'univers d'origine (règles normales).
    pub const ORIGIN: UniverseId = UniverseId(0);

    pub fn index(self) -> usize {
        self.0
    }
}

/// Règles d'un univers (multiplicateurs ; 1.0 = inchangé).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UniverseRules {
    /// Coût des générateurs.
    pub cost: f64,
    /// Production.
    pub production: f64,
    /// Gains hors-ligne.
    pub offline: f64,
    /// Intervalle entre deux comètes.
    pub comet_interval: f64,
    /// Durée des tempêtes solaires.
    pub storm_duration: f64,
    /// Fragments gagnés.
    pub fragments: f64,
    /// Améliorations interdites.
    pub no_upgrades: bool,
    /// Perte de production par minute passée dans le cycle (0.01 = −1 %/min).
    pub entropy_per_min: f64,
    /// Valeur des clics.
    pub click: f64,
    /// Aucune comète.
    pub no_comets: bool,
    /// Atelier et Constellations sans effet (l'achat automatique reste).
    pub no_atelier: bool,
    /// Multiplicateur d'un palier de générateur (2 = ×2 par palier).
    pub milestone: f64,
    /// Part de la matière noire : la base de ×2 par Big Crunch devient
    /// 1 + facteur.
    pub dark_matter: f64,
    /// Supernovas demandées par un Big Crunch (après le tout premier).
    pub crunch_supernovas: Option<u32>,
    /// Seuls les N premiers générateurs existent.
    pub max_generators: Option<usize>,
    /// Ni achat automatique ni automatismes du Laboratoire.
    pub no_automation: bool,
    /// Secondes minimum entre deux Supernovas (0 = aucune attente).
    pub nova_cooldown: f64,
    /// Particules primordiales sans effet (production et fragments).
    pub no_particles: bool,
}

impl UniverseRules {
    pub const NORMAL: UniverseRules = UniverseRules {
        cost: 1.0,
        production: 1.0,
        offline: 1.0,
        comet_interval: 1.0,
        storm_duration: 1.0,
        fragments: 1.0,
        no_upgrades: false,
        entropy_per_min: 0.0,
        click: 1.0,
        no_comets: false,
        no_atelier: false,
        milestone: 2.0,
        dark_matter: 1.0,
        crunch_supernovas: None,
        max_generators: None,
        no_automation: false,
        nova_cooldown: 0.0,
        no_particles: false,
    };
}

/// Plancher de l'entropie : la production ne descend pas sous 10 %.
pub const ENTROPY_FLOOR: f64 = 0.10;

/// Bonus permanent d'une Clé d'univers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyReward {
    /// Coût des générateurs multiplié.
    GeneratorDiscount(f64),
    /// Gains hors-ligne multipliés, plafond augmenté (secondes).
    Offline { factor: f64, extra_cap_secs: f64 },
    /// Pluie d'étoiles multipliée, comètes rares plus fréquentes.
    Comets { shower: f64, rare: f64 },
    /// Production multipliée.
    Production(f64),
    /// Fragments multipliés.
    Fragments(f64),
    /// Clics multipliés.
    Click(f64),
    /// Coût de l'Atelier multiplié.
    PerkDiscount(f64),
    /// Part de la matière noire multipliée (base 1 + facteur).
    DarkMatter(f64),
    /// Big Crunch possible dès N Supernovas (après le tout premier).
    CrunchSupernovas(u32),
    /// Particules primordiales en plus à chaque Big Bang.
    Particles(u32),
}

/// Objectif d'une Clé : Big Crunch faits dans l'univers depuis qu'on y est
/// entré, et Supernovas du cycle en cours (0 = pas d'exigence).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyGoal {
    pub crunches: u32,
    pub supernovas: u32,
}

impl KeyGoal {
    pub fn is_met(self, crunches: u32, supernovas: u32) -> bool {
        crunches >= self.crunches && supernovas >= self.supernovas
    }

    /// L'objectif en clair : « 3 Big Crunch + 15 Supernovas ».
    pub fn text(self) -> String {
        let crunch = format!("{} Big Crunch", self.crunches);
        if self.supernovas == 0 {
            crunch
        } else {
            format!("{crunch} + {} Supernovas", self.supernovas)
        }
    }
}

/// Difficulté d'un univers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Origin,
    Easy,
    Medium,
    Hard,
}

impl Tier {
    pub fn label(self) -> &'static str {
        match self {
            Tier::Origin => "",
            Tier::Easy => "Facile",
            Tier::Medium => "Moyen",
            Tier::Hard => "Difficile",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UniverseDef {
    pub id: UniverseId,
    /// Identifiant texte stable, utilisé par la sauvegarde.
    pub key: &'static str,
    pub name: &'static str,
    /// Les règles, en clair.
    pub rules_text: &'static str,
    pub symbol: char,
    pub rules: UniverseRules,
    pub tier: Tier,
    /// Objectif de la Clé (sans effet si `key_reward` est `None`).
    pub key_goal: KeyGoal,
    pub key_name: &'static str,
    pub key_reward: Option<KeyReward>,
    /// Le bonus de la Clé, en clair.
    pub reward_text: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_goal_needs_both_counts() {
        let g = KeyGoal {
            crunches: 3,
            supernovas: 15,
        };
        assert!(!g.is_met(2, 20));
        assert!(!g.is_met(3, 14));
        assert!(g.is_met(3, 15));
        assert_eq!(g.text(), "3 Big Crunch + 15 Supernovas");
        let only = KeyGoal {
            crunches: 1,
            supernovas: 0,
        };
        assert!(only.is_met(1, 0));
        assert_eq!(only.text(), "1 Big Crunch");
    }
}
