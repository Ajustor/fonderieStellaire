//! Rappels du téléphone : ce qui se terminera pendant l'absence (recherche,
//! Grand Attracteur, flottes, Convergence, Éveil, réserve hors-ligne pleine).

use domain::{Catalog, GameState};

/// Un rappel à programmer `after_secs` secondes après la fermeture du jeu.
#[derive(Clone, Debug, PartialEq)]
pub struct Reminder {
    pub after_secs: f64,
    pub title: String,
    pub body: String,
}

/// Rappels plus proches qu'une minute : inutiles, le joueur est encore là.
const MIN_DELAY: f64 = 60.0;

/// Les rappels de l'état, du plus proche au plus lointain.
pub fn reminders(catalog: &Catalog, state: &GameState) -> Vec<Reminder> {
    let mut out = Vec::new();
    let mut push = |after_secs: f64, title: &str, body: String| {
        if after_secs.is_finite() && after_secs >= MIN_DELAY {
            out.push(Reminder {
                after_secs,
                title: title.to_string(),
                body,
            });
        }
    };
    if let Some((id, left)) = state.research {
        let name = catalog.lab_node(id).map(|l| l.name).unwrap_or("?");
        push(
            left,
            "Recherche terminée",
            format!("{name} : une nouvelle recherche t'attend au Laboratoire"),
        );
    }
    if let Some(left) = state.attractor_build {
        let name = catalog
            .attractor_stage(state.attractor)
            .map(|s| s.name)
            .unwrap_or("?");
        push(
            left,
            "Grand Attracteur",
            format!("{name} est achevé : l'étape suivante peut commencer"),
        );
    }
    for fleet in &state.fleets {
        let name = state
            .map
            .systems
            .get(fleet.target)
            .map(|s| s.name.as_str())
            .unwrap_or("?");
        push(
            fleet.left,
            "Flotte de retour",
            format!("L'expédition vers {name} est rentrée"),
        );
    }
    if let Some(left) = state.convergence {
        push(
            left,
            "Convergence accomplie",
            "L'Acte III s'achève : viens voir ce qui s'ouvre".to_string(),
        );
    }
    if let Some(left) = state.awakening {
        push(
            left,
            "Le Cosmos s'éveille",
            "L'Éveil du Cosmos est terminé".to_string(),
        );
    }
    let (_, cap) = state.offline_terms(catalog);
    if domain::economy::total_production(catalog, state) > 0.0 {
        push(
            cap,
            "Réserves pleines",
            "La fonderie ne stocke plus rien : reviens dépenser ta poussière d'étoile".to_string(),
        );
    }
    out.sort_by(|a, b| a.after_secs.total_cmp(&b.after_secs));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_waits_become_reminders_in_order() {
        let c = Catalog::standard();
        let mut s = GameState::new(&c);
        assert!(reminders(&c, &s).is_empty(), "rien en cours, rien produit");
        s.owned[0] = 5;
        s.research = Some((c.lab[0].id, 7200.0));
        s.convergence = Some(30.0);
        let r = reminders(&c, &s);
        let titles: Vec<&str> = r.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, ["Recherche terminée", "Réserves pleines"]);
        assert_eq!(r[0].after_secs, 7200.0);
        assert!(r[0].body.contains(c.lab[0].name));
    }
}
