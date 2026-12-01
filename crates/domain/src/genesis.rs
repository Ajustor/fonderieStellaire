//! Nouvelle Genèse : après l'Éveil du Cosmos, toute la partie repart de zéro
//! contre des Étincelles, dépensées dans l'Arbre de la Genèse. Chaque Genèse
//! multiplie aussi la production et les fragments pour toujours.

/// Production multipliée par Genèse (cumulée : ×10, ×100, ×1 000…).
pub const GENESIS_PRODUCTION: f64 = 10.0;
/// Fragments multipliés par Genèse (cumulés : ×2, ×4, ×8…).
pub const GENESIS_FRAGMENTS: f64 = 2.0;
/// Étincelles de base d'une Genèse.
pub const SPARKS_BASE: u32 = 30;
/// Attentes réelles multipliées par Genèse (cumulées : ×0,9, ×0,81…).
pub const GENESIS_WAITS: f64 = 0.9;
/// Particules primordiales du nœud « Particules originelles ».
pub const GENESIS_PARTICLES: u32 = 3;

/// Ce que la dernière partie laisse derrière elle : les nœuds « gardés »
/// (Clés faciles, carte, reliques) le restaurent, même achetés après la Genèse.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenesisArchive {
    pub map_seed: u64,
    pub explored: Vec<bool>,
    pub relics: Vec<Option<u8>>,
    pub shards: u32,
    pub keys: Vec<bool>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GenesisNodeId(pub usize);

impl GenesisNodeId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// Effet d'un nœud de l'Arbre de la Genèse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GenesisEffect {
    /// L'achat automatique existe dès le départ et survit aux prestiges.
    AutoBuy,
    /// La Supernova automatique est déjà recherchée au départ.
    AutoSupernova,
    /// Particules primordiales au départ.
    Particles(u32),
    /// Les étapes du Grand Attracteur s'enchaînent seules, même jeu fermé.
    AutoAttractor,
    /// Les N recherches les moins chères du Laboratoire sont faites au départ.
    Laboratory(usize),
    /// Les Clés des univers faciles sont gardées.
    EasyKeys,
    /// La Carte stellaire explorée est gardée.
    StarMap,
    /// Les reliques (et les Éclats) sont gardées.
    Relics,
    /// Matière exotique produite multipliée.
    Exotic(f64),
    /// Attentes réelles multipliées.
    Waits(f64),
    /// Hors-ligne : heures de plafond et rendement en plus.
    Offline { hours: f64, rate: f64 },
    /// Production multipliée.
    Production(f64),
    /// Fragments multipliés.
    Fragments(f64),
}

/// Section de l'arbre (pour l'affichage).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenesisBranch {
    Start,
    Shortcuts,
    Time,
    Power,
}

impl GenesisBranch {
    pub fn label(self) -> &'static str {
        match self {
            GenesisBranch::Start => "DÉMARRAGE",
            GenesisBranch::Shortcuts => "RACCOURCIS",
            GenesisBranch::Time => "TEMPS",
            GenesisBranch::Power => "PUISSANCE",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GenesisNodeDef {
    pub id: GenesisNodeId,
    /// Identifiant texte stable, utilisé par la sauvegarde.
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub branch: GenesisBranch,
    /// Coût en Étincelles.
    pub cost: u32,
    /// Genèses nécessaires pour l'acheter (0 : dès la première).
    pub requires: u32,
    pub effect: GenesisEffect,
}

/// Étincelles d'une Genèse : 30, plus une par Clé, une par tranche de deux
/// mégastructures, et une par tranche de 10 chiffres de poussière récoltée
/// pendant la partie.
pub fn sparks_for(keys: usize, structures: usize, stardust: f64) -> u32 {
    let digits = if stardust.is_finite() && stardust >= 1.0 {
        (stardust.log10() / 10.0).floor() as u32
    } else {
        0
    };
    SPARKS_BASE + keys as u32 + (structures / 2) as u32 + digits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparks_add_keys_structures_and_digits() {
        assert_eq!(sparks_for(0, 0, 0.0), 30);
        assert_eq!(sparks_for(15, 21, 1e150), 30 + 15 + 10 + 15);
        assert_eq!(sparks_for(0, 0, f64::INFINITY), 30);
    }
}
