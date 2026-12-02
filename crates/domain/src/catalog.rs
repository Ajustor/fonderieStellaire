//! Données du jeu : générateurs, améliorations, succès et constantes d'équilibrage.

use crate::achievement::{AchievementCondition, AchievementDef, AchievementId};
use crate::challenge::{ChallengeDef, ChallengeId, ChallengeReward, Restriction};
use crate::constellation::{ConstellationDef, ConstellationEffect, ConstellationId};
use crate::cosmic::CosmicEventDef;
use crate::cosmos::{AttractorEffect, AttractorStage};
use crate::generator::{GeneratorDef, GeneratorId};
use crate::genesis::{GenesisBranch, GenesisEffect, GenesisNodeDef, GenesisNodeId};
use crate::lab::{LabDef, LabEffect, LabId};
use crate::perk::{PerkDef, PerkEffect, PerkId};
use crate::relic::{RelicDef, RelicEffect, RelicId, RelicSet};
use crate::universe::{KeyGoal, KeyReward, Tier, UniverseDef, UniverseId, UniverseRules};
use crate::upgrade::{Effect, Requirement, UpgradeDef, UpgradeId};

/// Constantes d'équilibrage.
pub mod balance {
    /// Bonus global par fragment de Supernova (+1 %).
    pub const FRAGMENT_BONUS: f64 = 0.01;
    /// Bonus global par succès débloqué (+1 %).
    pub const ACHIEVEMENT_BONUS: f64 = 0.01;
    /// Diviseur de la formule des fragments : `floor(sqrt(total_run / 1e7))`.
    pub const FRAGMENT_DIVISOR: f64 = 1e7;
    /// Chaque Supernova augmente ce diviseur de 25 %.
    pub const FRAGMENT_SCALING: f64 = 0.25;
    /// Au-delà de ce nombre de fragments, leur bonus croît en racine carrée.
    pub const FRAGMENT_KNEE: f64 = 5.0;
    /// … puis en racine cubique (v0.9 : la racine carrée montait trop haut,
    /// +7 900 % à 120 000 fragments contre +1 450 % désormais).
    pub const FRAGMENT_EXPONENT: f64 = 1.0 / 3.0;
    /// Supernovas nécessaires pour le tout premier Big Crunch.
    pub const CRUNCH_SUPERNOVAS: u32 = 15;
    /// … puis pour chacun des suivants (Big Bang compris) : la boucle se
    /// répète, elle doit rester courte.
    pub const CRUNCH_SUPERNOVAS_AGAIN: u32 = 10;
    /// Chaque Big Crunch double la production (×2, ×4, ×8…) : la base de la
    /// puissance est 1 + cette valeur.
    pub const CRUNCH_PRODUCTION: f64 = 1.0;
    /// Chaque Big Crunch ajoute +25 % de fragments par Supernova.
    pub const CRUNCH_FRAGMENTS: f64 = 0.25;
    /// Big Crunch nécessaires pour ouvrir le Laboratoire de matière noire : dès
    /// le premier, la matière noire gagnée sert tout de suite.
    pub const LAB_UNLOCK_CRUNCHES: u32 = 1;
    /// Big Crunch nécessaires pour choisir son univers (au Big Bang).
    pub const UNIVERSES_UNLOCK_CRUNCHES: u32 = BIGBANG_CRUNCHES;
    /// Big Crunch nécessaires pour un Big Bang.
    pub const BIGBANG_CRUNCHES: u32 = 10;
    /// Un Big Bang rapporte 3 particules primordiales pour 10 Big Crunch
    /// sacrifiés, arrondi en dessous (10 → 3, 15 → 4, 20 → 6).
    pub const PARTICLES_PER_TEN_CRUNCHES: u32 = 3;
    /// Chaque particule primordiale multiplie la production par 10 (×10,
    /// ×100, ×1 000…) : un Big Bang à 10 Big Crunch (3 particules) rend ×1 000
    /// contre ×2¹⁰ perdus : il ne coûte presque rien en production.
    pub const PARTICLE_PRODUCTION: f64 = 10.0;
    /// Au-delà de ce nombre de particules, chacune rapporte de moins en moins
    /// (l'exposant croît en logarithme) : sans ce frein, les Big Bang
    /// s'enchaînaient toutes les quelques minutes en fin d'Acte II et la
    /// production dépassait le plus grand nombre représentable.
    pub const PARTICLE_KNEE: u32 = 40;
    /// Chaque particule primordiale ajoute +25 % de fragments.
    pub const PARTICLE_FRAGMENTS: f64 = 0.25;
    /// Plafond du temps hors-ligne pris en compte (12 h).
    pub const OFFLINE_CAP_SECS: f64 = 12.0 * 3600.0;
    /// Rendement de la production hors-ligne.
    pub const OFFLINE_RATE: f64 = 0.5;
    /// Un générateur se dévoile quand `total_run ≥ base_cost × REVEAL_RATIO`.
    pub const REVEAL_RATIO: f64 = 0.5;
    /// Gain de base d'un clic.
    pub const CLICK_BASE: f64 = 1.0;
    /// Intervalle minimal entre deux récoltes « touche maintenue » (10 par seconde).
    pub const HOLD_HARVEST_INTERVAL: f64 = 0.1;
}

/// Ligne de la table des générateurs : (nom, pluriel, symbole, coût, prod/s).
const GENERATORS: [(&str, &str, char, f64, f64); 15] = [
    ("Sonde", "Sondes", '✧', 15.0, 0.1),
    ("Drone collecteur", "Drones collecteurs", '◇', 100.0, 1.0),
    (
        "Moissonneur orbital",
        "Moissonneurs orbitaux",
        '◆',
        1_100.0,
        8.0,
    ),
    ("Station lunaire", "Stations lunaires", '○', 12_000.0, 47.0),
    ("Sphère de Dyson", "Sphères de Dyson", '●', 130_000.0, 260.0),
    ("Forge stellaire", "Forges stellaires", '▲', 1.4e6, 1_400.0),
    (
        "Usine à nébuleuses",
        "Usines à nébuleuses",
        '✦',
        2e7,
        7_800.0,
    ),
    (
        "Moteur quantique",
        "Moteurs quantiques",
        '◈',
        3.3e8,
        44_000.0,
    ),
    (
        "Tisseur de galaxies",
        "Tisseurs de galaxies",
        '★',
        5.1e9,
        260_000.0,
    ),
    ("Trou blanc", "Trous blancs", '◎', 7.5e10, 1.6e6),
    (
        "Fabrique de quasars",
        "Fabriques de quasars",
        '✶',
        1.1e12,
        1.0e7,
    ),
    (
        "Moteur à multivers",
        "Moteurs à multivers",
        '▣',
        1.6e13,
        6.5e7,
    ),
    // Générateurs primordiaux : forgés avec des particules (Big Bang).
    ("Forge à neutrons", "Forges à neutrons", '▼', 2.3e14, 4.2e8),
    (
        "Tisseur de réalités",
        "Tisseurs de réalités",
        '◊',
        3.4e15,
        2.7e9,
    ),
    (
        "Conscience cosmique",
        "Consciences cosmiques",
        '◉',
        5.0e16,
        1.8e10,
    ),
];

/// Nombre de Supernovas nécessaires pour débloquer chaque générateur.
const GENERATOR_UNLOCKS: [u32; 15] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 5, 15, 0, 0, 0];

/// Particules primordiales à dépenser pour forger chaque générateur (0 = aucun).
const GENERATOR_PARTICLES: [u32; 15] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3];

