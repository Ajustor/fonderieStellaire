//! Automatismes (touche U) : chaque automatisme débloqué, activé ou mis en
//! pause un par un (achat des générateurs, achat des améliorations,
//! automatismes du Laboratoire, pilote des flottes).
//!
//! La liste vient de [`items`], partagée avec la page mobile.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Widget};

use application::{Command, GameSnapshot};
use domain::Catalog;

use super::Ctx;
use crate::draw;
use crate::fx::Rgb;
use crate::theme;
use crate::ui::Popup;

/// Un automatisme débloqué.
#[derive(Clone, Debug, PartialEq)]
pub struct AutoItem {
    pub symbol: char,
    pub name: &'static str,
    pub description: &'static str,
    /// D'où il vient (Atelier, Laboratoire, Carte stellaire).
    pub source: &'static str,
    pub on: bool,
    /// Le défi ou l'univers en cours l'empêche de tourner : il reste réglé
    /// mais attend, sans tenter d'achat.
    pub blocked: bool,
    /// Commande qui l'active ou le met en pause.
    pub toggle: Command,
}

/// L'écran existe dès qu'un automatisme est débloqué.
pub fn unlocked(snap: &GameSnapshot) -> bool {
    snap.autobuy_unlocked
        || snap.auto_fleets_unlocked
        || snap.lab.iter().any(|v| v.done && v.toggleable)
}

/// Automatismes débloqués, dans l'ordre du cycle de jeu.
pub fn items(snap: &GameSnapshot, catalog: &Catalog) -> Vec<AutoItem> {
    let mut v = Vec::new();
    let off = snap.automation_suspended;
    if snap.autobuy_unlocked {
        v.push(AutoItem {
            symbol: '⚙',
            name: "Achat des générateurs",
            description: "Achète chaque seconde le générateur le plus rentable, par lots du mode d'achat. Il fait aussi tourner les automatismes pendant l'absence (avec la Supernova automatique).",
            source: "Atelier",
            on: snap.autobuy,
            blocked: off,
            toggle: Command::ToggleAutoBuy,
        });
        v.push(AutoItem {
            symbol: '▲',
            name: "Achat des améliorations",
            description:
                "Achète chaque seconde les améliorations abordables, la moins chère d'abord.",
            source: "Atelier",
            on: snap.autobuy_upgrades,
            blocked: off || snap.upgrades_forbidden,
            toggle: Command::ToggleAutoBuyUpgrades,
        });
    }
    for lab in snap.lab.iter().filter(|l| l.done && l.toggleable) {
        let Some(def) = catalog.lab_node(lab.id) else {
            continue;
        };
        v.push(AutoItem {
            symbol: def.symbol,
            name: def.name,
            description: def.description,
            source: "Laboratoire",
            on: !lab.paused,
            blocked: off
                || (snap.atelier_sealed && def.effect == domain::LabEffect::AutoConstellations),
            toggle: Command::ToggleLab(lab.id),
        });
    }
    if snap.auto_fleets_unlocked {
        v.push(AutoItem {
            symbol: '▸',
            name: "Pilote automatique des flottes",
            description: "Envoie les flottes libres : explore d'abord, puis prospecte le système exploré le plus dangereux.",
            source: "Carte stellaire",
            on: snap.auto_fleets,
            blocked: false,
            toggle: Command::ToggleAutoFleets,
        });
    }
    v
}

/// État affiché d'un automatisme.
pub fn status(item: &AutoItem) -> (&'static str, Rgb) {
    if item.on && item.blocked {
        ("◌ bloqué", theme::ORANGE)
    } else if item.on {
        ("● actif", theme::GREEN)
    } else {
        ("○ en pause", theme::GREY)
    }
}

/// Bandeau quand l'univers en cours coupe tous les automatismes.
pub fn suspended_note(snap: &GameSnapshot) -> Option<&'static str> {
    snap.automation_suspended.then_some(
        "Cet univers interdit les automatismes : ils restent réglés mais ne tournent pas ici.",
    )
}

