//! Écrans du mode mobile, en portrait (40 à 60 colonnes). Chaque bouton
//! enregistre sa zone dans la `HitMap` au moment où il est dessiné.

use application::GameSnapshot;
use domain::CometKind;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use super::{Confirm, Detail, Hit, HitMap, MobileUi, Page, Press, Request, Tab};
use crate::bigfont;
use crate::draw;
use crate::fmt;
use crate::fx::easing::ease_out_cubic;
use crate::fx::{effects, Rgb};
use crate::input::Intent;
use crate::theme;
use crate::ui::Ui;
use crate::visuals::Visuals;
use crate::widgets::journal::{self, Journal};
use crate::widgets::shop::{self, ShopItem};
use crate::widgets::toast::Toasts;
use crate::widgets::{codex, generators, header, sky, sparkline, upgrades, Ctx};

/// Écrans défilants (index dans `MobileUi::scroll`).
pub const FACTORIES: usize = 0;
pub const UPGRADES: usize = 1;
pub const ATELIER: usize = 2;
pub const CONSTELLATIONS: usize = 3;
pub const COSMOS: usize = 4;
pub const JOURNAL: usize = 5;
pub const INFOS: usize = 6;
pub const OPTIONS: usize = 7;
pub const SAVE: usize = 8;
pub const FOUNDRY: usize = 9;
pub const ACHIEVEMENTS: usize = 18;
pub const AUTOMATION: usize = 20;
/// Libellé du sous-onglet des automatismes (onglet Améliorer).
const AUTO_SUB: &str = "Auto";

/// Hauteur de l'en-tête commun (titre, compteur, ressources, progression).
pub const HEADER_H: u16 = 6;
/// Hauteur d'un bouton (bordure, libellé, bordure) : ≈ 48 dp en portrait.
pub(super) const BUTTON_H: u16 = 3;
/// Une carte : 3 lignes de texte + 1 ligne de séparation.
const CARD_H: u16 = 4;
/// Largeur du bouton d'achat à droite des cartes.
const BUY_W: u16 = 13;
/// Panneau du journal sur l'onglet Fonderie (deux lignes visibles).
const JOURNAL_H: u16 = 4;
/// Fondu d'entrée d'un onglet.
const TAB_FADE: f64 = 0.15;

/// Ce dont les écrans ont besoin en plus du contexte de rendu.
pub struct MobileView<'a> {
    pub journal: &'a Journal,
    pub toasts: &'a Toasts,
    pub spark_scratch: &'a mut Vec<u64>,
    pub version: &'a str,
    /// Jour (depuis 1970), pour le Défi du jour.
    pub today: u64,
    pub leaderboard: &'a crate::widgets::leaderboard::LeaderboardView,
    /// Nouvelle version à installer à la main (APK), s'il y en a une.
    pub update: Option<&'a str>,
}

/// Sous-onglets de l'onglet `tab`, selon les déblocages.
pub fn sub_tabs(snap: &GameSnapshot, tab: Option<Tab>) -> Vec<&'static str> {
    match tab {
        Some(Tab::Upgrade) => {
            let mut v = vec!["Améliorations"];
            if atelier_unlocked(snap) {
                v.push("Atelier");
                if !snap.constellations.is_empty() {
                    v.push("Constellations");
                }
            }
            if crate::widgets::automation::unlocked(snap) {
                v.push(AUTO_SUB);
            }
            v
        }
        Some(Tab::More) => vec!["Journal", "Progrès", "Succès", "Options", "Sauver"],
        _ => Vec::new(),
    }
}

fn atelier_unlocked(snap: &GameSnapshot) -> bool {
    snap.supernovas > 0 || snap.fragments > 0.0 || snap.crunches > 0
}

/// Les textes du jeu citent des touches : version tactile.
pub fn touchify(s: &str) -> String {
    s.replace("avec [1] à [6]", "dans la palette en bas")
        .replace("[C] pour la capturer", "touche-la pour la capturer")
        .replace("[D] démolir", "Démolir")
        .replace("Maintenir [Espace]", "Maintenir le doigt")
        .replace("maintenir [Espace]", "maintenir le doigt")
        .replace("[Espace]", "toucher le ciel")
}

pub fn render(
    buf: &mut Buffer,
    area: Rect,
    ctx: &Ctx,
    vis: &mut Visuals,
    ui: &mut Ui,
    m: &mut MobileUi,
    view: MobileView,
) {
    m.hits.clear();
    let header_rect = Rect::new(area.x, area.y, area.width, HEADER_H.min(area.height));
    render_header(buf, header_rect, ctx, vis);
    ui.layout.header = header_rect;

    let mut content = Rect::new(
        area.x,
        header_rect.bottom(),
        area.width,
        area.height.saturating_sub(header_rect.height),
    );
    // Sous-onglets : une rangée de boutons en haut de l'écran.
    let subs = sub_tabs(ctx.snap, Some(m.tab));
    let t = m.tab.index();
    if !subs.is_empty() {
        m.sub[t] = m.sub[t].min(subs.len() - 1);
        let row = Rect::new(content.x, content.y, content.width, BUTTON_H);
        render_sub_tabs(buf, row, &subs, m.sub[t], &mut m.hits, m.press);
        content.y += BUTTON_H;
        content.height = content.height.saturating_sub(BUTTON_H);
    }
    // Les étincelles d'achat partent des zones de l'écran affiché.
    ui.layout.generators = content;
    ui.layout.upgrades = content;
    // Le ciel n'existe que sur la Fonderie : ailleurs, pas de gerbes de
    // paliers ni de succès par-dessus les boutons.
    ui.layout.sky = Rect::default();
    ui.gen_rows = [None; theme::GEN_SLOTS];
    ui.upg_rows.clear();

    if m.tab != Tab::Cosmos {
        m.page = None;
    }
    let screen = match (m.tab, m.sub[t]) {
        (Tab::Cosmos, _) if m.page.is_some() => {
            super::cosmos::page_screen(m.page.unwrap_or(Page::Event))
        }
        (Tab::Foundry, _) => FOUNDRY,
        (Tab::Factories, _) => FACTORIES,
        (Tab::Upgrade, s) if subs.get(s) == Some(&AUTO_SUB) => AUTOMATION,
        (Tab::Upgrade, 0) => UPGRADES,
        (Tab::Upgrade, 1) => ATELIER,
        (Tab::Upgrade, _) => CONSTELLATIONS,
        (Tab::Cosmos, _) => COSMOS,
        (Tab::More, 0) => JOURNAL,
        (Tab::More, 1) => INFOS,
        (Tab::More, 2) => ACHIEVEMENTS,
        (Tab::More, 3) => OPTIONS,
        (Tab::More, _) => SAVE,
    };
    m.screen = screen;
    match screen {
        FOUNDRY => render_foundry(buf, content, ctx, vis, ui, m, &view),
        FACTORIES => render_factories(buf, content, ctx, vis, ui, m, view.spark_scratch),
        UPGRADES => render_upgrades(buf, content, ctx, ui, m),
        ATELIER => render_atelier(buf, content, ctx, m),
        CONSTELLATIONS => render_constellations(buf, content, ctx, m),
        AUTOMATION => render_automation(buf, content, ctx, m),
        COSMOS => render_cosmos(buf, content, ctx, m),
        _ if m.page.is_some() => {
            let page = m.page.unwrap_or(Page::Event);
            super::cosmos::render_page(buf, content, ctx, vis, m, page, view.today);
        }
        JOURNAL => {
            journal::render(buf, content, view.journal, ctx.now, &mut ui.journal_scroll);
            retitle(buf, content, " Journal ", "glisser pour remonter ");
        }
        INFOS => render_infos(buf, content, ctx, m),
        ACHIEVEMENTS => render_achievements(buf, content, ctx, m),
        OPTIONS => render_options(buf, content, ctx, m),
        _ => render_save(buf, content, m, view.version, view.update, view.leaderboard),
    }

    let fade = (ctx.now - m.tab_changed_at) / TAB_FADE;
    if (0.0..1.0).contains(&fade) {
        effects::fade(buf, content, 1.0 - ease_out_cubic(fade));
    }
    vis.particles.draw(buf, area);
    if !ui.layout.sky.is_empty() {
        crate::widgets::sky::draw_banner(buf, ui.layout.sky, vis, ctx.now);
    }
    view.toasts.render(buf, area, content.y, ctx.now);
    if let Some(d) = m.detail {
        render_detail(buf, area, ctx, d, m);
    }
    if let Some(c) = m.confirm {
        super::cosmos::render_confirm(buf, area, ctx, m, c);
    }
    if !m.absence.is_empty() {
        render_absence(buf, area, m);
    } else if m.detail.is_none() && m.confirm.is_none() {
        render_tip(buf, area, ctx, m);
    }
}