/// Ce que fait chaque générateur (affiché dans le détail de la sélection).
const GENERATOR_FLAVORS: [&str; 15] = [
    "Petite sonde autonome qui aspire la poussière en orbite basse.",
    "Essaim de drones qui ratissent les ceintures d'astéroïdes.",
    "Vaisseau-usine qui fauche les nuages de poussière interstellaire.",
    "Base lunaire qui raffine la poussière à grande échelle.",
    "Coque géante qui capte toute l'énergie d'une étoile.",
    "Fonderie plongée au cœur d'une étoile pour en couler la matière.",
    "Condense des nébuleuses entières en poussière d'étoile pure.",
    "Extrait la poussière des fluctuations du vide quantique.",
    "Tisse des galaxies neuves, fil d'étoile après fil d'étoile.",
    "Recrache la matière qu'avalent les trous noirs, en poussière d'étoile.",
    "Allume des quasars pour en récolter la lumière condensée.",
    "Puise la poussière dans des univers parallèles.",
    "Écrase des étoiles à neutrons pour en extraire une poussière d'une densité inouïe.",
    "Réécrit les lois de la physique pour qu'il pleuve de la poussière d'étoile.",
    "Un esprit à l'échelle du cosmos, qui rêve la poussière avant qu'elle n'existe.",
];

/// Reliques : (clé, nom, ensemble, effet de base, texte d'ambiance).
const RELICS: [(&str, &str, RelicSet, RelicEffect, &str); 16] = [
    (
        "r_hammer",
        "Marteau stellaire",
        RelicSet::Forge,
        RelicEffect::Production(0.20),
        "Il a forgé la première étoile, dit-on.",
    ),
    (
        "r_crucible",
        "Creuset d'or",
        RelicSet::Forge,
        RelicEffect::Fragments(0.15),
        "Ce qui y fond en ressort plus précieux.",
    ),
    (
        "r_gauntlet",
        "Gant de forge",
        RelicSet::Forge,
        RelicEffect::Click(0.02),
        "Chaque geste frappe comme un marteau.",
    ),
    (
        "r_anvil",
        "Enclume du vide",
        RelicSet::Forge,
        RelicEffect::Production(0.10),
        "Rien ne la marque, tout s'y façonne.",
    ),
    (
        "r_compass",
        "Boussole des marées",
        RelicSet::Voyager,
        RelicEffect::ExpeditionSpeed(0.10),
        "Elle indique le chemin le plus court entre deux étoiles.",
    ),
    (
        "r_lantern",
        "Lanterne de Véga",
        RelicSet::Voyager,
        RelicEffect::ExpeditionLuck(0.05),
        "Sa flamme ne vacille jamais devant le danger.",
    ),
    (
        "r_chart",
        "Carte d'Orion",
        RelicSet::Voyager,
        RelicEffect::ExpeditionSpeed(0.06),
        "Tracée par des navigateurs disparus.",
    ),
    (
        "r_sail",
        "Voile solaire",
        RelicSet::Voyager,
        RelicEffect::ExpeditionLuck(0.03),
        "Le vent des étoiles s'y engouffre.",
    ),
    (
        "r_mirror",
        "Miroir noir",
        RelicSet::Eclipse,
        RelicEffect::OfflineHours(4.0),
        "Il garde le reflet de ce qui s'est passé sans toi.",
    ),
    (
        "r_hourglass",
        "Sablier figé",
        RelicSet::Eclipse,
        RelicEffect::OfflineRate(0.10),
        "Le temps n'y coule qu'à moitié.",
    ),
    (
        "r_crown",
        "Couronne d'ombre",
        RelicSet::Eclipse,
        RelicEffect::Comets(0.10),
        "Les comètes viennent s'y incliner.",
    ),
    (
        "r_eye",
        "Œil du pulsar",
        RelicSet::Eclipse,
        RelicEffect::Comets(0.08),
        "Il cligne au rythme du cosmos.",
    ),
    (
        "r_spark",
        "Étincelle du Big Bang",
        RelicSet::Origins,
        RelicEffect::Production(0.30),
        "La toute première lumière, en éclat.",
    ),
    (
        "r_seed",
        "Graine d'univers",
        RelicSet::Origins,
        RelicEffect::Fragments(0.25),
        "Plantée, elle donnerait un cosmos entier.",
    ),
    (
        "r_heart",
        "Cœur de quasar",
        RelicSet::Origins,
        RelicEffect::Production(0.15),
        "Il bat encore, très lentement.",
    ),
    (
        "r_tear",
        "Larme cosmique",
        RelicSet::Origins,
        RelicEffect::Fragments(0.10),
        "Versée par une étoile à sa naissance.",
    ),
];

/// Grand Attracteur : (nom, description, coût en particules, heures, effet).
const ATTRACTOR: [(&str, &str, u32, f64, AttractorEffect); 7] = [
    (
        "Ancrage gravitationnel",
        "Production ×2",
        2,
        1.5,
        AttractorEffect::Production(2.0),
    ),
    (
        "Anneau d'accrétion",
        "Fragments ×2 à chaque Supernova",
        2,
        3.0,
        AttractorEffect::Fragments(2.0),
    ),
    (
        "Lentille cosmique",
        "Hors-ligne à 100 % de la production",
        3,
        4.5,
        AttractorEffect::Offline(1.0),
    ),
    (
        "Filaments galactiques",
        "Production ×3",
        3,
        6.0,
        AttractorEffect::Production(3.0),
    ),
    (
        "Cœur de superamas",
        "Bonus de matière noire ×2",
        4,
        9.0,
        AttractorEffect::DarkMatter(2.0),
    ),
    (
        "Horizon des événements",
        "Production ×5",
        4,
        12.0,
        AttractorEffect::Production(5.0),
    ),
    (
        "Éveil du Grand Attracteur",
        "Production ×10 · fin de l'Acte II",
        5,
        18.0,
        AttractorEffect::Awakening(10.0),
    ),
];

/// Textes d'ambiance des niveaux d'amélioration par générateur.
const TIER_FLAVORS: [&str; 4] = [
    "Un blindage plus solide : moins de pannes, plus de récolte.",
    "Des réglages au micron près pour ne plus rien laisser filer.",
    "On pousse les machines bien au-delà de leurs limites.",
    "Une micro-singularité au cœur de chaque machine.",
];
const GLOBAL_FLAVORS: [&str; 4] = [
    "Courbe la lumière pour repérer les gisements les plus riches.",
    "Des voiles géantes canalisent le vent solaire vers la fonderie.",
    "Toutes les machines vibrent à l'unisson du cosmos.",
    "Le vide lui-même se met à produire.",
];
const CLICK_FLAVORS: [&str; 3] = [
    "Chaque geste ramasse un peu plus de poussière.",
    "Une poigne capable d'arracher la queue d'une comète.",
    "Tout ce que tu touches se change en poussière d'étoile.",
];
const HOLD_FLAVOR: &str = "Un gant motorisé qui récolte tant que tu gardes le doigt appuyé.";

/// Niveaux d'amélioration par générateur : (nom, possédés requis, ×coût de base, facteur).
const GENERATOR_TIERS: [(&str, u64, f64, f64); 4] = [
    ("Alliage renforcé", 10, 15.0, 2.0),
    ("Calibrage fin", 25, 120.0, 2.0),
    ("Surcharge", 50, 1_500.0, 3.0),
    ("Singularité", 100, 40_000.0, 3.0),
];

/// Améliorations globales : (nom, total_run requis, coût, facteur).
const GLOBAL_UPGRADES: [(&str, f64, f64, f64); 4] = [
    ("Lentilles gravitationnelles", 1e4, 5e4, 1.5),
    ("Vent solaire", 1e6, 5e6, 1.5),
    ("Harmonie cosmique", 1e9, 5e9, 2.0),
    ("Éveil du vide", 1e12, 5e12, 2.0),
];

/// Améliorations de clic : (nom, total_run requis, coût, fraction de prod/s).
const CLICK_UPGRADES: [(&str, f64, f64, f64); 3] = [
    ("Gants d'astronaute", 500.0, 1_000.0, 0.01),
    ("Main de Titan", 1e5, 5e5, 0.02),
    ("Toucher divin", 1e8, 5e8, 0.05),
];

/// Amélioration « maintenir Espace pour récolter » : (nom, total_run requis, coût).
const HOLD_UPGRADE: (&str, f64, f64) = ("Récolte continue", 150.0, 300.0);

