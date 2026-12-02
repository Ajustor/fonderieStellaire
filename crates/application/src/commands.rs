use domain::{ChallengeId, ConstellationId, GeneratorId, LabId, PerkId, UniverseId, UpgradeId};

/// Intentions de jeu envoyées par la présentation au [`crate::GameService`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Harvest,
    /// Récolte issue d'une touche maintenue (nécessite « Récolte continue »).
    HarvestHeld,
    BuyGenerator(GeneratorId),
    BuyUpgrade(UpgradeId),
    CycleBuyMode,
    CatchComet,
    Supernova,
    Save,
    ToggleReducedEffects,
    /// Masque ou réaffiche les annonces d'achats et de déblocages.
    ToggleQuietToasts,
    /// Rappels du téléphone pendant l'absence (Android).
    ToggleReminders,
    /// Achète toutes les améliorations abordables.
    BuyAllUpgrades,
    /// Achat à l'Atelier stellaire.
    BuyPerk(PerkId),
    /// Active / arrête l'automate d'achat.
    ToggleAutoBuy,
    /// Active / arrête l'achat automatique des améliorations.
    ToggleAutoBuyUpgrades,
    /// Un niveau de Constellation.
    BuyConstellation(ConstellationId),
    /// Lance un Défi (relance le cycle).
    StartChallenge(ChallengeId),
    /// Abandonne le Défi en cours.
    AbandonChallenge,
    /// Big Crunch (dans l'univers en cours).
    BigCrunch,
    /// Lance une recherche au Laboratoire.
    StartResearch(LabId),
    /// Met en pause / relance un automatisme du Laboratoire.
    ToggleLab(LabId),
    /// Clics automatiques détectés par l'interface.
    ReportBot(domain::BotSignal),
    /// Nouvelle Genèse (après l'Éveil du Cosmos).
    Genesis,
    /// Achète un nœud de l'Arbre de la Genèse.
    BuyGenesisNode(domain::GenesisNodeId),
    /// Big Bang vers un univers : les Big Crunch repartent de zéro contre des
    /// particules, l'univers règle tout le cycle suivant.
    BigBang(UniverseId),
    /// Forge un générateur primordial.
    Forge(GeneratorId),
    /// Lance la prochaine étape du Grand Attracteur.
    BuildAttractor,
    /// Images par seconde : 30 → 60 → 20 → 15 → 30.
    CycleFrameRate,
    /// Sons : activés ↔ coupés.
    ToggleSound,
    /// Volume des sons : 20 → 40 → 60 → 80 → 100 → 20 %.
    CycleVolume,
    /// Efface la partie et repart de zéro (les réglages sont gardés).
    NewGame,
    /// Envoie une flotte explorer un système de la Carte stellaire.
    LaunchExpedition(usize),
    /// Équipe ou range une relique.
    ToggleRelic(domain::RelicId),
    /// Répond à l'événement cosmique en attente (index du choix).
    ResolveEvent(usize),
    /// Lance la Convergence.
    StartConvergence,
    /// Active / coupe le pilote automatique des flottes.
    ToggleAutoFleets,
    /// Couleurs : normales → daltonien → contraste élevé.
    CycleColorMode,
    /// Bâtit une mégastructure sur une case.
    PlaceStructure(usize, domain::StructureKind),
    /// Démolit la mégastructure d'une case.
    Demolish(usize),
    /// Lance le Défi du jour (univers de poche, 10 minutes).
    StartDaily,
    /// Termine le Défi du jour maintenant (le score compte).
    EndDaily,
    /// Lance l'Éveil du Cosmos.
    StartAwakening,
}