/// Bulle de première partie, au-dessus de l'onglet où agir.
fn render_tip(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    let Some(tip) = super::Tip::ALL
        .into_iter()
        .find(|t| m.tips_seen & t.bit() == 0 && t.applies(ctx.snap))
    else {
        return;
    };
    // Les bulles vivent sur Fonderie, l'écran d'accueil, en haut du ciel.
    if m.tab != Tab::Foundry || m.page.is_some() {
        return;
    }
    // Position de l'onglet dans la barre native (onglets débloqués, même largeur).
    let visible: Vec<Tab> = Tab::ALL
        .into_iter()
        .filter(|&t| t != Tab::Cosmos || super::input::cosmos_unlocked(ctx.snap))
        .collect();
    let i = visible.iter().position(|&t| t == tip.tab()).unwrap_or(0);
    let ax = area.x + ((i as f64 + 0.5) / visible.len() as f64 * area.width as f64) as u16;
    let w = area.width.saturating_sub(4) as usize;
    let lines = draw::wrap(tip.text(), w.saturating_sub(2));
    let h = lines.len() as u16 + 2;
    // En haut de l'écran, sous l'en-tête : les boutons du bas restent libres.
    let r = Rect::new(area.x + 1, area.y + HEADER_H, area.width - 2, h);
    let pulse = 0.5 + 0.5 * (ctx.now * 3.0).sin();
    let color = theme::GOLD.glow(0.25 * pulse);
    draw::clear(buf, r);
    draw::fill_bg(buf, r, theme::SELECT_BG);
    draw::card(buf, r, r, color);
    for (k, l) in lines.iter().enumerate() {
        draw::text(
            buf,
            r.x + 2,
            r.y + 1 + k as u16,
            l,
            theme::bold(theme::TEXT),
            r.right() - 1,
        );
    }
    draw::text_right(buf, r.right() - 2, r.y, " ✕ ", theme::fg(theme::MUTED), r.x);
    // Flèche vers l'onglet (dans la barre en bas), sur la bordure de la bulle ;
    // la bulle de la Supernova parle du bouton juste en dessous.
    if tip.tab() != Tab::Foundry {
        let tx = ax.clamp(r.x + 1, r.right() - 2);
        draw::put(buf, area, tx as i32, r.bottom() as i32 - 1, '▼', color);
    }
    m.hits.add(r, Hit::DismissTip(tip));
}

/// « Pendant ton absence » : ce que la fonderie a fait, et un bouton pour reprendre.
fn render_absence(buf: &mut Buffer, area: Rect, m: &mut MobileUi) {
    let w = area.width.saturating_sub(4) as usize;
    let mut lines: Vec<(String, Rgb)> = Vec::new();
    for (sym, text, color) in &m.absence {
        for (i, l) in draw::wrap(&format!("{sym} {text}"), w)
            .into_iter()
            .enumerate()
        {
            lines.push((if i == 0 { l } else { format!("  {l}") }, *color));
        }
    }
    let h = (lines.len() as u16 + BUTTON_H + 5).min(area.height);
    let r = Rect::new(area.x, area.y + (area.height - h) / 2, area.width, h);
    m.hits.add(area, Hit::Block);
    effects::fade(buf, area, 0.5);
    draw::clear(buf, r);
    draw::fill_bg(buf, r, theme::SELECT_BG);
    draw::card(buf, r, r, theme::GOLD);
    draw::text(
        buf,
        r.x + 2,
        r.y,
        " ✦ Pendant ton absence ",
        theme::bold(theme::GOLD),
        r.right() - 1,
    );
    for (i, (l, c)) in lines.iter().enumerate() {
        let y = r.y + 2 + i as u16;
        if y + BUTTON_H + 1 >= r.bottom() {
            break;
        }
        draw::text(buf, r.x + 2, y, l, theme::fg(*c), r.right() - 1);
    }
    let b = Rect::new(
        r.x + 2,
        r.bottom() - 1 - BUTTON_H,
        r.width.saturating_sub(4),
        BUTTON_H,
    );
    button(
        buf,
        &mut m.hits,
        m.press,
        b,
        "",
        "Récupérer",
        theme::GOLD,
        Some(Hit::CloseAbsence),
    );
}

// ----------------------------------------------------------------------
// Briques communes
// ----------------------------------------------------------------------

/// Bouton bordé de `r.height` lignes, libellé centré, titre optionnel sur la bordure.
#[allow(clippy::too_many_arguments)]
pub(super) fn button(
    buf: &mut Buffer,
    hits: &mut HitMap,
    press: Option<Press>,
    r: Rect,
    title: &str,
    label: &str,
    color: Rgb,
    hit: Option<Hit>,
) {
    if r.width < 3 || r.height < 3 {
        return;
    }
    let pressed = press.is_some_and(|p| p.rect == r);
    draw::clear(buf, r);
    if pressed {
        draw::fill_bg(buf, r, color.lerp(theme::BLACK, 0.6));
    }
    draw::card(buf, r, r, color);
    let inner_w = r.width.saturating_sub(2) as usize;
    if !title.is_empty() {
        let t = draw::truncate(&format!(" {title} "), inner_w);
        let x = r.x + (r.width.saturating_sub(t.chars().count() as u16)) / 2;
        draw::text(buf, x, r.y, &t, theme::fg(color), r.right() - 1);
    }
    let l = draw::truncate(label, inner_w);
    let x = r.x + (r.width.saturating_sub(l.chars().count() as u16)) / 2;
    let y = r.y + r.height / 2;
    let style = if pressed {
        theme::bold(theme::WHITE)
    } else {
        theme::bold(color)
    };
    draw::text(buf, x, y, &l, style, r.right() - 1);
    if let Some(hit) = hit {
        hits.add(r, hit);
    }
}

fn render_sub_tabs(
    buf: &mut Buffer,
    row: Rect,
    subs: &[&str],
    selected: usize,
    hits: &mut HitMap,
    press: Option<Press>,
) {
    // Largeur selon le libellé, l'espace restant réparti également.
    let n = subs.len() as u16;
    let mut natural: Vec<u16> = subs.iter().map(|s| s.chars().count() as u16 + 4).collect();
    if natural.iter().sum::<u16>() > row.width {
        // Serré : libellé collé à la bordure.
        natural = subs.iter().map(|s| s.chars().count() as u16 + 2).collect();
    }
    let sum: u16 = natural.iter().sum();
    let widths: Vec<u16> = if sum <= row.width {
        let extra = row.width - sum;
        natural
            .iter()
            .enumerate()
            .map(|(i, w)| w + extra / n + u16::from((i as u16) < extra % n))
            .collect()
    } else {
        (0..n)
            .map(|i| row.width / n + u16::from(i < row.width % n))
            .collect()
    };
    let mut x = row.x;
    for (i, name) in subs.iter().enumerate() {
        let r = Rect::new(x, row.y, widths[i], row.height);
        x += widths[i];
        let color = if i == selected {
            theme::FOCUS
        } else {
            theme::BORDER
        };
        button(buf, hits, press, r, "", name, color, Some(Hit::SubTab(i)));
    }
}

/// Place une carte de hauteur `h` à l'ordonnée virtuelle `vy` d'une liste
/// défilante ; `None` si elle n'est pas entièrement visible.
pub(super) fn place(area: Rect, scroll: u16, vy: u16, h: u16) -> Option<Rect> {
    let y = vy.checked_sub(scroll)?;
    if y + h > area.height {
        return None;
    }
    // Dernière colonne réservée à l'indicateur de défilement.
    Some(Rect::new(
        area.x,
        area.y + y,
        area.width.saturating_sub(1),
        h,
    ))
}

pub(super) fn set_scroll_max(m: &mut MobileUi, screen: usize, total: u16, visible: u16) {
    m.scroll_max[screen] = total.saturating_sub(visible);
    m.scroll[screen] = m.scroll[screen].min(m.scroll_max[screen]);
}

/// Indicateur de défilement sur le bord droit.
pub(super) fn scrollbar(buf: &mut Buffer, area: Rect, scroll: u16, max: u16) {
    if max == 0 || area.height < 3 {
        return;
    }
    let h = area.height;
    let pos = (scroll as u32 * (h - 1) as u32 / max as u32) as u16;
    let x = area.right().saturating_sub(1);
    draw::put(
        buf,
        area,
        x as i32,
        (area.y + pos) as i32,
        '▐',
        theme::MUTED,
    );
}

/// Remplace le titre d'un panneau du terminal (qui cite des touches).
fn retitle(buf: &mut Buffer, r: Rect, title: &str, right: &str) {
    if r.width < 4 {
        return;
    }
    for x in r.x + 1..r.right() - 1 {
        draw::put(buf, r, x as i32, r.y as i32, '─', theme::BORDER);
    }
    draw::text(
        buf,
        r.x + 1,
        r.y,
        title,
        theme::title_style(false),
        r.right() - 1,
    );
    draw::text_right(
        buf,
        r.right() - 2,
        r.y,
        right,
        theme::fg(theme::MUTED),
        r.x + 2,
    );
}

pub(super) fn separator(buf: &mut Buffer, x: u16, y: u16, w: u16) {
    for i in 0..w {
        draw::put(
            buf,
            buf.area,
            (x + i) as i32,
            y as i32,
            '┄',
            theme::BAR_EMPTY,
        );
    }
}

// ----------------------------------------------------------------------
// En-tête
// ----------------------------------------------------------------------