/// Succès, du plus facile au plus difficile (ordre mesuré par le simulateur
/// sur une partie à 3 h de jeu par jour).
const ACHIEVEMENTS: [(&str, &str, &str, AchievementCondition); 88] = [
    (
        "first",
        "Premier pas",
        "Acheter un générateur",
        AchievementCondition::GeneratorsOwned(1),
    ),
    (
        "comet1",
        "Chasseur de comètes",
        "Capturer une comète",
        AchievementCondition::CometsCaught(1),
    ),
    (
        "clicks100",
        "Doigts agiles",
        "Récolter 100 fois à la main",
        AchievementCondition::Clicks(100),
    ),
    (
        "clicks1000",
        "Tendinite stellaire",
        "Récolter 1 000 fois à la main",
        AchievementCondition::Clicks(1_000),
    ),
    (
        "dyson1",
        "Ingénieur stellaire",
        "Posséder une Sphère de Dyson",
        AchievementCondition::OwnGenerator { index: 4, count: 1 },
    ),
    (
        "comet10",
        "Astronome confirmé",
        "Capturer 10 comètes",
        AchievementCondition::CometsCaught(10),
    ),
    (
        "m1",
        "Millionnaire",
        "Récolter 1 million de poussières au total",
        AchievementCondition::TotalAll(1e6),
    ),
    (
        "prod1m",
        "Usine infernale",
        "Produire 1 million par seconde",
        AchievementCondition::Production(1e6),
    ),
    (
        "nova1",
        "Supernova !",
        "Déclencher une Supernova",
        AchievementCondition::Supernovas(1),
    ),
    (
        "perk1",
        "Apprenti artisan",
        "Acheter une amélioration à l'Atelier stellaire",
        AchievementCondition::PerksOwned(1),
    ),
    (
        "golden1",
        "Ruée vers l'or",
        "Capturer une comète dorée",
        AchievementCondition::GoldenComets(1),
    ),
    (
        "black1",
        "Chasseur d'ombres",
        "Capturer une comète noire",
        AchievementCondition::BlackComets(1),
    ),
    (
        "comet50",
        "Seigneur des comètes",
        "Capturer 50 comètes",
        AchievementCondition::CometsCaught(50),
    ),
    (
        "b1",
        "Milliardaire",
        "Récolter 1 milliard de poussières au total",
        AchievementCondition::TotalAll(1e9),
    ),
    (
        "allperks",
        "Maître de l'Atelier",
        "Acheter toutes les améliorations de l'Atelier",
        AchievementCondition::AllPerks,
    ),
    (
        "const1",
        "Première étoile",
        "Monter une Constellation d'un niveau",
        AchievementCondition::ConstellationLevels(1),
    ),
    (
        "clicks10k",
        "Main de fer",
        "Récolter 10 000 fois à la main",
        AchievementCondition::Clicks(10_000),
    ),
    (
        "all_types",
        "Collectionneur",
        "Au moins un générateur de chaque type",
        AchievementCondition::AllTypes(9),
    ),
    (
        "weaver1",
        "Architecte cosmique",
        "Posséder un Tisseur de galaxies",
        AchievementCondition::OwnGenerator { index: 8, count: 1 },
    ),
    (
        "nova5",
        "Phénix",
        "Déclencher 5 Supernovas",
        AchievementCondition::Supernovas(5),
    ),
    (
        "nova10",
        "Dix soleils",
        "Déclencher 10 Supernovas",
        AchievementCondition::Supernovas(10),
    ),
    (
        "challenge1",
        "Défi relevé",
        "Réussir un Défi",
        AchievementCondition::ChallengesDone(1),
    ),
    (
        "frag100",
        "Cœur d'étoile",
        "Gagner 100 fragments au total",
        AchievementCondition::Fragments(100.0),
    ),
    (
        "prod1b",
        "Forge divine",
        "Produire 1 milliard par seconde",
        AchievementCondition::Production(1e9),
    ),
    (
        "whitehole1",
        "Fontaine cosmique",
        "Posséder un Trou blanc",
        AchievementCondition::OwnGenerator { index: 9, count: 1 },
    ),
    (
        "t1",
        "Magnat cosmique",
        "Récolter 1 billion de poussières au total",
        AchievementCondition::TotalAll(1e12),
    ),
    (
        "const50",
        "Cartographe du ciel",
        "Atteindre 50 niveaux de Constellations au total",
        AchievementCondition::ConstellationLevels(50),
    ),
    (
        "hundred",
        "Centurion",
        "100 exemplaires d'un même générateur",
        AchievementCondition::SameGenerator(100),
    ),
    (
        "q1",
        "Empereur galactique",
        "Récolter 1 billiard de poussières au total",
        AchievementCondition::TotalAll(1e15),
    ),
    (
        "crunch1",
        "Effondrement",
        "Déclencher un Big Crunch",
        AchievementCondition::Crunches(1),
    ),
    (
        "crunch3",
        "Rebond",
        "Déclencher 3 Big Crunch",
        AchievementCondition::Crunches(3),
    ),
    (
        "challenge_all",
        "Maître des Défis",
        "Réussir tous les Défis",
        AchievementCondition::ChallengesDone(5),
    ),
    (
        "crunch5",
        "Ressac cosmique",
        "Déclencher 5 Big Crunch",
        AchievementCondition::Crunches(5),
    ),
    (
        "crunch10",
        "Cycle éternel",
        "Déclencher 10 Big Crunch",
        AchievementCondition::Crunches(10),
    ),
    (
        "crunch50",
        "Marée cosmique",
        "Déclencher 50 Big Crunch",
        AchievementCondition::Crunches(50),
    ),
    (
        "multiverse1",
        "Voyageur des mondes",
        "Posséder un Moteur à multivers",
        AchievementCondition::OwnGenerator {
            index: 11,
            count: 1,
        },
    ),
    (
        "fivehundred",
        "Industriel",
        "500 exemplaires d'un même générateur",
        AchievementCondition::SameGenerator(500),
    ),
    (
        "lab1",
        "Premier chercheur",
        "Terminer une recherche au Laboratoire",
        AchievementCondition::LabResearch(1),
    ),
    (
        "lab5",
        "Chercheur assidu",
        "Terminer 5 recherches au Laboratoire",
        AchievementCondition::LabResearch(5),
    ),
    (
        "nova25",
        "Éternel retour",
        "Déclencher 25 Supernovas",
        AchievementCondition::Supernovas(25),
    ),
    (
        "key1",
        "Passe-muraille",
        "Obtenir une Clé d'univers",
        AchievementCondition::UniverseKeys(1),
    ),
    (
        "key5",
        "Voyageur des mondes",
        "Obtenir 5 Clés d'univers",
        AchievementCondition::UniverseKeys(5),
    ),
    (
        "key10",
        "Trousseau cosmique",
        "Obtenir 10 Clés d'univers",
        AchievementCondition::UniverseKeys(10),
    ),
    (
        "keyall",
        "Maître du multivers",
        "Obtenir les 15 Clés d'univers",
        AchievementCondition::UniverseKeys(15),
    ),
    (
        "bang1",
        "Que la lumière soit",
        "Déclencher un Big Bang",
        AchievementCondition::BigBangs(1),
    ),
    (
        "crunch250",
        "Respiration de l'univers",
        "Déclencher 250 Big Crunch",
        AchievementCondition::Crunches(250),
    ),
    (
        "bang5",
        "Créateur en série",
        "Déclencher 5 Big Bang",
        AchievementCondition::BigBangs(5),
    ),
    (
        "bang10",
        "Atelier de mondes",
        "Déclencher 10 Big Bang",
        AchievementCondition::BigBangs(10),
    ),
    (
        "attractor1",
        "Premier frémissement",
        "Achever une étape du Grand Attracteur",
        AchievementCondition::AttractorStages(1),
    ),
    (
        "attractor6",
        "Le vide se courbe",
        "Achever 6 étapes du Grand Attracteur",
        AchievementCondition::AttractorStages(6),
    ),
    (
        "laball",
        "Laboratoire complet",
        "Terminer toutes les recherches du Laboratoire",
        AchievementCondition::LabResearch(LAB.len()),
    ),
    (
        "forgeall",
        "Genèse",
        "Forger les 3 générateurs primordiaux",
        AchievementCondition::Forged(3),
    ),
    (
        "attractor",
        "Fin de l'Acte II",
        "Éveiller le Grand Attracteur",
        AchievementCondition::AttractorStages(7),
    ),
    (
        "exp1",
        "Premier voyage",
        "Envoyer une flotte en expédition",
        AchievementCondition::Expeditions(1),
    ),
    (
        "relic1",
        "Archéologue",
        "Trouver une relique",
        AchievementCondition::Relics(1),
    ),
    (
        "exp10",
        "Armateur",
        "Lancer 10 expéditions",
        AchievementCondition::Expeditions(10),
    ),
    (
        "exp25",
        "Flotte marchande",
        "Lancer 25 expéditions",
        AchievementCondition::Expeditions(25),
    ),
    (
        "event1",
        "Diplomate cosmique",
        "Répondre à un événement cosmique",
        AchievementCondition::CosmicEvents(1),
    ),
    (
        "event5",
        "Oreille attentive",
        "Répondre à 5 événements cosmiques",
        AchievementCondition::CosmicEvents(5),
    ),
    (
        "map10",
        "Cartographe",
        "Explorer 10 systèmes de la Carte stellaire",
        AchievementCondition::Explored(10),
    ),
    (
        "relic8",
        "Cabinet de curiosités",
        "Réunir 8 reliques différentes",
        AchievementCondition::Relics(8),
    ),
    (
        "shard10",
        "Poussière de reliques",
        "Obtenir 10 Éclats",
        AchievementCondition::Shards(10),
    ),
    (
        "bang25",
        "Démiurge",
        "Déclencher 25 Big Bang",
        AchievementCondition::BigBangs(25),
    ),
    (
        "mapall",
        "Atlas complet",
        "Explorer tous les systèmes de la Carte stellaire",
        AchievementCondition::Explored(24),
    ),
    (
        "relicset",
        "Panoplie",
        "Activer le bonus d'un ensemble de reliques",
        AchievementCondition::RelicSet,
    ),
    (
        "event10",
        "Maître des dilemmes",
        "Répondre à 10 événements cosmiques",
        AchievementCondition::CosmicEvents(10),
    ),
    (
        "relic_epic",
        "Pièce de musée",
        "Posséder une relique épique",
        AchievementCondition::RelicRarity(2),
    ),
    (
        "exp50",
        "Grande flotte",
        "Lancer 50 expéditions",
        AchievementCondition::Expeditions(50),
    ),
    (
        "event25",
        "Conseiller des étoiles",
        "Répondre à 25 événements cosmiques",
        AchievementCondition::CosmicEvents(25),
    ),
    (
        "relicall",
        "Musée du cosmos",
        "Réunir les 16 reliques",
        AchievementCondition::Relics(16),
    ),
    (
        "converge",
        "Convergence",
        "Achever la Convergence et terminer l'Acte III",
        AchievementCondition::Converged,
    ),
    (
        "mega1",
        "Premier chantier cosmique",
        "Bâtir une mégastructure",
        AchievementCondition::Structures(1),
    ),
    (
        "exotic100",
        "Alchimiste",
        "Gagner 100 de matière exotique au total",
        AchievementCondition::ExoticTotal(100.0),
    ),
    (
        "mega5",
        "Chantier ouvert",
        "Bâtir 5 mégastructures",
        AchievementCondition::Structures(5),
    ),
    (
        "daily7",
        "Fidèle au rendez-vous",
        "Terminer 7 Défis du jour",
        AchievementCondition::DailyWins(7),
    ),
    (
        "core",
        "Cœur battant",
        "Bâtir le Cœur stellaire",
        AchievementCondition::CoreBuilt,
    ),
    (
        "mega10",
        "Ville-étoile",
        "Bâtir 10 mégastructures",
        AchievementCondition::Structures(10),
    ),
    (
        "relic_legend",
        "Trésor légendaire",
        "Posséder une relique légendaire",
        AchievementCondition::RelicRarity(3),
    ),
    (
        "mega20",
        "Architecte des mondes",
        "Bâtir 20 mégastructures",
        AchievementCondition::Structures(20),
    ),
    (
        "crunch1000",
        "Battement éternel",
        "Déclencher 1 000 Big Crunch",
        AchievementCondition::Crunches(1_000),
    ),
    (
        "bang80",
        "Mille univers",
        "Déclencher 80 Big Bang",
        AchievementCondition::BigBangs(80),
    ),
    (
        "exotic500",
        "Forge de l'impossible",
        "Gagner 500 de matière exotique au total",
        AchievementCondition::ExoticTotal(500.0),
    ),
    (
        "awaken",
        "Le Cosmos vivant",
        "Éveiller le Cosmos et terminer l'Acte IV",
        AchievementCondition::Awakened,
    ),
    (
        "genesis1",
        "Nouvelle Genèse",
        "Déclencher une Genèse",
        AchievementCondition::Genesis(1),
    ),
    (
        "genesis_fast",
        "Genèse éclair",
        "Terminer une partie par une Genèse en moins de 30 h de jeu",
        AchievementCondition::GenesisWithin(30.0 * 3600.0),
    ),
    (
        "genesis3",
        "Cycle des mondes",
        "Déclencher 3 Genèses",
        AchievementCondition::Genesis(3),
    ),
    (
        "genesis5",
        "Démiurge",
        "Déclencher 5 Genèses",
        AchievementCondition::Genesis(5),
    ),
    (
        "genesis10",
        "Éternel recommencement",
        "Déclencher 10 Genèses",
        AchievementCondition::Genesis(10),
    ),
];

