//! Acte III : les Événements cosmiques. De temps en temps, un dilemme se
//! présente ; chaque choix a ses conséquences, parfois risquées, souvent
//! temporaires. Et la Convergence, le grand final de l'Acte III.

/// Conséquence d'un choix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventEffect {
    Nothing,
    /// Production multipliée pendant un temps.
    Production {
        factor: f64,
        hours: f64,
    },
    /// Fragments multipliés pendant un temps.
    Fragments {
        factor: f64,
        hours: f64,
    },
    /// Des heures de production d'un coup.
    Stardust {
        hours: f64,
    },
    /// Une relique au hasard (rareté selon `danger`).
    Relic {
        danger: u8,
    },
    /// Les flottes en route parcourent d'un coup une part de leur trajet.
    FleetHaste(f64),
    /// Un Éclat (+1 % de production).
    Shard,
    /// Une part de la poussière actuelle est perdue.
    LoseStardust(f64),
    /// Une part de la poussière contre une relique rare.
    BuyRelic(f64),
    /// Des heures de matière exotique d'un coup (au moins
    /// [`EXOTIC_EVENT_FLOOR`] par heure, même sans grille).
    Exotic {
        hours: f64,
    },
}

/// Matière exotique par heure comptée au minimum par [`EventEffect::Exotic`].
pub const EXOTIC_EVENT_FLOOR: f64 = 5.0;

/// Un choix : son libellé, son effet, et s'il est risqué, sa chance de
/// réussir et ce qui arrive sinon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventChoice {
    pub label: &'static str,
    pub effect: EventEffect,
    pub risk: Option<(f64, EventEffect)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CosmicEventDef {
    pub index: usize,
    pub key: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub choices: Vec<EventChoice>,
    /// Réservé à l'Acte IV (après la Convergence).
    pub after_convergence: bool,
}

/// Bonus temporaire en cours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoostKind {
    Production,
    Fragments,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boost {
    pub kind: BoostKind,
    pub factor: f64,
    /// Secondes restantes.
    pub left: f64,
}

/// Délai entre deux événements (secondes de jeu) : de 2 h à 4 h.
pub fn next_event_delay(roll: f64) -> f64 {
    (2.0 + 2.0 * roll.clamp(0.0, 1.0)) * 3600.0
}

/// Temps laissé pour répondre à un événement.
pub const EVENT_EXPIRY: f64 = 3600.0;
/// Durée de la Convergence (temps réel, même jeu fermé).
pub const CONVERGENCE_SECS: f64 = 24.0 * 3600.0;
/// Production après la Convergence.
pub const CONVERGENCE_PRODUCTION: f64 = 10.0;

/// Texte d'un effet, pour l'interface.
pub fn effect_text(e: EventEffect) -> String {
    let h = |x: f64| {
        if x >= 1.0 {
            format!("{} h", x.round() as i64)
        } else {
            format!("{} min", (x * 60.0).round() as i64)
        }
    };
    match e {
        EventEffect::Nothing => "rien ne se passe".to_string(),
        EventEffect::Production { factor, hours } if factor >= 1.0 => {
            format!("production ×{} pendant {}", fmt_factor(factor), h(hours))
        }
        EventEffect::Production { factor, hours } => {
            format!("production ×{} pendant {}", fmt_factor(factor), h(hours))
        }
        EventEffect::Fragments { factor, hours } => {
            format!("fragments ×{} pendant {}", fmt_factor(factor), h(hours))
        }
        EventEffect::Stardust { hours } => format!("{} de production d'un coup", h(hours)),
        EventEffect::Relic { .. } => "une relique".to_string(),
        EventEffect::FleetHaste(p) => format!(
            "les flottes en route avancent de {} % d'un coup",
            (p * 100.0).round() as i64
        ),
        EventEffect::Shard => "un Éclat (+1 % de production)".to_string(),
        EventEffect::LoseStardust(p) => {
            format!("perte de {} % de ta poussière", (p * 100.0).round() as i64)
        }
        EventEffect::BuyRelic(p) => format!(
            "une relique contre {} % de ta poussière",
            (p * 100.0).round() as i64
        ),
        EventEffect::Exotic { hours } => format!("{} de matière exotique d'un coup", h(hours)),
    }
}

fn fmt_factor(f: f64) -> String {
    if f.fract() == 0.0 {
        format!("{}", f as i64)
    } else {
        format!("{f}").replace('.', ",")
    }
}