fn render_header(buf: &mut Buffer, area: Rect, ctx: &Ctx, vis: &mut Visuals) {
    if area.height < HEADER_H {
        return;
    }
    let snap = ctx.snap;
    let now = ctx.now;
    let right = area.right().saturating_sub(1);
    header::gradient_title(buf, area.x + 1, area.y, "✦ FONDERIE STELLAIRE", now, right);
    let pct = fmt::percent(snap.progress.completion);
    draw::text_right(buf, right, area.y, &pct, theme::fg(theme::GOLD), area.x);

    // Colonne de droite : production, clic, mot d'échelle.
    let prod = format!("+{} /s", fmt::short(snap.production));
    let mut limits = [right; 3];
    limits[0] = if snap.storm_remaining > 0.0 {
        let golden = snap.storm_multiplier >= 50.0;
        let base = if golden { theme::GOLD } else { theme::ORANGE };
        let beat = (now * std::f64::consts::PI * 2.0).sin().abs();
        let storm = format!(
            "×{} {}",
            fmt::short(snap.storm_multiplier),
            fmt::countdown(snap.storm_remaining)
        );
        let x = draw::text_right(
            buf,
            right,
            area.y + 1,
            &storm,
            theme::bold(base.lerp(theme::WHITE, 0.35 * beat)),
            area.x,
        );
        draw::text_right(
            buf,
            x.saturating_sub(1),
            area.y + 2,
            &prod,
            theme::bold(theme::GREEN),
            area.x,
        );
        x
    } else {
        draw::text_right(
            buf,
            right,
            area.y + 1,
            &prod,
            theme::bold(theme::GREEN),
            area.x,
        )
    };
    let click = format!("clic +{}", fmt::short(snap.click_value));
    if snap.storm_remaining <= 0.0 {
        limits[1] = draw::text_right(
            buf,
            right,
            area.y + 2,
            &click,
            theme::fg(theme::MUTED),
            area.x,
        );
    } else {
        limits[1] = right.saturating_sub(16);
    }

    // Gros compteur.
    let shown = vis.counter_value(now, snap.stardust);
    let (digits, word) = fmt::big(shown);
    vis.track_digits(&digits, now);
    let x0 = area.x + 1;
    let total = digits.chars().count();
    let bump = ((now - vis.bump_at) / 0.15).clamp(0.0, 1.0);
    let bump_glow = if bump < 1.0 {
        0.65 * (1.0 - ease_out_cubic(bump))
    } else {
        0.0
    };
    let max_x = limits
        .iter()
        .copied()
        .min()
        .unwrap_or(right)
        .saturating_sub(1);
    let changed = vis.digit_changed;
    bigfont::layout(&digits, |dx, dy, ci, ch| {
        let x = x0 + dx;
        if x >= max_x {
            return;
        }
        let mut c = theme::logo_color(dx as f64, now);
        if let Some(&t) = changed.get(total - 1 - ci) {
            let p = (now - t) / 0.25;
            if (0.0..1.0).contains(&p) {
                c = c.glow(0.45 * (1.0 - p));
            }
        }
        draw::put(
            buf,
            area,
            x as i32,
            (area.y + 1 + dy) as i32,
            ch,
            c.glow(bump_glow),
        );
    });
    let word_x = x0 + bigfont::text_width(&digits) + 1;
    if !word.starts_with("poussi") {
        draw::text(
            buf,
            word_x,
            area.y + 3,
            &word,
            theme::bold(theme::GOLD),
            right.saturating_sub(1),
        );
    }

    // Ressources de prestige, ou le Défi en cours.
    let line = match snap.active_challenge {
        Some(a) => {
            let name = ctx.catalog.challenge(a.id).map(|c| c.name).unwrap_or("?");
            let time = a
                .time_left
                .map(|t| format!(" · {}", fmt::countdown(t)))
                .unwrap_or_default();
            (
                format!("◆ DÉFI {name} {}{time}", fmt::percent(a.progress)),
                theme::PINK,
            )
        }
        None => {
            let mut parts = Vec::new();
            if snap.fragments > 0.0 {
                parts.push(format!(
                    "◆ {} (+{})",
                    fmt::short(snap.fragments),
                    fmt::percent(snap.fragment_bonus)
                ));
            }
            if snap.crunches > 0 {
                parts.push(format!("✶ {}", snap.crunches));
            }
            if snap.big_bangs > 0 {
                parts.push(format!("✷ {}", snap.particles));
            }
            parts.push(format!(
                "★ {}/{}",
                snap.achievements_unlocked, snap.achievements_total
            ));
            if let Some(d) = snap.daily {
                parts.insert(0, format!("✧ {}", fmt::countdown(d.left)));
            }
            (parts.join("  "), theme::CYAN)
        }
    };
    let text = draw::truncate(&line.0, area.width.saturating_sub(2) as usize);
    draw::text(buf, area.x + 1, area.y + 4, &text, theme::fg(line.1), right);

    // Barre de progression globale.
    let w = area.width.saturating_sub(2);
    let filled = (snap.progress.completion.clamp(0.0, 1.0) * w as f64).round() as u16;
    for i in 0..w {
        let (ch, c) = if i < filled {
            (
                '━',
                theme::GOLD.lerp(theme::PINK, i as f64 / w.max(1) as f64),
            )
        } else {
            ('─', theme::BAR_EMPTY)
        };
        draw::put(
            buf,
            area,
            (area.x + 1 + i) as i32,
            (area.y + 5) as i32,
            ch,
            c,
        );
    }
}

// ----------------------------------------------------------------------
// Fonderie
// ----------------------------------------------------------------------

fn render_foundry(
    buf: &mut Buffer,
    area: Rect,
    ctx: &Ctx,
    vis: &mut Visuals,
    ui: &mut Ui,
    m: &mut MobileUi,
    view: &MobileView,
) {
    let snap = ctx.snap;
    let bottom_h = JOURNAL_H + BUTTON_H;
    let sky_rect = Rect::new(
        area.x,
        area.y,
        area.width,
        area.height.saturating_sub(bottom_h),
    );
    ui.layout.sky = sky_rect;
    sky::render(buf, sky_rect, ctx, vis);
    m.hits.add(crate::widgets::inner(sky_rect), Hit::Harvest);

    // Comète : un gros bouton dans le bas du ciel.
    if snap.comet_progress.is_some() {
        let (label, color) = match snap.comet_kind {
            CometKind::Golden => ("● Comète dorée : vite !", theme::GOLD),
            CometKind::Black => ("● Comète noire : attrape-la !", theme::PINK),
            _ => ("● Capturer la comète !", theme::CYAN),
        };
        let pulse = 0.5 + 0.5 * (ctx.now * 6.0).sin();
        let w = 32.min(sky_rect.width.saturating_sub(4));
        let r = Rect::new(
            sky_rect.x + (sky_rect.width - w) / 2,
            sky_rect.bottom().saturating_sub(BUTTON_H + 1),
            w,
            BUTTON_H,
        );
        button(
            buf,
            &mut m.hits,
            m.press,
            r,
            "",
            label,
            color.glow(0.3 * pulse),
            Some(Hit::CatchComet),
        );
    }

    // Dernières lignes du journal ; le toucher ouvre l'historique.
    let journal_rect = Rect::new(area.x, sky_rect.bottom(), area.width, JOURNAL_H);
    let mut scroll = 0;
    journal::render(buf, journal_rect, view.journal, ctx.now, &mut scroll);
    retitle(buf, journal_rect, " Journal ", "historique ▸ ");
    m.hits.add(journal_rect, Hit::Open(Tab::More, 0));

    // Supernova, ou une aide.
    let r = Rect::new(
        area.x + 1,
        journal_rect.bottom(),
        area.width.saturating_sub(2),
        BUTTON_H,
    );
    if r.bottom() > area.bottom() {
        return;
    }
    let n = snap.fragments_available;
    if n >= 1.0 && snap.nova_cooldown > 0.0 {
        let label = format!(
            "✹ Supernova dans {}",
            fmt::duration(snap.nova_cooldown.ceil())
        );
        button(buf, &mut m.hits, m.press, r, "", &label, theme::GREY, None);
    } else if n >= 1.0 {
        let pulse = 0.5 + 0.5 * (ctx.now * 3.0).sin();
        let label = format!(
            "✹ Supernova : +{} fragment{}",
            fmt::short(n),
            if n >= 2.0 { "s" } else { "" }
        );
        button(
            buf,
            &mut m.hits,
            m.press,
            r,
            "",
            &label,
            theme::PINK.glow(0.25 * pulse),
            Some(Hit::Ask(Confirm::Supernova)),
        );
    } else {
        let hint = if snap.hold_harvest {
            "Touche le ciel, ou maintiens le doigt pour récolter"
        } else {
            "Touche le ciel pour récolter ✦"
        };
        let t = draw::truncate(hint, r.width as usize);
        let x = r.x + r.width.saturating_sub(t.chars().count() as u16) / 2;
        draw::text(buf, x, r.y + 1, &t, theme::fg(theme::MUTED), r.right());
    }
}

// ----------------------------------------------------------------------
// Usines
// ----------------------------------------------------------------------