/// Arbre de la Genèse : (clé, nom, description, branche, coût en Étincelles,
/// Genèses nécessaires, effet). Démarrage, raccourcis et temps dès la première
/// Genèse ; la puissance à partir de la deuxième, puis de la troisième.
#[allow(clippy::type_complexity)]
const GENESIS: [(&str, &str, &str, GenesisBranch, u32, u32, GenesisEffect); 13] = [
    (
        "gen_autobuy",
        "Automate inné",
        "L'achat automatique existe dès le départ et survit à tous les prestiges",
        GenesisBranch::Start,
        5,
        1,
        GenesisEffect::AutoBuy,
    ),
    (
        "gen_autonova",
        "Nova réflexe",
        "La Supernova automatique est déjà recherchée au départ",
        GenesisBranch::Start,
        5,
        1,
        GenesisEffect::AutoSupernova,
    ),
    (
        "gen_particles",
        "Particules originelles",
        "3 particules primordiales dès le départ",
        GenesisBranch::Start,
        15,
        1,
        GenesisEffect::Particles(crate::genesis::GENESIS_PARTICLES),
    ),
    (
        "gen_attractor",
        "Chantier perpétuel",
        "Les étapes du Grand Attracteur s'enchaînent seules, même jeu fermé",
        GenesisBranch::Start,
        10,
        1,
        GenesisEffect::AutoAttractor,
    ),
    (
        "gen_lab",
        "Laboratoire ancestral",
        "Les 5 recherches les moins chères sont faites dès le départ",
        GenesisBranch::Shortcuts,
        25,
        1,
        GenesisEffect::Laboratory(5),
    ),
    (
        "gen_keys",
        "Trousseau gardé",
        "Les Clés des cinq univers faciles restent acquises",
        GenesisBranch::Shortcuts,
        30,
        1,
        GenesisEffect::EasyKeys,
    ),
    (
        "gen_map",
        "Carte gravée",
        "La Carte stellaire et ses systèmes explorés sont gardés",
        GenesisBranch::Shortcuts,
        15,
        1,
        GenesisEffect::StarMap,
    ),
    (
        "gen_relics",
        "Reliquaire",
        "Les reliques et les Éclats sont gardés",
        GenesisBranch::Shortcuts,
        20,
        1,
        GenesisEffect::Relics,
    ),
    (
        "gen_exotic",
        "Forge exotique",
        "Matière exotique produite ×3",
        GenesisBranch::Shortcuts,
        25,
        1,
        GenesisEffect::Exotic(3.0),
    ),
    (
        "gen_time",
        "Sablier d'origine",
        "Toutes les attentes en temps réel −25 %",
        GenesisBranch::Time,
        20,
        1,
        GenesisEffect::Waits(0.75),
    ),
    (
        "gen_offline",
        "Veille cosmique",
        "Hors-ligne : +12 h de plafond et +25 % de gains",
        GenesisBranch::Time,
        25,
        1,
        GenesisEffect::Offline {
            hours: 12.0,
            rate: 0.25,
        },
    ),
    (
        "gen_prod",
        "Souffle créateur",
        "Production ×100 (à partir de la Genèse II)",
        GenesisBranch::Power,
        50,
        2,
        GenesisEffect::Production(100.0),
    ),
    (
        "gen_frag",
        "Mémoire des novas",
        "Fragments ×5 (à partir de la Genèse III)",
        GenesisBranch::Power,
        60,
        3,
        GenesisEffect::Fragments(5.0),
    ),
];