pub fn render(buf: &mut Buffer, area: Rect, ctx: &Ctx, popup: &Popup, selected: usize) {
    let list = items(ctx.snap, ctx.catalog);
    let width = ctx.frame.width(area, 80);
    let text_w = width.min(80).saturating_sub(4) as usize;
    let mut head: Vec<(String, Rgb)> = draw::wrap(
        "Chaque automatisme s'active ou se met en pause seul : les autres continuent.",
        text_w,
    )
    .into_iter()
    .map(|l| (l, theme::CYAN))
    .collect();
    if let Some(note) = suspended_note(ctx.snap) {
        head.extend(
            draw::wrap(note, text_w)
                .into_iter()
                .map(|l| (l, theme::ORANGE)),
        );
    }
    let detail_h = list
        .iter()
        .map(|it| detail_lines(it, text_w).len())
        .max()
        .unwrap_or(1)
        .max(1) as u16;
    // bordures + en-tête + blanc + liste + séparateur + détail + pied
    let chrome = 2 + head.len() as u16 + 1 + 1 + detail_h + 1;
    let rows = list.len().max(1) as u16;
    let height = ctx.frame.height(area, rows + chrome);
    let Some((rect, ready)) = ctx.frame.place(buf, area, ctx.now, popup, width, height) else {
        return;
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::bold(theme::CYAN))
        .title(Line::from(Span::styled(" ⚙ AUTOMATISMES ⚙ ", theme::bold(theme::GOLD))).centered());
    let inner = block.inner(rect);
    block.render(rect, buf);
    if !ready || inner.height < 6 {
        return;
    }
    let right = inner.right();
    for (i, (l, c)) in head.iter().enumerate() {
        draw::text(
            buf,
            inner.x + 1,
            inner.y + i as u16,
            l,
            theme::bold(*c),
            right,
        );
    }

    let list_y = inner.y + head.len() as u16 + 1;
    if list.is_empty() {
        draw::text(
            buf,
            inner.x + 1,
            list_y,
            "Aucun automatisme pour l'instant : l'Atelier en vend un.",
            theme::fg(theme::GREY),
            right,
        );
    }
    let selected = selected.min(list.len().saturating_sub(1));
    let list_rows = inner.height.saturating_sub(chrome - 2) as usize;
    let scroll = (selected + 1).saturating_sub(list_rows);
    for (n, item) in list.iter().enumerate().skip(scroll).take(list_rows) {
        let y = list_y + (n - scroll) as u16;
        let is_sel = n == selected;
        if is_sel {
            draw::fill_bg(buf, Rect::new(inner.x, y, inner.width, 1), theme::SELECT_BG);
        }
        let (st, color) = status(item);
        let mut x = draw::text(
            buf,
            inner.x + 1,
            y,
            if is_sel { "▶ " } else { "  " },
            theme::bold(theme::FOCUS),
            right,
        );
        x = draw::text(
            buf,
            x,
            y,
            &format!("{} ", item.symbol),
            theme::bold(color),
            right,
        );
        let name_style = if item.on {
            theme::bold(theme::TEXT)
        } else {
            theme::fg(theme::MUTED)
        };
        let st_x = right.saturating_sub(1 + st.chars().count() as u16);
        draw::text(buf, x, y, item.name, name_style, st_x.saturating_sub(1));
        draw::text_right(buf, right - 1, y, st, theme::bold(color), inner.x);
    }

    let sep_y = inner.bottom() - 2 - detail_h;
    let sep: String = "─".repeat(inner.width.saturating_sub(2) as usize);
    draw::text(
        buf,
        inner.x + 1,
        sep_y,
        &sep,
        theme::fg(theme::BORDER),
        right,
    );
    if let Some(item) = list.get(selected) {
        for (i, (l, style)) in detail_lines(item, text_w).iter().enumerate() {
            draw::text(buf, inner.x + 1, sep_y + 1 + i as u16, l, *style, right);
        }
    }

    let long = "[↑↓] choisir   [Entrée] activer / mettre en pause   [U] / [Échap] fermer";
    let footer = if long.chars().count() <= inner.width as usize {
        long
    } else {
        "[↑↓] choisir  [Entrée] basculer  [Échap] fermer"
    };
    let fw = footer.chars().count() as u16;
    draw::text(
        buf,
        inner.x + inner.width.saturating_sub(fw) / 2,
        inner.bottom() - 1,
        footer,
        theme::fg(theme::GREY),
        right,
    );
}

/// Détail d'un automatisme : description, origine et action.
pub(crate) fn detail_lines(item: &AutoItem, width: usize) -> Vec<(String, ratatui::style::Style)> {
    let mut out: Vec<(String, ratatui::style::Style)> = draw::wrap(item.description, width)
        .into_iter()
        .map(|l| (l, theme::fg(theme::CYAN)))
        .collect();
    let what = if item.on {
        "mettre en pause"
    } else {
        "activer"
    };
    if item.on && item.blocked {
        for l in draw::wrap(
            "Bloqué par le défi ou l'univers en cours : il attend, sans rien tenter.",
            width,
        ) {
            out.push((l, theme::fg(theme::ORANGE)));
        }
    }
    let hint = format!("{} · [Entrée] {what}", item.source);
    for l in draw::wrap(&hint, width) {
        out.push((l, theme::bold(theme::MUTED)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unlocked_automations_are_listed() {
        let c = Catalog::standard();
        let mut snap = GameSnapshot::default();
        assert!(items(&snap, &c).is_empty() && !unlocked(&snap));
        snap.autobuy_unlocked = true;
        snap.autobuy = true;
        let list = items(&snap, &c);
        assert_eq!(list.len(), 2);
        assert!(list[0].on && !list[1].on);
        assert_eq!(list[1].toggle, Command::ToggleAutoBuyUpgrades);
        snap.auto_fleets_unlocked = true;
        assert_eq!(
            items(&snap, &c).last().unwrap().toggle,
            Command::ToggleAutoFleets
        );
    }

    #[test]
    fn blocked_automations_say_so() {
        let c = Catalog::standard();
        let snap = GameSnapshot {
            autobuy_unlocked: true,
            autobuy: true,
            autobuy_upgrades: true,
            upgrades_forbidden: true,
            ..GameSnapshot::default()
        };
        let list = items(&snap, &c);
        assert!(!list[0].blocked && list[1].blocked);
        assert_eq!(status(&list[0]).0, "● actif");
        assert_eq!(status(&list[1]).0, "◌ bloqué");
    }
}