fn render_factories(
    buf: &mut Buffer,
    area: Rect,
    ctx: &Ctx,
    vis: &mut Visuals,
    ui: &mut Ui,
    m: &mut MobileUi,
    scratch: &mut Vec<u64>,
) {
    let snap = ctx.snap;
    let now = ctx.now;
    // Sélecteur de quantité et achat automatique.
    let modes = [
        domain::BuyMode::One,
        domain::BuyMode::Ten,
        domain::BuyMode::TwentyFive,
        domain::BuyMode::NextMilestone,
        domain::BuyMode::Max,
    ];
    let auto_w = if snap.autobuy_unlocked { 10 } else { 0 };
    let mode_w = (area.width.saturating_sub(auto_w)) / modes.len() as u16;
    for (i, mode) in modes.iter().enumerate() {
        let r = Rect::new(area.x + i as u16 * mode_w, area.y, mode_w, BUTTON_H);
        let color = if snap.buy_mode == *mode {
            theme::GOLD
        } else {
            theme::BORDER
        };
        button(
            buf,
            &mut m.hits,
            m.press,
            r,
            "",
            if mode.label().chars().count() + 2 > mode_w as usize {
                mode.short_label()
            } else {
                mode.label()
            },
            color,
            Some(Hit::SetBuyMode(*mode)),
        );
    }
    if auto_w > 0 {
        let r = Rect::new(area.right() - auto_w, area.y, auto_w, BUTTON_H);
        let (label, color) = if snap.autobuy {
            ("Auto ●", theme::GREEN)
        } else {
            ("Auto ○", theme::GREY)
        };
        button(
            buf,
            &mut m.hits,
            m.press,
            r,
            "",
            label,
            color,
            Some(Hit::ToggleAutoBuy),
        );
    }

    // Production : une ligne, dépliable en courbe.
    let mut y = area.y + BUTTON_H;
    let prod_h = if m.production_open { 8 } else { 1 };
    let prod_rect = Rect::new(
        area.x,
        y,
        area.width,
        prod_h.min(area.bottom().saturating_sub(y)),
    );
    if m.production_open {
        sparkline::render(buf, prod_rect, ctx, scratch);
    } else {
        let text = format!(
            "▸ Production {}/s · {} générateurs",
            fmt::short(snap.production),
            snap.generators.iter().filter(|g| g.owned > 0).count()
        );
        draw::text(
            buf,
            area.x + 1,
            y,
            &draw::truncate(&text, area.width as usize - 2),
            theme::fg(theme::MUTED),
            area.right(),
        );
    }
    m.hits.add(prod_rect, Hit::ToggleProduction);
    y += prod_h;

    // Liste des générateurs.
    let list = Rect::new(area.x, y, area.width, area.bottom().saturating_sub(y));
    let count = snap.generators.len() as u16 + u16::from(snap.teaser.is_some());
    set_scroll_max(m, FACTORIES, count * CARD_H, list.height);
    let scroll = m.scroll[FACTORIES];
    for (i, g) in snap.generators.iter().enumerate() {
        let Some(r) = place(list, scroll, i as u16 * CARD_H, CARD_H) else {
            continue;
        };
        let Some(def) = ctx.catalog.generator(g.id) else {
            continue;
        };
        let gi = g.id.index();
        let color = theme::generator_color(gi);
        let flash = ((now - vis.gen_flash[gi.min(theme::GEN_SLOTS - 1)]) / 0.4).clamp(0.0, 1.0);
        let name_color = theme::TEXT.lerp(theme::WHITE, 1.0 - flash);
        let body = Rect::new(r.x, r.y, r.width.saturating_sub(BUY_W + 1), 3);
        ui.gen_rows[gi.min(theme::GEN_SLOTS - 1)] = Some(r.y + 1);

        let mut x = draw::text(
            buf,
            body.x + 1,
            r.y,
            &format!("{} ", def.symbol),
            theme::bold(color),
            body.right(),
        );
        x = draw::text(buf, x, r.y, def.name, theme::bold(name_color), body.right());
        draw::text(
            buf,
            x,
            r.y,
            &format!(" ×{}", g.owned),
            theme::fg(theme::MUTED),
            body.right(),
        );
        let stats = format!(
            "{}/s · {}% du total",
            fmt::short(g.production),
            (g.share * 100.0).round() as i64
        );
        draw::text(
            buf,
            body.x + 1,
            r.y + 1,
            &stats,
            theme::fg(theme::CYAN),
            body.right(),
        );
        // Barre vers le prochain palier (×2).
        let next = domain::generator::MILESTONES
            .iter()
            .find(|&&n| n > g.owned)
            .copied();
        match next {
            Some(n) => {
                let prev = domain::generator::MILESTONES
                    .iter()
                    .rev()
                    .find(|&&p| p <= g.owned)
                    .copied()
                    .unwrap_or(0);
                let label = format!(" ×2 à {n}");
                let bar_w = body.width.saturating_sub(label.chars().count() as u16 + 2);
                let k = (g.owned - prev) as f64 / (n - prev).max(1) as f64;
                let filled = (k * bar_w as f64).round() as u16;
                for i in 0..bar_w {
                    let (ch, c) = if i < filled {
                        ('━', color)
                    } else {
                        ('─', theme::BAR_EMPTY)
                    };
                    draw::put(buf, body, (body.x + 1 + i) as i32, (r.y + 2) as i32, ch, c);
                }
                draw::text(
                    buf,
                    body.x + 1 + bar_w,
                    r.y + 2,
                    &label,
                    theme::fg(theme::MUTED),
                    body.right(),
                );
            }
            None => {
                draw::text(
                    buf,
                    body.x + 1,
                    r.y + 2,
                    "tous les paliers atteints",
                    theme::fg(theme::GREEN),
                    body.right(),
                );
            }
        }
        m.hits.add(body, Hit::Details(Detail::Generator(g.id)));

        let buy = Rect::new(r.right() - BUY_W, r.y, BUY_W, 3);
        let bcolor = if g.affordable {
            theme::GOLD
        } else {
            theme::GREY
        };
        let qty = if g.quantity > 0 {
            format!("×{}", g.quantity)
        } else {
            snap.buy_mode.label().to_string()
        };
        button(
            buf,
            &mut m.hits,
            m.press,
            buy,
            &qty,
            &format!("{} ✦", fmt::short(g.cost)),
            bcolor,
            Some(Hit::BuyGenerator(g.id)),
        );
        separator(buf, r.x + 1, r.y + 3, r.width.saturating_sub(2));
    }
    if let Some(t) = snap.teaser {
        let vy = snap.generators.len() as u16 * CARD_H;
        if let Some(r) = place(list, scroll, vy, CARD_H) {
            let text = if t.particles_needed > 0 {
                format!("??? ─ à forger ({} particules)", t.particles_needed)
            } else if t.supernovas_needed > 0 {
                format!("??? ─ après {} Supernova(s)", t.supernovas_needed)
            } else {
                format!("??? ─ encore {} ✦ à récolter", fmt::short(t.remaining))
            };
            let pulse = 0.5 + 0.5 * (now * 1.5).sin();
            draw::text(
                buf,
                r.x + 1,
                r.y + 1,
                &draw::truncate(&text, r.width as usize - 2),
                theme::fg(theme::MUTED.lerp(theme::GREY, pulse)),
                r.right(),
            );
        }
    }
    scrollbar(buf, list, scroll, m.scroll_max[FACTORIES]);
}

// ----------------------------------------------------------------------
// Améliorer
// ----------------------------------------------------------------------

fn render_upgrades(buf: &mut Buffer, area: Rect, ctx: &Ctx, ui: &mut Ui, m: &mut MobileUi) {
    let snap = ctx.snap;
    let now = ctx.now;
    if snap.upgrades.is_empty() {
        let y = area.y + area.height / 3;
        let pulse = 0.5 + 0.5 * (now * 1.2).sin();
        for (i, l) in draw::wrap(upgrades::empty_text(snap), area.width as usize - 4)
            .iter()
            .enumerate()
        {
            draw::text(
                buf,
                area.x + 2,
                y + i as u16,
                l,
                theme::fg(theme::MUTED.lerp(theme::GREY, pulse * 0.6)),
                area.right(),
            );
        }
        if let Some(next) = snap.next_upgrade {
            let name = ctx
                .catalog
                .upgrade(next.id)
                .map_or("?", |u| u.name.as_str());
            let text = format!(
                "Prochaine : {name} ({} / {})",
                fmt::short(next.current),
                fmt::short(next.needed)
            );
            for (i, l) in draw::wrap(&text, area.width as usize - 4)
                .iter()
                .enumerate()
            {
                draw::text(
                    buf,
                    area.x + 2,
                    y + 3 + i as u16,
                    l,
                    theme::fg(theme::CYAN),
                    area.right(),
                );
            }
        }
        return;
    }
    let affordable = snap.upgrades.iter().filter(|u| u.affordable).count();
    let r = Rect::new(area.x + 1, area.y, area.width.saturating_sub(2), BUTTON_H);
    let (label, color, hit) = if affordable > 0 {
        (
            format!("Tout acheter ({affordable})"),
            theme::GOLD,
            Some(Hit::BuyAllUpgrades),
        )
    } else {
        (
            format!("{} améliorations proposées", snap.upgrades.len()),
            theme::GREY,
            None,
        )
    };
    button(buf, &mut m.hits, m.press, r, "", &label, color, hit);

    let list = Rect::new(
        area.x,
        area.y + BUTTON_H,
        area.width,
        area.height.saturating_sub(BUTTON_H),
    );
    set_scroll_max(
        m,
        UPGRADES,
        snap.upgrades.len() as u16 * CARD_H,
        list.height,
    );
    let scroll = m.scroll[UPGRADES];
    for (i, u) in snap.upgrades.iter().enumerate() {
        let Some(r) = place(list, scroll, i as u16 * CARD_H, CARD_H) else {
            continue;
        };
        let Some(def) = ctx.catalog.upgrade(u.id) else {
            continue;
        };
        ui.upg_rows.push((u.id, r.y + 1));
        let body = Rect::new(r.x, r.y, r.width.saturating_sub(BUY_W + 1), 3);
        draw::text(
            buf,
            body.x + 1,
            r.y,
            &draw::truncate(&def.name, body.width as usize - 1),
            theme::bold(theme::TEXT),
            body.right(),
        );
        let effect = match upgrades::impact(def.effect, snap) {
            Some(g) => format!("{} → {g}", touchify(&def.description)),
            None => touchify(&def.description),
        };
        for (k, l) in draw::wrap(&effect, body.width as usize - 1)
            .iter()
            .take(2)
            .enumerate()
        {
            draw::text(
                buf,
                body.x + 1,
                r.y + 1 + k as u16,
                l,
                theme::fg(theme::CYAN),
                body.right(),
            );
        }
        m.hits.add(body, Hit::Details(Detail::Upgrade(u.id)));
        let buy = Rect::new(r.right() - BUY_W, r.y, BUY_W, 3);
        let c = if u.affordable {
            theme::GOLD
        } else {
            theme::GREY
        };
        button(
            buf,
            &mut m.hits,
            m.press,
            buy,
            "",
            &format!("{} ✦", fmt::short(u.cost)),
            c,
            Some(Hit::BuyUpgrade(u.id)),
        );
        separator(buf, r.x + 1, r.y + 3, r.width.saturating_sub(2));
    }
    scrollbar(buf, list, scroll, m.scroll_max[UPGRADES]);
}