fn genesis_tree() -> Vec<GenesisNodeDef> {
    GENESIS
        .iter()
        .enumerate()
        .map(
            |(i, &(key, name, description, branch, cost, requires, effect))| GenesisNodeDef {
                id: GenesisNodeId(i),
                key,
                name,
                description,
                branch,
                cost,
                requires,
                effect,
            },
        )
        .collect()
}

/// Univers parallèles. Le premier est l'univers d'origine (règles normales),
/// puis cinq faciles, cinq moyens et cinq difficiles : plus l'univers est dur,
/// plus sa Clé rapporte.
fn universes() -> Vec<UniverseDef> {
    let n = UniverseRules::NORMAL;
    let goal = |crunches, supernovas| KeyGoal {
        crunches,
        supernovas,
    };
    let defs = [
        (
            "origin",
            "Univers d'origine",
            "Les règles habituelles",
            '✦',
            Tier::Origin,
            n,
            goal(0, 0),
            "",
            None,
            "",
        ),
        (
            "breeze",
            "Brise stellaire",
            "Clics ×5 · production ×0,8",
            '≈',
            Tier::Easy,
            UniverseRules {
                click: 5.0,
                production: 0.8,
                ..n
            },
            goal(1, 0),
            "Clé de la brise",
            Some(KeyReward::Click(2.0)),
            "Clics ×2 partout",
        ),
        (
            "calm",
            "Ciel calme",
            "Aucune comète · production ×1,5",
            '◊',
            Tier::Easy,
            UniverseRules {
                no_comets: true,
                production: 1.5,
                ..n
            },
            goal(1, 0),
            "Clé du calme",
            Some(KeyReward::Production(1.25)),
            "Production +25 % partout",
        ),
        (
            "time",
            "Temps dilaté",
            "Production ×0,5 en jeu · hors-ligne ×4",
            '○',
            Tier::Easy,
            UniverseRules {
                production: 0.5,
                offline: 4.0,
                ..n
            },
            goal(1, 12),
            "Clé du temps",
            Some(KeyReward::Offline {
                factor: 1.5,
                extra_cap_secs: 12.0 * 3600.0,
            }),
            "Hors-ligne ×1,5 et +12 h de plafond partout",
        ),
        (
            "swarm",
            "Nuée",
            "Comètes 5× plus fréquentes · tempêtes 2× plus courtes",
            '✶',
            Tier::Easy,
            UniverseRules {
                comet_interval: 0.2,
                storm_duration: 0.5,
                ..n
            },
            goal(1, 12),
            "Clé des comètes",
            Some(KeyReward::Comets {
                shower: 1.25,
                rare: 1.25,
            }),
            "Pluie d'étoiles +25 %, comètes rares ×1,25 partout",
        ),
        (
            "tide",
            "Marée lente",
            "Paliers ×1,5 au lieu de ×2 · générateurs 2× moins chers",
            '∞',
            Tier::Easy,
            UniverseRules {
                milestone: 1.5,
                cost: 0.5,
                ..n
            },
            goal(2, 0),
            "Clé des marées",
            Some(KeyReward::GeneratorDiscount(0.9)),
            "Générateurs 10 % moins chers partout",
        ),
        (
            "gravity",
            "Gravité forte",
            "Générateurs ×2 plus chers · production ×4",
            '●',
            Tier::Medium,
            UniverseRules {
                cost: 2.0,
                production: 4.0,
                ..n
            },
            goal(8, 15),
            "Clé de gravité",
            Some(KeyReward::GeneratorDiscount(0.75)),
            "Générateurs 25 % moins chers partout",
        ),
        (
            "desert",
            "Désert",
            "Aucune amélioration · production ×10",
            '◇',
            Tier::Medium,
            UniverseRules {
                production: 10.0,
                no_upgrades: true,
                ..n
            },
            goal(10, 0),
            "Clé des sables",
            Some(KeyReward::Production(2.0)),
            "Production ×2 partout",
        ),
        (
            "sealed",
            "Atelier scellé",
            "Atelier et Constellations sans effet · fragments ×2",
            '▣',
            Tier::Medium,
            UniverseRules {
                no_atelier: true,
                fragments: 2.0,
                ..n
            },
            goal(10, 0),
            "Clé de l'Atelier",
            Some(KeyReward::PerkDiscount(0.75)),
            "Atelier 25 % moins cher partout",
        ),
        (
            "mist",
            "Brume noire",
            "Matière noire affaiblie : ×1,5 par Big Crunch au lieu de ×2",
            '▒',
            Tier::Medium,
            UniverseRules {
                dark_matter: 0.5,
                ..n
            },
            goal(12, 0),
            "Clé de la brume",
            Some(KeyReward::DarkMatter(1.1)),
            "Matière noire ×2,2 par Big Crunch au lieu de ×2",
        ),
        (
            "echo",
            "Écho",
            "Big Crunch dès 8 Supernovas · fragments ×0,5",
            '◎',
            Tier::Medium,
            UniverseRules {
                crunch_supernovas: Some(8),
                fragments: 0.5,
                ..n
            },
            goal(12, 12),
            "Clé de l'écho",
            Some(KeyReward::CrunchSupernovas(9)),
            "Big Crunch dès 9 Supernovas partout",
        ),
        (
            "entropy",
            "Entropie",
            "Production −1 %/min dans chaque cycle · une Supernova par minute au plus · fragments ×3",
            '◈',
            Tier::Hard,
            UniverseRules {
                fragments: 3.0,
                entropy_per_min: 0.01,
                nova_cooldown: 60.0,
                ..n
            },
            goal(12, 20),
            "Clé de l'entropie",
            Some(KeyReward::Fragments(2.0)),
            "Fragments ×2 partout",
        ),
        (
            "void",
            "Vide",
            "Seuls les 5 premiers générateurs existent · particules primordiales sans effet",
            '╳',
            Tier::Hard,
            UniverseRules {
                max_generators: Some(5),
                no_particles: true,
                ..n
            },
            goal(15, 0),
            "Clé du vide",
            Some(KeyReward::Production(3.0)),
            "Production ×3 partout",
        ),
        (
            "silence",
            "Silence",
            "Aucun automatisme (ni achat automatique ni Laboratoire) · une Supernova par minute au plus",
            '·',
            Tier::Hard,
            UniverseRules {
                no_automation: true,
                nova_cooldown: 60.0,
                ..n
            },
            goal(15, 20),
            "Clé du silence",
            Some(KeyReward::DarkMatter(1.5)),
            "Matière noire ×2,5 par Big Crunch au lieu de ×2",
        ),
        (
            "frost",
            "Givre",
            "Production ×0,25 · aucun gain hors-ligne · matière noire sans effet",
            '◉',
            Tier::Hard,
            UniverseRules {
                production: 0.25,
                offline: 0.0,
                dark_matter: 0.0,
                ..n
            },
            goal(20, 0),
            "Clé du givre",
            Some(KeyReward::Particles(1)),
            "+1 particule primordiale à chaque Big Bang",
        ),
        (
            "abyss",
            "Abîme",
            "Générateurs ×10 plus chers · aucune amélioration · une Supernova toutes les 90 s au plus",
            '▼',
            Tier::Hard,
            UniverseRules {
                cost: 10.0,
                no_upgrades: true,
                nova_cooldown: 90.0,
                ..n
            },
            goal(25, 15),
            "Clé de l'abîme",
            Some(KeyReward::Production(5.0)),
            "Production ×5 partout",
        ),
    ];
    defs.into_iter()
        .enumerate()
        .map(
            |(
                i,
                (
                    key,
                    name,
                    rules_text,
                    symbol,
                    tier,
                    rules,
                    key_goal,
                    key_name,
                    key_reward,
                    reward_text,
                ),
            )| {
                UniverseDef {
                    id: UniverseId(i),
                    key,
                    name,
                    rules_text,
                    symbol,
                    tier,
                    rules,
                    key_goal,
                    key_name,
                    key_reward,
                    reward_text,
                }
            },
        )
        .collect()
}