/// Les événements possibles.
pub fn catalog() -> Vec<CosmicEventDef> {
    use EventEffect as E;
    let c = |label, effect, risk| EventChoice {
        label,
        effect,
        risk,
    };
    let defs = vec![
        (
            "civ_signal",
            "Un signal venu d'ailleurs",
            "Une civilisation inconnue émet un appel à l'aide, répété en boucle depuis des millénaires.",
            vec![
                c("Lui porter secours", E::Relic { danger: 2 }, None),
                c("Lui proposer un échange", E::Stardust { hours: 3.0 }, None),
                c("Ignorer l'appel", E::Nothing, None),
            ],
        ),
        (
            "plasma_storm",
            "Tempête de plasma",
            "Un front de plasma déferle sur la fonderie. On pourrait l'abriter… ou ouvrir grand les collecteurs.",
            vec![
                c("Mettre la fonderie à l'abri", E::Nothing, None),
                c(
                    "Récolter l'orage",
                    E::Production { factor: 3.0, hours: 1.0 },
                    Some((0.7, E::Production { factor: 0.5, hours: 1.0 })),
                ),
            ],
        ),
        (
            "giant_comet",
            "Une comète géante",
            "Une comète grande comme une lune frôle ton système, sa queue chargée de poussière.",
            vec![
                c("La capturer", E::Stardust { hours: 2.0 }, None),
                c("Suivre son sillage", E::Fragments { factor: 2.0, hours: 2.0 }, None),
            ],
        ),
        (
            "wreck",
            "Une épave ancienne",
            "Un vaisseau colossal dérive, éteint depuis des âges. Ses soutes sont peut-être encore pleines.",
            vec![
                c(
                    "Fouiller les soutes",
                    E::Relic { danger: 4 },
                    Some((0.6, E::Nothing)),
                ),
                c("Le démonter pour ses matériaux", E::Stardust { hours: 1.0 }, None),
            ],
        ),
        (
            "pulsar",
            "Un pulsar s'emballe",
            "Un pulsar voisin accélère son rythme. Ses battements pourraient cadencer toute la fonderie.",
            vec![
                c(
                    "Synchroniser la fonderie",
                    E::Production { factor: 2.0, hours: 2.0 },
                    None,
                ),
                c("Le laisser battre", E::Nothing, None),
            ],
        ),
        (
            "wormhole",
            "Un trou de ver",
            "Un trou de ver s'ouvre au bord de la carte, stable pour quelques instants seulement.",
            vec![
                c("Y engager les flottes", E::FleetHaste(0.5), None),
                c("Le refermer et garder l'énergie", E::Shard, None),
            ],
        ),
        (
            "merchant",
            "Le marchand d'étoiles",
            "Un marchand itinérant propose une relique… contre la moitié de ta poussière d'étoile.",
            vec![
                c("Accepter le marché", E::BuyRelic(0.5), None),
                c("Refuser poliment", E::Nothing, None),
            ],
        ),
        (
            "nearby_nova",
            "Une supernova voisine",
            "Une étoile proche explose. L'onde arrive : on peut s'en protéger, ou s'y baigner.",
            vec![
                c("Se protéger", E::Nothing, None),
                c(
                    "Absorber l'onde",
                    E::Fragments { factor: 3.0, hours: 1.0 },
                    Some((0.75, E::LoseStardust(0.25))),
                ),
            ],
        ),
        (
            "rogue_planet",
            "Une planète errante",
            "Une planète sans étoile traverse ton système, glacée et gorgée de métaux.",
            vec![
                c(
                    "La harponner",
                    E::Stardust { hours: 4.0 },
                    Some((0.7, E::LoseStardust(0.1))),
                ),
                c("L'étudier de loin", E::Fragments { factor: 1.5, hours: 2.0 }, None),
            ],
        ),
        (
            "dark_nebula",
            "Une nébuleuse obscure",
            "Un nuage noir avale la lumière des étoiles. Quelque chose brille en son cœur.",
            vec![
                c("La traverser", E::Relic { danger: 3 }, Some((0.5, E::Nothing))),
                c("La contourner", E::Production { factor: 1.5, hours: 2.0 }, None),
            ],
        ),
        (
            "ancient_beacon",
            "Une balise des Anciens",
            "Un signal régulier, plus vieux que les étoiles, s'éveille au bord de la carte.",
            vec![
                c("Décoder le signal", E::Shard, None),
                c("L'amplifier", E::FleetHaste(0.3), None),
            ],
        ),
        (
            "twin_stars",
            "Des étoiles jumelles",
            "Deux soleils dansent l'un autour de l'autre. La fonderie ne peut en nourrir qu'un.",
            vec![
                c("Nourrir la plus jeune", E::Fragments { factor: 2.0, hours: 3.0 }, None),
                c("Nourrir la plus ancienne", E::Production { factor: 2.0, hours: 3.0 }, None),
            ],
        ),
        (
            "solar_wind",
            "Vent solaire",
            "Une rafale de particules balaie le système, assez forte pour pousser des vaisseaux.",
            vec![
                c("Déployer les voiles", E::FleetHaste(0.5), None),
                c("Charger les batteries", E::Stardust { hours: 2.0 }, None),
            ],
        ),
        (
            "pilgrims",
            "Des pèlerins stellaires",
            "Une caravane demande à traverser ton système vers une étoile sacrée.",
            vec![
                c("Les accueillir", E::Relic { danger: 1 }, None),
                c("Leur vendre des vivres", E::Stardust { hours: 3.0 }, None),
            ],
        ),
        (
            "collapsing_star",
            "Une étoile s'effondre",
            "Une géante s'écroule sur elle-même. Son cœur, un instant, est à portée.",
            vec![
                c(
                    "Récolter son cœur",
                    E::Fragments { factor: 4.0, hours: 1.0 },
                    Some((0.6, E::Production { factor: 0.5, hours: 1.0 })),
                ),
                c("Évacuer la zone", E::Nothing, None),
            ],
        ),
        (
            "neighbour_echo",
            "L'écho d'un univers voisin",
            "À travers la paroi du multivers, une fonderie identique à la tienne t'appelle.",
            vec![
                c("Écouter", E::Production { factor: 3.0, hours: 0.5 }, None),
                c("Répondre", E::Relic { danger: 5 }, Some((0.4, E::LoseStardust(0.2)))),
            ],
        ),
    ];
    let act4 = vec![
        (
            "exotic_rain",
            "Pluie exotique",
            "Des gouttes de matière impossible tombent sur la grille.",
            vec![
                c("Ouvrir la grille", E::Exotic { hours: 6.0 }, None),
                c(
                    "La convertir en poussière",
                    E::Stardust { hours: 4.0 },
                    None,
                ),
            ],
        ),
        (
            "lost_builders",
            "Les Bâtisseurs oubliés",
            "Des plans de mégastructures dérivent, gravés sur une coque d'or.",
            vec![
                c(
                    "Les étudier",
                    E::Exotic { hours: 8.0 },
                    Some((0.5, E::Nothing)),
                ),
                c("Les revendre", E::Shard, None),
            ],
        ),
        (
            "cosmos_shiver",
            "Le Cosmos frémit",
            "Pour la première fois, l'univers semble respirer au rythme de ta fonderie.",
            vec![
                c(
                    "S'accorder à lui",
                    E::Production {
                        factor: 4.0,
                        hours: 1.0,
                    },
                    None,
                ),
                c("L'écouter", E::Exotic { hours: 4.0 }, None),
            ],
        ),
        (
            "false_vacuum",
            "Une bulle de faux vide",
            "Une sphère où les lois de la physique sont autres grossit lentement.",
            vec![
                c(
                    "La confiner",
                    E::Exotic { hours: 6.0 },
                    Some((0.7, E::LoseStardust(0.25))),
                ),
                c("La fuir", E::Nothing, None),
            ],
        ),
    ];
    defs.into_iter()
        .map(|d| (d, false))
        .chain(act4.into_iter().map(|d| (d, true)))
        .enumerate()
        .map(
            |(index, ((key, title, text, choices), after_convergence))| CosmicEventDef {
                index,
                key,
                title,
                text,
                choices,
                after_convergence,
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_and_texts() {
        let c = catalog();
        assert_eq!(c.len(), 20);
        assert_eq!(c.iter().filter(|e| e.after_convergence).count(), 4);
        assert!(c.iter().all(|e| (2..=3).contains(&e.choices.len())));
        let mut keys: Vec<_> = c.iter().map(|e| e.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 20, "clés uniques");
        assert!(c.iter().enumerate().all(|(i, e)| e.index == i));
        assert_eq!(
            effect_text(EventEffect::Exotic { hours: 6.0 }),
            "6 h de matière exotique d'un coup"
        );
        assert_eq!(
            effect_text(EventEffect::Production {
                factor: 3.0,
                hours: 1.0
            }),
            "production ×3 pendant 1 h"
        );
        assert_eq!(
            effect_text(EventEffect::Production {
                factor: 0.5,
                hours: 0.5
            }),
            "production ×0,5 pendant 30 min"
        );
        let d = next_event_delay(0.5);
        assert!((d - 3.0 * 3600.0).abs() < 1e-9);
    }
}