fn fragments_banner(buf: &mut Buffer, area: Rect, snap: &GameSnapshot) {
    let text = format!(
        "◆ {} libres sur {} · bonus +{}",
        fmt::short(snap.fragments_spendable),
        fmt::short(snap.fragments),
        fmt::percent(snap.fragment_bonus)
    );
    draw::text(
        buf,
        area.x + 1,
        area.y,
        &draw::truncate(&text, area.width as usize - 2),
        theme::bold(theme::CYAN),
        area.right(),
    );
}

fn render_atelier(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    let snap = ctx.snap;
    fragments_banner(buf, area, snap);
    let list = Rect::new(
        area.x,
        area.y + 2,
        area.width,
        area.height.saturating_sub(2),
    );
    // Les améliorations acquises descendent en bas de liste.
    let mut order: Vec<usize> = (0..snap.perks.len()).collect();
    order.sort_by_key(|&i| snap.perks[i].owned);
    set_scroll_max(m, ATELIER, order.len() as u16 * CARD_H, list.height);
    let scroll = m.scroll[ATELIER];
    for (row, &i) in order.iter().enumerate() {
        let Some(r) = place(list, scroll, row as u16 * CARD_H, CARD_H) else {
            continue;
        };
        let p = snap.perks[i];
        let Some(def) = ctx.catalog.perk(p.id) else {
            continue;
        };
        let body = Rect::new(r.x, r.y, r.width.saturating_sub(BUY_W + 1), 3);
        let color = if p.owned {
            theme::GREEN
        } else if p.affordable {
            theme::GOLD
        } else {
            theme::GREY
        };
        let x = draw::text(
            buf,
            body.x + 1,
            r.y,
            &format!("{} ", def.symbol),
            theme::bold(color),
            body.right(),
        );
        let name_style = if p.owned {
            theme::fg(theme::GREEN)
        } else {
            theme::bold(theme::TEXT)
        };
        draw::text(buf, x, r.y, def.name, name_style, body.right());
        for (k, l) in draw::wrap(&touchify(def.description), body.width as usize - 1)
            .iter()
            .take(2)
            .enumerate()
        {
            draw::text(
                buf,
                body.x + 1,
                r.y + 1 + k as u16,
                l,
                theme::fg(theme::MUTED),
                body.right(),
            );
        }
        m.hits.add(body, Hit::Details(Detail::Perk(i)));
        let buy = Rect::new(r.right() - BUY_W, r.y, BUY_W, 3);
        if p.owned {
            button(
                buf,
                &mut m.hits,
                m.press,
                buy,
                "",
                "✓ acquise",
                theme::GREEN,
                None,
            );
        } else {
            button(
                buf,
                &mut m.hits,
                m.press,
                buy,
                "",
                &format!("{} ◆", fmt::short(def.cost)),
                color,
                Some(Hit::BuyPerk(p.id)),
            );
        }
        separator(buf, r.x + 1, r.y + 3, r.width.saturating_sub(2));
    }
    scrollbar(buf, list, scroll, m.scroll_max[ATELIER]);
}

/// Automatismes : une carte par automatisme débloqué, avec son interrupteur.
fn render_automation(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    use crate::widgets::automation;
    let items = automation::items(ctx.snap, ctx.catalog);
    let text_w = area.width.saturating_sub(2) as usize;
    let mut head = draw::wrap(
        "Chacun s'active ou se met en pause seul : les autres continuent.",
        text_w,
    );
    let head_color = if let Some(note) = automation::suspended_note(ctx.snap) {
        head = draw::wrap(note, text_w);
        theme::ORANGE
    } else {
        theme::MUTED
    };
    for (i, l) in head.iter().enumerate() {
        draw::text(
            buf,
            area.x + 1,
            area.y + i as u16,
            l,
            theme::fg(head_color),
            area.right(),
        );
    }
    let top = head.len() as u16 + 1;
    let list = Rect::new(
        area.x,
        area.y + top,
        area.width,
        area.height.saturating_sub(top),
    );
    let body_w = list.width.saturating_sub(BUY_W + 2) as usize;
    // Hauteur de chaque carte : le nom, toute la description, une ligne vide.
    let cards: Vec<(Vec<String>, u16)> = items
        .iter()
        .map(|it| {
            let lines = draw::wrap(&touchify(it.description), body_w.max(10));
            let h = (1 + lines.len() as u16 + 1).max(BUTTON_H + 1);
            (lines, h)
        })
        .collect();
    let total: u16 = cards.iter().map(|(_, h)| h).sum();
    set_scroll_max(m, AUTOMATION, total, list.height);
    let scroll = m.scroll[AUTOMATION];
    let mut y = 0u16;
    for (i, (item, (lines, h))) in items.iter().zip(cards.iter()).enumerate() {
        let offset = y;
        y += h;
        let Some(r) = place(list, scroll, offset, *h) else {
            continue;
        };
        let (_, color) = automation::status(item);
        // Titre court : il tient sur la bordure du bouton.
        let status = if item.on { "● actif" } else { "○ pause" };
        let body_right = r.right().saturating_sub(BUY_W + 1);
        let x = draw::text(
            buf,
            r.x + 1,
            r.y,
            &format!("{} ", item.symbol),
            theme::bold(color),
            body_right,
        );
        let name_style = if item.on {
            theme::bold(theme::TEXT)
        } else {
            theme::fg(theme::MUTED)
        };
        draw::text(buf, x, r.y, item.name, name_style, body_right);
        for (k, l) in lines.iter().enumerate() {
            let ly = r.y + 1 + k as u16;
            if ly < r.bottom() {
                draw::text(buf, r.x + 1, ly, l, theme::fg(theme::MUTED), body_right);
            }
        }
        let btn = Rect::new(r.right() - BUY_W, r.y, BUY_W, BUTTON_H.min(r.height));
        let label = if item.on { "Pause" } else { "Activer" };
        button(
            buf,
            &mut m.hits,
            m.press,
            btn,
            status,
            label,
            color,
            Some(Hit::ToggleAutomation(i)),
        );
    }
    scrollbar(buf, list, m.scroll[AUTOMATION], m.scroll_max[AUTOMATION]);
}

fn render_constellations(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    let snap = ctx.snap;
    fragments_banner(buf, area, snap);
    let list = Rect::new(
        area.x,
        area.y + 2,
        area.width,
        area.height.saturating_sub(2),
    );
    set_scroll_max(
        m,
        CONSTELLATIONS,
        snap.constellations.len() as u16 * CARD_H,
        list.height,
    );
    let scroll = m.scroll[CONSTELLATIONS];
    for (i, c) in snap.constellations.iter().enumerate() {
        let Some(r) = place(list, scroll, i as u16 * CARD_H, CARD_H) else {
            continue;
        };
        let Some(def) = ctx.catalog.constellation(c.id) else {
            continue;
        };
        let body = Rect::new(r.x, r.y, r.width.saturating_sub(BUY_W + 1), 3);
        let color = if c.maxed {
            theme::GREEN
        } else if c.affordable {
            theme::GOLD
        } else {
            theme::GREY
        };
        let x = draw::text(
            buf,
            body.x + 1,
            r.y,
            &format!("{} ", def.symbol),
            theme::bold(color),
            body.right(),
        );
        let x = draw::text(
            buf,
            x,
            r.y,
            def.name,
            theme::bold(theme::TEXT),
            body.right(),
        );
        draw::text(
            buf,
            x,
            r.y,
            &format!(" · niv. {}", c.level),
            theme::fg(theme::MUTED),
            body.right(),
        );
        let now_txt = if c.level > 0 {
            shop::constellation_total(def.effect, c.level)
        } else {
            "pas encore active".to_string()
        };
        draw::text(
            buf,
            body.x + 1,
            r.y + 1,
            &draw::truncate(&now_txt, body.width as usize - 1),
            theme::fg(theme::CYAN),
            body.right(),
        );
        if !c.maxed {
            let next = format!("→ {}", shop::constellation_total(def.effect, c.level + 1));
            draw::text(
                buf,
                body.x + 1,
                r.y + 2,
                &draw::truncate(&next, body.width as usize - 1),
                theme::fg(theme::MUTED),
                body.right(),
            );
        }
        m.hits.add(body, Hit::Details(Detail::Constellation(i)));
        let buy = Rect::new(r.right() - BUY_W, r.y, BUY_W, 3);
        if c.maxed {
            button(
                buf,
                &mut m.hits,
                m.press,
                buy,
                "",
                "MAX",
                theme::GREEN,
                None,
            );
        } else {
            button(
                buf,
                &mut m.hits,
                m.press,
                buy,
                "niv. +1",
                &format!("{} ◆", fmt::short(c.cost)),
                color,
                Some(Hit::BuyConstellation(c.id)),
            );
        }
        separator(buf, r.x + 1, r.y + 3, r.width.saturating_sub(2));
    }
    scrollbar(buf, list, scroll, m.scroll_max[CONSTELLATIONS]);
}

// ----------------------------------------------------------------------
// Cosmos : un menu des fonctionnalités débloquées
// ----------------------------------------------------------------------

struct CosmosEntry {
    symbol: char,
    title: &'static str,
    status: String,
    color: Rgb,
    hit: Hit,
}