const H: f64 = 3600.0;

/// Laboratoire : (clé, nom, description, symbole, coût en matière noire,
/// durée de recherche, prérequis, effet). Durée totale : 86 h.
#[allow(clippy::type_complexity)]
const LAB: [(&str, &str, &str, char, u32, f64, Option<&str>, LabEffect); 15] = [
    (
        "lab_comet_net",
        "Filet à comètes",
        "Capture toute seule les comètes normales (les rares restent pour toi)",
        '●',
        1,
        0.5 * H,
        None,
        LabEffect::CometNet,
    ),
    (
        "lab_click",
        "Toucher du vide",
        "+5 % de la prod/s à chaque récolte manuelle",
        '•',
        1,
        0.5 * H,
        None,
        LabEffect::Click(0.05),
    ),
    (
        "lab_autoconst",
        "Constellations automatiques",
        "Dépense les fragments libres en Constellations, la moins chère d'abord",
        '★',
        1,
        0.5 * H,
        None,
        LabEffect::AutoConstellations,
    ),
    (
        "lab_prod1",
        "Densité I",
        "Production ×2",
        '▲',
        1,
        0.5 * H,
        None,
        LabEffect::Production(2.0),
    ),
    (
        "lab_autonova",
        "Supernova automatique",
        "Déclenche la Supernova dès qu'elle double tes fragments (5 minimum)",
        '✦',
        2,
        H,
        None,
        LabEffect::AutoSupernova,
    ),
    (
        "lab_frag",
        "Écho stellaire",
        "+50 % de fragments à chaque Supernova",
        '◆',
        2,
        H,
        None,
        LabEffect::Fragments(1.5),
    ),
    (
        "lab_keep_atelier",
        "Mémoire de l'Atelier",
        "L'Atelier stellaire est conservé après un Big Crunch",
        '◇',
        2,
        H,
        None,
        LabEffect::KeepAtelier,
    ),
    (
        "lab_offline",
        "Horizon des événements",
        "Hors-ligne : production à 100 %, jusqu'à 48 h",
        '○',
        1,
        0.5 * H,
        None,
        LabEffect::Offline {
            rate: 1.0,
            cap_secs: 48.0 * H,
        },
    ),
    (
        "lab_keep_challenges",
        "Défis gravés",
        "Les Défis réussis sont conservés après un Big Crunch",
        '◈',
        2,
        H,
        None,
        LabEffect::KeepChallenges,
    ),
    (
        "lab_rare",
        "Aimant d'ombre",
        "Comètes dorées et noires deux fois plus fréquentes",
        '◎',
        2,
        H,
        None,
        LabEffect::RareComets(2.0),
    ),
    (
        "lab_head_start",
        "Départ lancé",
        "Chaque Big Crunch démarre avec 3 Supernovas déjà faites",
        '✶',
        3,
        10.0 * H,
        None,
        LabEffect::HeadStart(3),
    ),
    (
        "lab_prod2",
        "Densité II",
        "Production ×3 (en plus de Densité I)",
        '▲',
        3,
        12.0 * H,
        Some("lab_prod1"),
        LabEffect::Production(3.0),
    ),
    (
        "lab_autocrunch",
        "Effondrement automatique",
        "Déclenche le Big Crunch dès qu'il est possible, dans l'univers en cours (jamais pendant un Défi)",
        '✶',
        3,
        6.0 * H,
        None,
        LabEffect::AutoCrunch,
    ),
    (
        "lab_autobang",
        "Big Bang automatique",
        "Déclenche le Big Bang dès qu'il est possible, dans le même univers, une fois sa Clé obtenue et le premier Big Bang fait à la main",
        '✷',
        4,
        8.0 * H,
        Some("lab_autocrunch"),
        LabEffect::AutoBigBang,
    ),
    (
        "lab_time",
        "Horloge du vide",
        "Toutes les attentes en temps réel −30 % : recherches, Grand Attracteur, expéditions, Convergence, Éveil",
        '∞',
        2,
        H,
        None,
        LabEffect::WaitFactor(0.7),
    ),
];

/// Défis : (clé, nom, règle, récompense en clair, symbole, objectif,
/// Supernovas nécessaires, contrainte, récompense).
#[allow(clippy::type_complexity)]
const CHALLENGES: [(
    &str,
    &str,
    &str,
    &str,
    char,
    f64,
    u32,
    Restriction,
    ChallengeReward,
); 5] = [
    (
        "ch_noclick",
        "Doigts liés",
        "Aucune récolte manuelle",
        "Production ×1,25 pour toujours",
        '•',
        1e8,
        1,
        Restriction::NoClick,
        ChallengeReward::Production(1.25),
    ),
    (
        "ch_noupgrade",
        "Ascèse",
        "Aucune amélioration",
        "Améliorations 25 % moins chères",
        '▲',
        1e7,
        1,
        Restriction::NoUpgrades,
        ChallengeReward::UpgradeDiscount(0.75),
    ),
    (
        "ch_minimal",
        "Minimaliste",
        "Seulement les Sondes, Drones et Moissonneurs",
        "Sondes, Drones et Moissonneurs ×3",
        '◇',
        1e8,
        1,
        Restriction::OnlyFirstGenerators(3),
        ChallengeReward::EarlyGenerators {
            count: 3,
            factor: 3.0,
        },
    ),
    (
        "ch_nocomet",
        "Nuit noire",
        "Aucune comète",
        "Comètes 25 % plus fréquentes",
        '●',
        1e9,
        3,
        Restriction::NoComets,
        ChallengeReward::CometFrequency(0.75),
    ),
    (
        "ch_speed",
        "Course contre la montre",
        "Objectif en moins de 15 minutes",
        "+1 fragment à chaque Supernova",
        '★',
        1e8,
        5,
        Restriction::TimeLimit(15.0 * 60.0),
        ChallengeReward::BonusFragments(1.0),
    ),
];

/// Constellations : (clé, nom, description d'un niveau, symbole, coût de base,
/// croissance du coût, niveau max, effet par niveau).
#[allow(clippy::type_complexity)]
const CONSTELLATIONS: [(
    &str,
    &str,
    &str,
    char,
    f64,
    f64,
    Option<u32>,
    ConstellationEffect,
); 6] = [
    (
        "const_forge",
        "Le Forgeron",
        "+20 % de production par niveau",
        '▲',
        2.0,
        1.6,
        None,
        ConstellationEffect::Production(0.20),
    ),
    (
        "const_hand",
        "La Main",
        "+1 % de la prod/s par clic, par niveau",
        '•',
        1.0,
        1.5,
        None,
        ConstellationEffect::Click(0.01),
    ),
    (
        "const_comet",
        "La Comète",
        "Tempête solaire +1×, Pluie d'étoiles +25 %, par niveau",
        '●',
        2.0,
        1.7,
        Some(20),
        ConstellationEffect::Comets(0.25),
    ),
    (
        "const_hourglass",
        "Le Sablier",
        "+2 h de production hors-ligne par niveau",
        '○',
        1.0,
        1.5,
        Some(12),
        ConstellationEffect::OfflineHours(2.0),
    ),
    (
        "const_nova",
        "La Nova",
        "+10 % de fragments à chaque Supernova, par niveau",
        '★',
        5.0,
        2.0,
        None,
        ConstellationEffect::Fragments(0.10),
    ),
    (
        "const_builder",
        "Le Bâtisseur",
        "Générateurs 3 % moins chers par niveau",
        '◇',
        3.0,
        1.8,
        Some(15),
        ConstellationEffect::Discount(0.97),
    ),
];

