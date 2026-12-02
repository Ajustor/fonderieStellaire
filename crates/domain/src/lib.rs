//! Couche domaine : règles du jeu pures et déterministes.
//!
//! Aucune dépendance externe, aucune I/O, aucune horloge, aucun aléa implicite :
//! le temps écoulé (`dt`) et les tirages aléatoires arrivent en paramètre.

pub mod achievement;
pub mod antibot;
pub mod catalog;
pub mod challenge;
pub mod comet;
pub mod constellation;
pub mod cosmic;
pub mod cosmos;
pub mod daily;
pub mod economy;
pub mod events;
pub mod generator;
pub mod genesis;
pub mod lab;
pub mod megastructure;
pub mod perk;
pub mod prestige;
pub mod relic;
pub mod stardust;
pub mod starmap;
pub mod state;
pub mod universe;
pub mod upgrade;

pub use achievement::{AchievementCondition, AchievementContext, AchievementDef, AchievementId};
pub use antibot::{BotSignal, ClickMonitor};
pub use catalog::Catalog;
pub use challenge::{ChallengeDef, ChallengeId, ChallengeReward, Restriction};
pub use comet::{CometKind, CometReward, CometState};
pub use constellation::{ConstellationDef, ConstellationEffect, ConstellationId};
pub use cosmic::{Boost, BoostKind, CosmicEventDef, EventChoice, EventEffect};
pub use cosmos::{AttractorEffect, AttractorStage};
pub use events::{DomainEvent, PurchaseTarget, RelicOutcome};
pub use generator::{BuyMode, GeneratorDef, GeneratorId};
pub use genesis::{GenesisArchive, GenesisBranch, GenesisEffect, GenesisNodeDef, GenesisNodeId};
pub use lab::{LabDef, LabEffect, LabId};
pub use megastructure::{GridEffects, StructureKind};
pub use perk::{PerkDef, PerkEffect, PerkId};
pub use relic::{RelicDef, RelicEffect, RelicId, RelicSet};
pub use stardust::Stardust;
pub use starmap::{StarMap, StarSystem, SystemKind};
pub use state::GameState;
pub use universe::{KeyGoal, KeyReward, Tier, UniverseDef, UniverseId, UniverseRules};
pub use upgrade::{Effect, Requirement, UpgradeDef, UpgradeId};