fn cosmos_entries(ctx: &Ctx) -> Vec<CosmosEntry> {
    let s = ctx.snap;
    let mut v = Vec::new();
    let mut add = |symbol, title, status: String, color, hit| {
        v.push(CosmosEntry {
            symbol,
            title,
            status,
            color,
            hit,
        })
    };
    if let Some((_, left)) = s.pending_event {
        add(
            '✹',
            "Événement cosmique",
            format!("à décider · {}", fmt::countdown(left)),
            theme::PINK,
            Hit::OpenPage(Page::Event),
        );
    }
    if s.crunch_available {
        add(
            '●',
            "Big Crunch",
            "prêt".to_string(),
            theme::PINK,
            if s.universes_unlocked {
                Hit::Key(Intent::BigCrunch)
            } else {
                Hit::Ask(Confirm::Crunch)
            },
        );
    }
    if let Some(d) = s.daily {
        add(
            '✧',
            "Défi du jour",
            format!("en cours · {}", fmt::countdown(d.left)),
            theme::GOLD,
            Hit::OpenPage(Page::Daily),
        );
    } else if s.daily_unlocked {
        add(
            '✧',
            "Défi du jour",
            "disponible".to_string(),
            theme::GOLD,
            Hit::OpenPage(Page::Daily),
        );
    }
    if s.challenges.iter().any(|c| c.unlocked) {
        let done = s.challenges.iter().filter(|c| c.done).count();
        let status = match s.active_challenge {
            Some(a) => format!("en cours · {}", fmt::percent(a.progress)),
            None => format!("{done}/{} réussis", s.challenges.len()),
        };
        add(
            '◆',
            "Défis",
            status,
            theme::PINK,
            Hit::OpenPage(Page::Challenges),
        );
    }
    if s.lab_unlocked {
        let status = match s.research {
            Some(r) => format!("recherche · {}", fmt::duration(r.remaining)),
            None => format!("{} ✶ libres", s.dark_matter_spendable),
        };
        add(
            '✶',
            "Laboratoire",
            status,
            theme::CYAN,
            Hit::OpenPage(Page::Lab),
        );
    }
    // La Cosmogonie (Big Bang) s'ouvre avec les univers, au 10e Big Crunch.
    if s.universes_unlocked {
        add(
            '◎',
            "Cosmogonie",
            format!("{} Big Bang", s.big_bangs),
            theme::GOLD,
            Hit::OpenPage(Page::Cosmogony),
        );
    }
    // La Genèse, juste sous la Cosmogonie, dès l'Éveil du Cosmos.
    if s.genesis_available || s.genesis > 0 {
        let status = if s.genesis_available {
            format!("+{} ✦ à gagner", s.sparks_available)
        } else {
            format!("{} ✦ libres", s.sparks)
        };
        add(
            '✦',
            "Nouvelle Genèse",
            status,
            theme::GOLD,
            Hit::OpenPage(Page::Genesis),
        );
    }
    if s.universes_unlocked {
        let keys = s.universes.iter().filter(|u| u.key).count();
        add(
            '◉',
            "Univers parallèles",
            format!("clés {keys}/{}", s.universes.len().saturating_sub(1)),
            theme::CYAN,
            Hit::Key(Intent::Universes),
        );
    }
    if s.starmap_unlocked {
        add(
            '◈',
            "Carte stellaire",
            format!("{} ▸ {}/{}", s.explored, s.fleets.len(), s.fleets_max),
            theme::CYAN,
            Hit::OpenPage(Page::StarMap),
        );
        add(
            '◇',
            "Reliques",
            format!("{}/{} équipées", s.relics_equipped, s.relic_slots),
            theme::GOLD,
            Hit::OpenPage(Page::Relics),
        );
    }
    if s.megastructures_unlocked {
        add(
            '▣',
            "Mégastructures",
            format!("{} ◈", fmt::short(s.exotic)),
            theme::GOLD,
            Hit::OpenPage(Page::Mega),
        );
    }
    v
}

fn render_cosmos(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    let entries = cosmos_entries(ctx);
    if entries.is_empty() {
        let text = "Déclenche ta première Supernova : le Cosmos s'ouvrira ici.";
        for (i, l) in draw::wrap(text, area.width as usize - 4).iter().enumerate() {
            draw::text(
                buf,
                area.x + 2,
                area.y + area.height / 3 + i as u16,
                l,
                theme::fg(theme::MUTED),
                area.right(),
            );
        }
        return;
    }
    set_scroll_max(m, COSMOS, entries.len() as u16 * CARD_H, area.height);
    let scroll = m.scroll[COSMOS];
    for (i, e) in entries.iter().enumerate() {
        let Some(r) = place(area, scroll, i as u16 * CARD_H, CARD_H) else {
            continue;
        };
        let card = Rect::new(r.x + 1, r.y, r.width.saturating_sub(2), BUTTON_H);
        let pressed = m.press.is_some_and(|p| p.rect == card);
        if pressed {
            draw::fill_bg(buf, card, e.color.lerp(theme::BLACK, 0.6));
        }
        draw::card(buf, card, card, e.color);
        let x = draw::text(
            buf,
            card.x + 2,
            card.y + 1,
            &format!("{} ", e.symbol),
            theme::bold(e.color),
            card.right() - 1,
        );
        let st_x = draw::text_right(
            buf,
            card.right() - 2,
            card.y + 1,
            &e.status,
            theme::fg(theme::MUTED),
            x + 1,
        );
        draw::text(
            buf,
            x,
            card.y + 1,
            e.title,
            theme::bold(theme::TEXT),
            st_x.saturating_sub(1),
        );
        m.hits.add(card, e.hit);
    }
    scrollbar(buf, area, scroll, m.scroll_max[COSMOS]);
}

// ----------------------------------------------------------------------
// Plus : Infos, Options, Sauvegarde
// ----------------------------------------------------------------------

/// Une ligne de courbe (blocs ▁…█) ne se renvoie pas à la ligne : on la coupe.
fn is_chart(l: &str) -> bool {
    l.chars().any(|c| ('\u{2581}'..='\u{2588}').contains(&c))
}

fn render_infos(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    let width = area.width.saturating_sub(3) as usize;
    let all = codex::lines(ctx);
    // Progression, statistiques et mécaniques ; les succès ont leur écran.
    let achievements = all.iter().position(|(l, _)| l.starts_with("SUCCÈS"));
    let mechanics = all.iter().position(|(l, _)| l.starts_with("COMMENT"));
    let mut lines: Vec<(String, Style)> = Vec::new();
    for (k, (text, style)) in all.iter().enumerate() {
        let in_achievements = match (achievements, mechanics) {
            (Some(a), Some(c)) => k >= a && k < c,
            (Some(a), None) => k >= a,
            _ => false,
        };
        if in_achievements || text.contains("Raccourcis") {
            continue;
        }
        if text.is_empty() {
            lines.push((String::new(), *style));
        } else if is_chart(text) {
            lines.push((draw::truncate(text, width), *style));
        } else if let Some(t) = super::cosmos::strip_keys(text) {
            for l in draw::wrap(&t, width) {
                lines.push((l, *style));
            }
        }
    }
    set_scroll_max(m, INFOS, lines.len() as u16, area.height);
    let scroll = m.scroll[INFOS];
    for (i, (l, style)) in lines
        .iter()
        .skip(scroll as usize)
        .take(area.height as usize)
        .enumerate()
    {
        draw::text(
            buf,
            area.x + 1,
            area.y + i as u16,
            l,
            *style,
            area.right() - 1,
        );
    }
    scrollbar(buf, area, scroll, m.scroll_max[INFOS]);
}

/// Succès : une grille de badges, toucher un badge montre sa condition.
fn render_achievements(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    let snap = ctx.snap;
    let head = format!(
        "★ {}/{} · +{} de production",
        snap.achievements_unlocked,
        snap.achievements_total,
        fmt::percent(
            snap.achievements_unlocked as f64 * domain::catalog::balance::ACHIEVEMENT_BONUS
        )
    );
    draw::text(
        buf,
        area.x + 1,
        area.y,
        &head,
        theme::bold(theme::GOLD),
        area.right(),
    );
    let list = Rect::new(
        area.x,
        area.y + 2,
        area.width,
        area.height.saturating_sub(2),
    );
    let per_row = 6u16;
    let tile_w = list.width.saturating_sub(2) / per_row;
    let n = ctx.catalog.achievements.len() as u16;
    let rows = n.div_ceil(per_row);
    set_scroll_max(m, ACHIEVEMENTS, rows * BUTTON_H, list.height);
    let scroll = m.scroll[ACHIEVEMENTS];
    for i in 0..n {
        let Some(r) = place(list, scroll, (i / per_row) * BUTTON_H, BUTTON_H) else {
            continue;
        };
        let x = r.x + 1 + (i % per_row) * tile_w;
        let tile = Rect::new(x, r.y, tile_w, BUTTON_H);
        let done = snap.achievements.get(i as usize).copied().unwrap_or(false);
        let (mark, color) = if done {
            ("★", theme::GOLD)
        } else {
            ("○", theme::BAR_EMPTY)
        };
        button(
            buf,
            &mut m.hits,
            m.press,
            tile,
            "",
            mark,
            color,
            Some(Hit::Details(Detail::Achievement(i as usize))),
        );
    }
    scrollbar(buf, list, scroll, m.scroll_max[ACHIEVEMENTS]);
}

#[allow(clippy::too_many_arguments)]
fn option_row(
    buf: &mut Buffer,
    m: &mut MobileUi,
    r: Rect,
    title: &str,
    value: &str,
    action: &str,
    color: Rgb,
    hit: Hit,
) {
    let body = Rect::new(r.x, r.y, r.width.saturating_sub(BUY_W + 1), 3);
    draw::text(
        buf,
        body.x + 1,
        r.y,
        title,
        theme::bold(theme::TEXT),
        body.right(),
    );
    draw::text(
        buf,
        body.x + 1,
        r.y + 1,
        &draw::truncate(value, body.width as usize - 1),
        theme::fg(theme::CYAN),
        body.right(),
    );
    let b = Rect::new(r.right() - BUY_W, r.y, BUY_W, 3);
    button(buf, &mut m.hits, m.press, b, "", action, color, Some(hit));
    separator(buf, r.x + 1, r.y + 3, r.width.saturating_sub(2));
}