/// Atelier stellaire : (clé, nom, description, symbole, coût en fragments, effet).
const PERKS: [(&str, &str, &str, char, f64, PerkEffect); 8] = [
    (
        "perk_start",
        "Héritage",
        "Chaque nouveau cycle commence avec 10 Sondes et 5 Drones",
        '✧',
        1.0,
        PerkEffect::StartingKit {
            probes: 10,
            drones: 5,
        },
    ),
    (
        "perk_click",
        "Poigne stellaire",
        "+2 % de la prod/s à chaque récolte manuelle",
        '•',
        1.0,
        PerkEffect::ClickBoost(0.02),
    ),
    (
        "perk_comet",
        "Aimant à comètes",
        "Les comètes passent 40 % plus souvent",
        '●',
        2.0,
        PerkEffect::CometMagnet(0.6),
    ),
    (
        "perk_storm",
        "Tempête prolongée",
        "Les tempêtes solaires durent 60 s au lieu de 30",
        '✦',
        2.0,
        PerkEffect::LongStorm(2.0),
    ),
    (
        "perk_discount",
        "Ingénierie frugale",
        "Tous les générateurs coûtent 20 % de moins",
        '◇',
        3.0,
        PerkEffect::GeneratorDiscount(0.8),
    ),
    (
        "perk_offline",
        "Résonance",
        "Hors-ligne : production à 100 % (au lieu de 50 %), jusqu'à 24 h",
        '○',
        3.0,
        PerkEffect::OfflineMastery {
            rate: 1.0,
            cap_secs: 24.0 * 3600.0,
        },
    ),
    (
        "perk_auto",
        "Automate",
        "Achète chaque seconde les améliorations abordables et le générateur le plus rentable, par lots du mode d'achat ([T] pour l'arrêter)",
        '▲',
        5.0,
        PerkEffect::AutoBuyer,
    ),
    (
        "perk_nova",
        "Nova dorée",
        "+50 % de fragments à chaque Supernova",
        '★',
        8.0,
        PerkEffect::RichNova(1.5),
    ),
];

/// Toutes les données statiques du jeu.
#[derive(Clone, Debug, PartialEq)]
pub struct Catalog {
    pub generators: Vec<GeneratorDef>,
    pub upgrades: Vec<UpgradeDef>,
    pub achievements: Vec<AchievementDef>,
    pub perks: Vec<PerkDef>,
    pub constellations: Vec<ConstellationDef>,
    pub challenges: Vec<ChallengeDef>,
    pub lab: Vec<LabDef>,
    pub universes: Vec<UniverseDef>,
    /// Étapes du Grand Attracteur, dans l'ordre de construction.
    pub attractor: Vec<AttractorStage>,
    /// Reliques (4 ensembles de 4).
    pub relics: Vec<RelicDef>,
    /// Événements cosmiques.
    pub events: Vec<CosmicEventDef>,
    pub genesis: Vec<GenesisNodeDef>,
}

impl Catalog {
    /// Construit le catalogue standard, de manière déterministe.
    pub fn standard() -> Self {
        let generators: Vec<GeneratorDef> = GENERATORS
            .iter()
            .enumerate()
            .map(
                |(i, &(name, plural, symbol, base_cost, base_prod))| GeneratorDef {
                    id: GeneratorId(i),
                    name,
                    plural,
                    symbol,
                    base_cost,
                    base_prod,
                    description: GENERATOR_FLAVORS.get(i).copied().unwrap_or(""),
                    unlock_supernovas: GENERATOR_UNLOCKS.get(i).copied().unwrap_or(0),
                    particle_cost: GENERATOR_PARTICLES.get(i).copied().unwrap_or(0),
                },
            )
            .collect();

        let mut upgrades = Vec::new();
        let mut push = |key: String,
                        name: String,
                        description: String,
                        flavor: &str,
                        cost,
                        requirement,
                        effect| {
            let id = UpgradeId(upgrades.len());
            upgrades.push(UpgradeDef {
                id,
                key,
                name,
                description,
                flavor: flavor.to_string(),
                cost,
                requirement,
                effect,
            });
        };

        for g in &generators {
            for (t, &(tier_name, count, cost_mult, factor)) in GENERATOR_TIERS.iter().enumerate() {
                push(
                    format!("gen{}_t{}", g.id.index(), t),
                    format!("{tier_name} · {}", g.plural),
                    format!("×{} production des {}", fmt_factor(factor), g.plural),
                    TIER_FLAVORS[t],
                    g.base_cost * cost_mult,
                    Requirement::GeneratorOwned {
                        generator: g.id,
                        count,
                    },
                    Effect::GeneratorMultiplier {
                        generator: g.id,
                        factor,
                    },
                );
            }
        }
        for (i, &(name, req, cost, factor)) in GLOBAL_UPGRADES.iter().enumerate() {
            push(
                format!("global_{i}"),
                name.to_string(),
                format!("×{} production globale", fmt_factor(factor)),
                GLOBAL_FLAVORS[i],
                cost,
                Requirement::TotalRun(req),
                Effect::GlobalMultiplier(factor),
            );
        }
        for (i, &(name, req, cost, pct)) in CLICK_UPGRADES.iter().enumerate() {
            push(
                format!("click_{i}"),
                name.to_string(),
                format!("+{}% de la prod/s par clic", (pct * 100.0).round()),
                CLICK_FLAVORS[i],
                cost,
                Requirement::TotalRun(req),
                Effect::ClickPercent(pct),
            );
        }
        let (name, req, cost) = HOLD_UPGRADE;
        push(
            "hold_0".to_string(),
            name.to_string(),
            format!(
                "Maintenir [Espace] : {} récoltes/s",
                (1.0 / balance::HOLD_HARVEST_INTERVAL).round()
            ),
            HOLD_FLAVOR,
            cost,
            Requirement::TotalRun(req),
            Effect::HoldHarvest,
        );

        let achievements = ACHIEVEMENTS
            .iter()
            .enumerate()
            .map(|(i, &(key, name, description, condition))| AchievementDef {
                id: AchievementId(i),
                key,
                name,
                description,
                condition,
            })
            .collect();

        let perks = PERKS
            .iter()
            .enumerate()
            .map(
                |(i, &(key, name, description, symbol, cost, effect))| PerkDef {
                    id: PerkId(i),
                    key,
                    name,
                    description,
                    symbol,
                    cost,
                    effect,
                },
            )
            .collect();

        let constellations = CONSTELLATIONS
            .iter()
            .enumerate()
            .map(
                |(i, &(key, name, description, symbol, base_cost, growth, max_level, effect))| {
                    ConstellationDef {
                        id: ConstellationId(i),
                        key,
                        name,
                        description,
                        symbol,
                        base_cost,
                        growth,
                        max_level,
                        effect,
                    }
                },
            )
            .collect();

        let challenges = CHALLENGES
            .iter()
            .enumerate()
            .map(
                |(
                    i,
                    &(
                        key,
                        name,
                        rule,
                        reward_text,
                        symbol,
                        goal,
                        unlock_supernovas,
                        restriction,
                        reward,
                    ),
                )| ChallengeDef {
                    id: ChallengeId(i),
                    key,
                    name,
                    rule,
                    reward_text,
                    symbol,
                    goal,
                    unlock_supernovas,
                    restriction,
                    reward,
                },
            )
            .collect();

        let lab = LAB
            .iter()
            .enumerate()
            .map(
                |(i, &(key, name, description, symbol, cost, research_secs, requires, effect))| {
                    LabDef {
                        id: LabId(i),
                        key,
                        name,
                        description,
                        symbol,
                        cost,
                        research_secs,
                        requires,
                        effect,
                    }
                },
            )
            .collect();

        Catalog {
            generators,
            upgrades,
            achievements,
            perks,
            constellations,
            challenges,
            lab,
            universes: universes(),
            relics: RELICS
                .iter()
                .enumerate()
                .map(|(i, &(key, name, set, effect, flavor))| RelicDef {
                    id: RelicId(i),
                    key,
                    name,
                    set,
                    effect,
                    flavor,
                })
                .collect(),
            events: crate::cosmic::catalog(),
            genesis: genesis_tree(),
            attractor: ATTRACTOR
                .iter()
                .enumerate()
                .map(
                    |(index, &(name, description, cost, hours, effect))| AttractorStage {
                        index,
                        name,
                        description,
                        cost,
                        build_secs: hours * 3600.0,
                        effect,
                    },
                )
                .collect(),
        }
    }