fn render_options(buf: &mut Buffer, area: Rect, ctx: &Ctx, m: &mut MobileUi) {
    let snap = ctx.snap;
    let rows: [(String, String, String, Rgb, Hit); 10] = [
        (
            "Couleurs".into(),
            crate::fx::palette::mode_name(snap.color_mode).to_string(),
            "Changer".into(),
            theme::FOCUS,
            Hit::CycleColors,
        ),
        (
            "Images par seconde".into(),
            format!("{} images/s", snap.frame_rate),
            "Changer".into(),
            theme::FOCUS,
            Hit::CycleFrameRate,
        ),
        (
            "Effets réduits".into(),
            if snap.reduced_effects {
                "activés (économise la batterie)".into()
            } else {
                "désactivés".into()
            },
            if snap.reduced_effects {
                "Désactiver".into()
            } else {
                "Activer".into()
            },
            theme::FOCUS,
            Hit::ToggleReducedEffects,
        ),
        (
            "Vibrations".into(),
            if m.no_vibrations {
                "désactivées".into()
            } else {
                "à la récolte, aux achats, aux comètes".into()
            },
            if m.no_vibrations {
                "Activer".into()
            } else {
                "Désactiver".into()
            },
            theme::FOCUS,
            Hit::ToggleVibrations,
        ),
        (
            "Notifications".into(),
            if snap.quiet_toasts {
                "achats et déblocages masqués (alertes gardées)".into()
            } else {
                "achats, déblocages et alertes".into()
            },
            if snap.quiet_toasts {
                "Afficher".into()
            } else {
                "Masquer".into()
            },
            theme::FOCUS,
            Hit::ToggleQuietToasts,
        ),
        (
            "Rappels".into(),
            if snap.reminders_off {
                "coupés".into()
            } else {
                "recherche, flottes, chantiers terminés".into()
            },
            if snap.reminders_off {
                "Activer".into()
            } else {
                "Couper".into()
            },
            theme::FOCUS,
            Hit::ToggleReminders,
        ),
        (
            "Sons".into(),
            if snap.sound_on {
                "activés".into()
            } else {
                "coupés".into()
            },
            if snap.sound_on {
                "Couper".into()
            } else {
                "Activer".into()
            },
            theme::FOCUS,
            Hit::ToggleSound,
        ),
        (
            "Volume des sons".into(),
            format!("{} %", snap.volume),
            "Changer".into(),
            theme::FOCUS,
            Hit::CycleVolume,
        ),
        (
            "Statistiques de rendu".into(),
            "Images/s et temps de rendu, en haut à gauche".into(),
            "Afficher".into(),
            theme::GREY,
            Hit::Key(Intent::ToggleDebug),
        ),
        (
            "Recommencer une partie".into(),
            "Efface la progression".into(),
            "Recommencer".into(),
            theme::GREY,
            Hit::Ask(Confirm::NewGame),
        ),
    ];
    set_scroll_max(m, OPTIONS, rows.len() as u16 * CARD_H, area.height);
    let scroll = m.scroll[OPTIONS];
    for (i, (title, value, action, color, hit)) in rows.iter().enumerate() {
        if let Some(r) = place(area, scroll, i as u16 * CARD_H, CARD_H) {
            option_row(buf, m, r, title, value, action, *color, *hit);
        }
    }
}

/// Classement : général ou du jour, la ligne du joueur, pseudo et site.
fn render_leaderboard(
    buf: &mut Buffer,
    area: Rect,
    m: &mut MobileUi,
    view: &crate::widgets::leaderboard::LeaderboardView,
) {
    use crate::widgets::leaderboard::{
        board_name, entry_result, prestige_slot, rank_color, visible_entries,
    };
    use application::Board;

    let w = area.width.saturating_sub(2);
    let half = w / 2;
    for (i, b) in [Board::General, Board::Daily].into_iter().enumerate() {
        let r = Rect::new(area.x + 1 + i as u16 * half, area.y, half, BUTTON_H);
        let color = if b == view.board {
            theme::GOLD
        } else {
            theme::MUTED
        };
        button(
            buf,
            &mut m.hits,
            m.press,
            r,
            "",
            board_name(b),
            color,
            Some(Hit::Leaderboard(b)),
        );
    }

    // Bas de l'écran : état, explication, puis les deux boutons.
    let text_w = area.width.saturating_sub(4) as usize;
    let (status, status_color) = view.status();
    let mut notes: Vec<(String, Rgb)> = draw::wrap(&status, text_w)
        .into_iter()
        .map(|l| (l, status_color))
        .collect();
    if let Some(join) = view.how_to_join(true) {
        notes.extend(
            draw::wrap(join, text_w)
                .into_iter()
                .map(|l| (l, theme::MUTED)),
        );
    }
    let actions_y = area.bottom().saturating_sub(BUTTON_H);
    let notes_y = actions_y.saturating_sub(notes.len() as u16 + 1);
    let list = Rect::new(
        area.x,
        area.y + BUTTON_H + 1,
        area.width,
        notes_y.saturating_sub(area.y + BUTTON_H + 1),
    );

    let right = area.right().saturating_sub(2);
    match &view.standings {
        Some(st) if !st.entries.is_empty() => {
            let (top, mine) = visible_entries(st, 20);
            let mut rows: Vec<Option<&application::Entry>> = top.into_iter().map(Some).collect();
            if let Some(e) = mine {
                rows.push(None);
                rows.push(Some(e));
            }
            set_scroll_max(m, SAVE, rows.len() as u16, list.height);
            let scroll = m.scroll[SAVE];
            for (i, row) in rows.iter().enumerate() {
                let Some(r) = place(list, scroll, i as u16, 1) else {
                    continue;
                };
                let Some(e) = row else {
                    draw::text(buf, r.x + 3, r.y, "…", theme::fg(theme::GREY), right);
                    continue;
                };
                if e.me {
                    draw::fill_bg(buf, Rect::new(r.x, r.y, r.width, 1), theme::SELECT_BG);
                }
                let rank = format!("{:>3}", e.rank);
                let x = draw::text(
                    buf,
                    r.x + 1,
                    r.y,
                    &rank,
                    theme::bold(rank_color(e.rank)),
                    right,
                );
                let result = entry_result(e, view.board);
                let mut rx = right.saturating_sub(result.chars().count() as u16);
                if let Some((px, text)) = prestige_slot(e, view.board, x + 1, rx) {
                    draw::text(buf, px, r.y, &text, theme::fg(theme::MUTED), rx);
                    rx = px;
                }
                let color = if e.me { theme::GOLD } else { theme::TEXT };
                draw::text(
                    buf,
                    x + 1,
                    r.y,
                    &crate::widgets::leaderboard::pseudo_label(e),
                    theme::bold(color),
                    rx.saturating_sub(1),
                );
                draw::text_right(buf, right, r.y, &result, theme::fg(theme::CYAN), r.x);
            }
            scrollbar(buf, list, scroll, m.scroll_max[SAVE]);
        }
        Some(_) => {
            let empty = match view.board {
                Board::General => "Aucun joueur pour l'instant.",
                Board::Daily => "Personne n'a encore joué le défi d'aujourd'hui.",
            };
            for (i, l) in draw::wrap(empty, text_w).iter().enumerate() {
                draw::text(
                    buf,
                    area.x + 2,
                    list.y + i as u16,
                    l,
                    theme::fg(theme::GREY),
                    area.right(),
                );
            }
        }
        None => {}
    }

    for (i, (l, c)) in notes.iter().enumerate() {
        draw::text(
            buf,
            area.x + 2,
            notes_y + i as u16,
            l,
            theme::fg(*c),
            area.right(),
        );
    }
    let (label, req) = match (&view.pseudo, view.linked) {
        (Some(_), _) => ("Changer de pseudo", Request::Pseudo),
        (None, true) => ("Choisir un pseudo", Request::Pseudo),
        (None, false) => ("Synchroniser", Request::Sync),
    };
    let r = Rect::new(area.x + 1, actions_y, half, BUTTON_H);
    button(
        buf,
        &mut m.hits,
        m.press,
        r,
        "",
        label,
        theme::GOLD,
        Some(Hit::Request(req)),
    );
    let r = Rect::new(area.x + 1 + half, actions_y, half, BUTTON_H);
    button(
        buf,
        &mut m.hits,
        m.press,
        r,
        "",
        "Voir le site",
        theme::CYAN,
        Some(Hit::Request(Request::OpenSite)),
    );
}

/// Sauver : le classement en haut (il demande la synchronisation), puis la
/// synchronisation, l'export et l'import de la sauvegarde.
fn render_save(
    buf: &mut Buffer,
    area: Rect,
    m: &mut MobileUi,
    version: &str,
    update: Option<&str>,
    leaderboard: &crate::widgets::leaderboard::LeaderboardView,
) {
    // Bas : synchro, blanc, export + import, version.
    let save_h = BUTTON_H + 1 + BUTTON_H + 1;
    let top = Rect::new(
        area.x,
        area.y,
        area.width,
        area.height.saturating_sub(save_h + 1),
    );
    render_leaderboard(buf, top, m, leaderboard);
    let w = area.width.saturating_sub(2);
    let half = w / 2;
    let mut y = area.bottom().saturating_sub(save_h);
    let r = Rect::new(area.x + 1, y, w, BUTTON_H);
    button(
        buf,
        &mut m.hits,
        m.press,
        r,
        "",
        "Synchroniser entre appareils",
        theme::CYAN,
        Some(Hit::Request(Request::Sync)),
    );
    y += BUTTON_H + 1;
    for (i, (label, req, color)) in [
        ("Exporter", Request::ExportSave, theme::GOLD),
        ("Importer", Request::ImportSave, theme::FOCUS),
    ]
    .into_iter()
    .enumerate()
    {
        let r = Rect::new(
            area.x + 1 + i as u16 * half,
            y.saturating_sub(1),
            half,
            BUTTON_H,
        );
        button(
            buf,
            &mut m.hits,
            m.press,
            r,
            "",
            label,
            color,
            Some(Hit::Request(req)),
        );
    }
    // Version ; une nouvelle version (APK) se touche pour ouvrir sa page.
    let y = area.bottom().saturating_sub(1);
    match update {
        Some(new) => {
            let v = format!("Version {version} · {new} disponible ›");
            draw::text(
                buf,
                area.x + 2,
                y,
                &v,
                theme::bold(theme::CYAN),
                area.right(),
            );
            m.hits.add(
                Rect::new(area.x, y, area.width, 1),
                Hit::Request(Request::OpenUpdate),
            );
        }
        None => {
            let v = format!("Version {version}");
            draw::text(buf, area.x + 2, y, &v, theme::fg(theme::GREY), area.right());
        }
    }
}