    pub fn generator(&self, id: GeneratorId) -> Option<&GeneratorDef> {
        self.generators.get(id.index())
    }

    pub fn upgrade(&self, id: UpgradeId) -> Option<&UpgradeDef> {
        self.upgrades.get(id.index())
    }

    pub fn achievement(&self, id: AchievementId) -> Option<&AchievementDef> {
        self.achievements.get(id.index())
    }

    pub fn upgrade_by_key(&self, key: &str) -> Option<UpgradeId> {
        self.upgrades.iter().find(|u| u.key == key).map(|u| u.id)
    }

    pub fn perk(&self, id: PerkId) -> Option<&PerkDef> {
        self.perks.get(id.index())
    }

    pub fn relic(&self, id: RelicId) -> Option<&RelicDef> {
        self.relics.get(id.index())
    }

    pub fn relic_by_key(&self, key: &str) -> Option<RelicId> {
        self.relics.iter().find(|r| r.key == key).map(|r| r.id)
    }

    pub fn attractor_stage(&self, index: usize) -> Option<&AttractorStage> {
        self.attractor.get(index)
    }

    pub fn universe(&self, id: UniverseId) -> Option<&UniverseDef> {
        self.universes.get(id.index())
    }

    pub fn universe_by_key(&self, key: &str) -> Option<UniverseId> {
        self.universes.iter().find(|u| u.key == key).map(|u| u.id)
    }

    pub fn genesis_node(&self, id: GenesisNodeId) -> Option<&GenesisNodeDef> {
        self.genesis.get(id.index())
    }

    pub fn genesis_by_key(&self, key: &str) -> Option<GenesisNodeId> {
        self.genesis.iter().find(|n| n.key == key).map(|n| n.id)
    }

    pub fn lab_node(&self, id: LabId) -> Option<&LabDef> {
        self.lab.get(id.index())
    }

    pub fn lab_by_key(&self, key: &str) -> Option<LabId> {
        self.lab.iter().find(|l| l.key == key).map(|l| l.id)
    }

    pub fn challenge(&self, id: ChallengeId) -> Option<&ChallengeDef> {
        self.challenges.get(id.index())
    }

    pub fn challenge_by_key(&self, key: &str) -> Option<ChallengeId> {
        self.challenges.iter().find(|c| c.key == key).map(|c| c.id)
    }

    pub fn constellation(&self, id: ConstellationId) -> Option<&ConstellationDef> {
        self.constellations.get(id.index())
    }

    pub fn constellation_by_key(&self, key: &str) -> Option<ConstellationId> {
        self.constellations
            .iter()
            .find(|c| c.key == key)
            .map(|c| c.id)
    }

    pub fn perk_by_key(&self, key: &str) -> Option<PerkId> {
        self.perks.iter().find(|p| p.key == key).map(|p| p.id)
    }

    pub fn achievement_by_key(&self, key: &str) -> Option<AchievementId> {
        self.achievements
            .iter()
            .find(|a| a.key == key)
            .map(|a| a.id)
    }
}

fn fmt_factor(f: f64) -> String {
    if f.fract() == 0.0 {
        format!("{}", f as i64)
    } else {
        format!("{f}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_sizes_and_keys() {
        let c = Catalog::standard();
        assert_eq!(c.generators.len(), 15);
        assert_eq!(c.upgrades.len(), 15 * 4 + 4 + 3 + 1);
        assert_eq!(c.generators.iter().filter(|g| g.is_primordial()).count(), 3);
        assert_eq!(c.attractor.len(), 7);
        let hours: f64 = c.attractor.iter().map(|s| s.build_secs).sum::<f64>() / 3600.0;
        assert_eq!(hours, 54.0, "≈ 2 jours et quart de construction");
        let cost: u32 = c.attractor.iter().map(|s| s.cost).sum();
        assert_eq!(cost, 23);
        assert!(c.upgrade_by_key("hold_0").is_some());
        assert_eq!(c.achievements.len(), 88);
        assert_eq!(c.genesis.len(), 13);
        assert_eq!(c.events.len(), 20);
        assert_eq!(c.relics.len(), 16);
        assert_eq!(c.universes.len(), 16);
        assert_eq!(
            c.universes
                .iter()
                .filter(|u| u.key_reward.is_some())
                .count(),
            15
        );
        // Trois niveaux de cinq, du plus facile au plus dur.
        for (tier, range) in [
            (crate::Tier::Easy, 1..6),
            (crate::Tier::Medium, 6..11),
            (crate::Tier::Hard, 11..16),
        ] {
            assert!(c.universes[range].iter().all(|u| u.tier == tier));
        }
        let goals: Vec<u32> = c.universes.iter().map(|u| u.key_goal.crunches).collect();
        assert!(goals.windows(2).all(|w| w[0] <= w[1]), "{goals:?}");
        assert_eq!(c.lab.len(), 15);
        let hours: f64 = c.lab.iter().map(|l| l.research_secs).sum::<f64>() / 3600.0;
        assert_eq!(hours, 44.5, "≈ 2 jours de recherches");
        let cost: u32 = c.lab.iter().map(|l| l.cost).sum();
        assert_eq!(cost, 30);
        assert_eq!(c.challenges.len(), 5);
        assert_eq!(c.constellations.len(), 6);
        assert_eq!(c.generators[11].unlock_supernovas, 15);
        assert_eq!(c.perks.len(), 8);
        assert!(c.perk_by_key("perk_auto").is_some());
        assert!(c.upgrade_by_key("gen3_t2").is_some());
        assert!(c.upgrade_by_key("global_1").is_some());
        assert!(c.upgrade_by_key("click_0").is_some());
        assert!(c.achievement_by_key("prod1m").is_some());
        let mut keys: Vec<_> = c.upgrades.iter().map(|u| u.key.clone()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), c.upgrades.len(), "clés uniques");
    }

    #[test]
    fn upgrade_names_and_descriptions() {
        let c = Catalog::standard();
        let u = &c.upgrades[0];
        assert_eq!(u.name, "Alliage renforcé · Sondes");
        assert_eq!(u.description, "×2 production des Sondes");
        assert_eq!(u.cost, 15.0 * 15.0);
        let g = c.upgrade(c.upgrade_by_key("global_0").unwrap()).unwrap();
        assert_eq!(g.description, "×1.5 production globale");
    }

    #[test]
    fn everything_is_described() {
        let c = Catalog::standard();
        assert!(c.generators.iter().all(|g| !g.description.is_empty()));
        assert!(c
            .upgrades
            .iter()
            .all(|u| !u.flavor.is_empty() && !u.description.is_empty()));
        assert!(c.achievements.iter().all(|a| !a.description.is_empty()));
    }

    #[test]
    fn catalog_is_deterministic() {
        assert_eq!(Catalog::standard(), Catalog::standard());
    }
}