// ----------------------------------------------------------------------
// Fiche détail
// ----------------------------------------------------------------------

fn detail_lines(ctx: &Ctx, d: Detail, width: usize) -> (String, Vec<(String, Style)>) {
    match d {
        Detail::Achievement(i) => {
            let Some(a) = ctx.catalog.achievements.get(i) else {
                return ("Succès".into(), Vec::new());
            };
            let done = ctx.snap.achievements.get(i).copied().unwrap_or(false);
            let mut lines: Vec<(String, Style)> = draw::wrap(&touchify(a.description), width)
                .into_iter()
                .map(|l| (l, theme::fg(theme::TEXT)))
                .collect();
            lines.push((String::new(), Style::default()));
            lines.push(if done {
                ("★ Obtenu".into(), theme::bold(theme::GOLD))
            } else {
                ("○ Pas encore".into(), theme::fg(theme::GREY))
            });
            (a.name.to_string(), lines)
        }
        Detail::Relic(i) => {
            let name = ctx.catalog.relics.get(i).map(|r| r.name).unwrap_or("?");
            let shown = if ctx.snap.relics.get(i).is_some_and(|v| v.rarity.is_some()) {
                name
            } else {
                "Relique inconnue"
            };
            (
                shown.to_string(),
                super::cosmos::relic_sheet(ctx, i, width).0,
            )
        }
        Detail::Generator(id) => {
            let name = ctx.catalog.generator(id).map(|g| g.name).unwrap_or("?");
            let lines = ctx
                .snap
                .generators
                .iter()
                .find(|g| g.id == id)
                .map(|g| generators::detail_lines(ctx, g, width))
                .unwrap_or_default();
            (name.to_string(), lines)
        }
        Detail::Upgrade(id) => (
            "Amélioration".to_string(),
            upgrades::detail_lines(ctx, id, width)
                .into_iter()
                .map(|(l, s)| (touchify(&l), s))
                .collect(),
        ),
        Detail::Perk(i) => {
            let name = ctx
                .snap
                .perks
                .get(i)
                .and_then(|p| ctx.catalog.perk(p.id))
                .map(|p| p.name)
                .unwrap_or("?");
            let (desc, hint) = shop::detail(ctx, ShopItem::Perk(i));
            (name.to_string(), wrap_pair(&desc, &hint, width))
        }
        Detail::Constellation(i) => {
            let name = ctx
                .snap
                .constellations
                .get(i)
                .and_then(|c| ctx.catalog.constellation(c.id))
                .map(|c| c.name)
                .unwrap_or("?");
            let (desc, hint) = shop::detail(ctx, ShopItem::Constellation(i));
            (name.to_string(), wrap_pair(&desc, &hint, width))
        }
    }
}

fn wrap_pair(desc: &str, hint: &str, width: usize) -> Vec<(String, Style)> {
    let hint = hint
        .replace(
            "[Entrée] pour l'acheter.",
            "Touche le bouton pour l'acheter.",
        )
        .replace("[Entrée] →", "Prochain niveau →")
        .replace(" [P]", "");
    let mut out: Vec<(String, Style)> = draw::wrap(&touchify(desc), width)
        .into_iter()
        .map(|l| (l, theme::fg(theme::TEXT)))
        .collect();
    out.push((String::new(), Style::default()));
    out.extend(
        draw::wrap(&hint, width)
            .into_iter()
            .map(|l| (l, theme::fg(theme::CYAN))),
    );
    out
}

fn render_detail(buf: &mut Buffer, area: Rect, ctx: &Ctx, d: Detail, m: &mut MobileUi) {
    let width = area.width.saturating_sub(4) as usize;
    let (title, lines) = detail_lines(ctx, d, width);
    let action = match d {
        Detail::Relic(i) => super::cosmos::relic_sheet(ctx, i, width).1,
        _ => None,
    };
    let extra = if action.is_some() { BUTTON_H + 1 } else { 0 };
    let h = (lines.len() as u16 + 4 + extra).min(area.height);
    let r = Rect::new(area.x, area.bottom() - h, area.width, h);
    draw::clear(buf, r);
    draw::fill_bg(buf, r, theme::SELECT_BG);
    draw::card(buf, r, r, theme::FOCUS);
    let t = format!(" {title} ");
    draw::text(
        buf,
        r.x + 2,
        r.y,
        &t,
        theme::bold(theme::FOCUS),
        r.right() - 1,
    );
    for (i, (l, style)) in lines.iter().enumerate() {
        let y = r.y + 1 + i as u16;
        if y + 2 + extra >= r.bottom() {
            break;
        }
        draw::text(buf, r.x + 2, y, l, *style, r.right() - 1);
    }
    let close = "toucher pour fermer";
    draw::text_right(
        buf,
        r.right() - 2,
        r.bottom() - 1,
        close,
        theme::fg(theme::MUTED),
        r.x,
    );
    // Fermer d'un toucher n'importe où, sauf sur le bouton de la fiche.
    m.hits.add(area, Hit::CloseDetail);
    if let Some((label, color, hit)) = action {
        let b = Rect::new(
            r.x + 2,
            r.bottom() - 1 - BUTTON_H,
            r.width.saturating_sub(4),
            BUTTON_H,
        );
        button(buf, &mut m.hits, m.press, b, "", &label, color, Some(hit));
    }
}

// ----------------------------------------------------------------------
// Écrans hérités du terminal : rangée de boutons tactiles
// ----------------------------------------------------------------------

/// Boutons qui pilotent une popup du terminal (affichée en grille dense).
pub fn render_controls(buf: &mut Buffer, area: Rect, ui: &Ui, m: &mut MobileUi) {
    m.hits.clear();
    // En grille dense, les cellules sont deux fois plus petites : boutons plus hauts.
    let h = 5u16.min(area.height);
    let mut rows: Vec<Vec<(String, Hit, Rgb)>> = Vec::new();
    let key =
        |label: &str, intent: Intent, color: Rgb| (label.to_string(), Hit::Key(intent), color);
    let arrows = vec![
        key("◀", Intent::PrevPanel, theme::BORDER),
        key("▲", Intent::Up, theme::BORDER),
        key("▼", Intent::Down, theme::BORDER),
        key("▶", Intent::NextPanel, theme::BORDER),
    ];
    if let Some(p) = ui.portal {
        let mut r = vec![key("◀", Intent::PrevPanel, theme::BORDER)];
        if p.choose {
            r.push(key("Choisir cet univers", Intent::Buy, theme::PINK));
        } else {
            r.push(key("Fermer", Intent::Escape, theme::GREY));
        }
        r.push(key("▶", Intent::NextPanel, theme::BORDER));
        rows.push(r);
    } else if ui.popup.is_some() {
        rows.push(vec![
            key("Non", Intent::No, theme::GREY),
            key("Oui", Intent::Yes, theme::PINK),
        ]);
    } else if ui.event.is_some() {
        rows.push(vec![
            key("▲", Intent::Up, theme::BORDER),
            key("▼", Intent::Down, theme::BORDER),
            key("Plus tard", Intent::Escape, theme::GREY),
            key("Choisir", Intent::Buy, theme::GOLD),
        ]);
    } else if ui.mega.is_some() {
        let mut structures = Vec::new();
        for i in 0..6 {
            structures.push(key(&format!("{}", i + 1), Intent::QuickBuy(i), theme::GOLD));
        }
        structures.push(key("Démolir", Intent::Challenges, theme::RED));
        rows.push(structures);
        let mut r = arrows.clone();
        r.push(key("OK", Intent::Buy, theme::GOLD));
        r.push(key("✕", Intent::Escape, theme::GREY));
        rows.push(r);
    } else if ui.starmap.is_some() {
        let mut r = arrows.clone();
        r.push(key("Envoyer", Intent::Buy, theme::GOLD));
        r.push(key("Auto", Intent::BuyAll, theme::CYAN));
        r.push(key("✕", Intent::Escape, theme::GREY));
        rows.push(r);
    } else {
        let mut r = arrows;
        r.push(key("OK", Intent::Buy, theme::GOLD));
        r.push(key("✕", Intent::Escape, theme::GREY));
        rows.push(r);
    }
    let total_h = h * rows.len() as u16;
    let top = area.bottom().saturating_sub(total_h);
    let strip = Rect::new(area.x, top, area.width, total_h);
    draw::clear(buf, strip);
    draw::fill_bg(buf, strip, theme::BLACK);
    for (ri, row) in rows.iter().enumerate() {
        let y = top + ri as u16 * h;
        let n = row.len() as u16;
        let w = area.width / n.max(1);
        for (i, (label, hit, color)) in row.iter().enumerate() {
            let x = area.x + i as u16 * w;
            let width = if i as u16 == n - 1 {
                area.right() - x
            } else {
                w
            };
            let r = Rect::new(x, y, width, h);
            button(buf, &mut m.hits, m.press, r, "", label, *color, Some(*hit));
        }
    }
}
