//! Fin de l'Acte IV : le Cosmos s'éveille. La grande cinématique de fin.
//!
//! 0 s la grille des mégastructures s'allume case par case, puis bat comme un
//! cœur · 6 s éclair blanc, « LE COSMOS S'ÉVEILLE » · 10 s le voyage, un acte
//! toutes les 5 s, chacun avec son décor · 30 s le générique · 38 s le
//! remerciement · 44 s l'invitation à la Nouvelle Genèse, qui reste à l'écran.
//! On peut sauter à l'invitation dès 5 s.

use std::cell::Cell;
use std::f64::consts::TAU;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::bigfont;
use crate::draw;
use crate::fx::color::gradient_cyclic;
use crate::fx::easing::ease_out_cubic;
use crate::fx::effects;
use crate::fx::rng::hash3;
use crate::fx::Rgb;
use crate::screens::bigbang::SPECTRUM;
use crate::theme;
use crate::widgets::portals::draw_vortex;

const AWAKE: f64 = 6.0;
const TITLE_AT: f64 = 6.0;
const CHAPTERS_AT: f64 = 10.0;
const CHAPTER: f64 = 5.0;
const CREDITS_AT: f64 = 30.0;
const THANKS_AT: f64 = 38.0;
/// L'invitation à la Genèse : la cinématique s'y arrête.
pub const INVITE_AT: f64 = 44.0;
/// On peut sauter à l'invitation après ce délai.
pub const SKIPPABLE_AT: f64 = 5.0;

const GRID_W: usize = 9;
const GRID_H: usize = 5;

/// Un acte du voyage : titre, moment atteint, chiffres.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub title: String,
    pub when: String,
    pub lines: Vec<String>,
}

/// Tout ce que la cinématique raconte.
#[derive(Clone, Debug, PartialEq)]
pub struct FinaleData {
    pub chapters: Vec<Chapter>,
    /// Remerciement personnel (« Merci, Nova : … »).
    pub thanks: Vec<String>,
    /// Étincelles qu'une Genèse rapporterait.
    pub sparks: u32,
    /// Cases de la grille bâties (pour l'éveil).
    pub built: Vec<bool>,
}

pub struct FinaleSequence {
    pub start: f64,
    data: FinaleData,
    /// Sautée : l'invitation s'affiche tout de suite.
    skipped_at: Option<f64>,
    /// Boutons de l'invitation (pour le toucher) : découvrir, rester.
    pub buttons: Cell<Option<(Rect, Rect)>>,
    /// Écran tactile : pas de touches du clavier dans les textes.
    touch: bool,
}

impl FinaleSequence {
    pub fn new(now: f64, data: FinaleData) -> Self {
        FinaleSequence {
            start: now,
            data,
            skipped_at: None,
            buttons: Cell::new(None),
            touch: false,
        }
    }

    /// Version tactile (téléphone).
    pub fn for_touch(mut self) -> Self {
        self.touch = true;
        self
    }

    /// Temps de la cinématique (l'invitation dès qu'elle est sautée).
    pub fn t(&self, now: f64) -> f64 {
        match self.skipped_at {
            Some(at) => INVITE_AT + (now - at).max(0.0),
            None => now - self.start,
        }
    }

    pub fn can_skip(&self, now: f64) -> bool {
        self.t(now) >= SKIPPABLE_AT
    }

    pub fn inviting(&self, now: f64) -> bool {
        self.t(now) >= INVITE_AT
    }

    pub fn skip(&mut self, now: f64) {
        if self.skipped_at.is_none() && !self.inviting(now) {
            self.skipped_at = Some(now);
        }
    }

    pub fn render(&self, buf: &mut Buffer, area: Rect, now: f64) {
        let t = self.t(now);
        if t < 0.0 {
            return;
        }
        self.buttons.set(None);
        if t < AWAKE {
            self.render_awakening(buf, area, now, t);
            return;
        }
        draw::clear(buf, area);
        self.stars(buf, area, now, 1.0);
        if t < CHAPTERS_AT {
            self.render_title(buf, area, now, t);
        } else if t < CREDITS_AT {
            self.render_chapter(buf, area, now, t);
        } else if t < THANKS_AT {
            self.render_credits(buf, area, now, t);
        } else if t < INVITE_AT {
            self.render_thanks(buf, area, now, t);
        } else {
            self.render_invite(buf, area, now, t);
        }
        if self.can_skip(now) && !self.inviting(now) {
            let hint = if self.touch {
                "toucher pour passer"
            } else {
                "[Entrée] passer"
            };
            let w = hint.chars().count() as u16;
            draw::text(
                buf,
                area.right().saturating_sub(w + 1),
                area.bottom().saturating_sub(1),
                hint,
                theme::fg(theme::GREY),
                area.right(),
            );
        }
    }

    /// Étoiles fixes qui scintillent.
    fn stars(&self, buf: &mut Buffer, area: Rect, now: f64, alpha: f64) {
        let n = (area.width as usize * area.height as usize / 18).min(400);
        for i in 0..n as i64 {
            let x = area.x as f64 + hash3(i, 1, 7) * area.width as f64;
            let y = area.y as f64 + hash3(i, 2, 7) * area.height as f64;
            let tw = 0.5 + 0.5 * (now * (0.6 + hash3(i, 3, 7)) + i as f64).sin();
            let c = Rgb(70, 80, 120)
                .lerp(theme::WHITE, tw * 0.6)
                .dim(1.0 - alpha);
            let ch = if tw > 0.92 { '✦' } else { '·' };
            draw::put(buf, area, x as i32, y as i32, ch, c);
        }
    }

    /// La grille s'allume case par case, puis bat comme un cœur.
    fn render_awakening(&self, buf: &mut Buffer, area: Rect, now: f64, t: f64) {
        effects::fade(buf, area, (t / 1.0).min(0.9));
        let cw = 4u16;
        let ch = 2u16;
        let gw = GRID_W as u16 * cw;
        let gh = GRID_H as u16 * ch;
        let x0 = area.x + area.width.saturating_sub(gw) / 2;
        let y0 = area.y + area.height.saturating_sub(gh) / 2;
        let lit = ((t / 3.5) * (GRID_W * GRID_H) as f64) as usize;
        let beat = if t > 3.5 {
            (0.5 + 0.5 * ((t - 3.5) * 5.0).sin()).powi(2)
        } else {
            0.0
        };
        for row in 0..GRID_H {
            for col in 0..GRID_W {
                let i = row * GRID_W + col;
                // Allumage en spirale depuis le centre : distance au cœur.
                let dx = col as f64 - (GRID_W / 2) as f64;
                let dy = (row as f64 - (GRID_H / 2) as f64) * 2.0;
                let order = ((dx * dx + dy * dy).sqrt() * 4.0) as usize;
                let on = order <= lit;
                let built = self.data.built.get(i).copied().unwrap_or(false);
                let base = if built {
                    theme::GOLD
                } else {
                    Rgb(110, 230, 255)
                };
                let c = if on {
                    base.glow(0.2 + 0.6 * beat)
                } else {
                    Rgb(40, 45, 70)
                };
                let glyph = if built { '◆' } else { '◇' };
                let x = x0 + col as u16 * cw + 1;
                let y = y0 + row as u16 * ch;
                draw::put_styled(buf, area, x as i32, y as i32, glyph, theme::bold(c));
            }
        }
        // Ondes qui gagnent tout l'écran.
        if t > 3.5 {
            let cx = area.x as f64 + area.width as f64 / 2.0;
            let cy = area.y as f64 + area.height as f64 / 2.0;
            for k in 0..3 {
                let r = ((t - 3.5) * 14.0 - k as f64 * 6.0).max(0.0);
                if r <= 0.0 {
                    continue;
                }
                let steps = (r * 6.0).max(12.0) as usize;
                for s in 0..steps {
                    let a = s as f64 / steps as f64 * TAU;
                    let x = cx + r * a.cos();
                    let y = cy + r * a.sin() / 2.0;
                    let c =
                        gradient_cyclic(&SPECTRUM, a / TAU + now * 0.3).dim((r / 60.0).min(0.8));
                    draw::put(buf, area, x as i32, y as i32, '·', c);
                }
            }
        }
    }

    /// Éclair blanc, puis le titre en grandes lettres aux couleurs du spectre.
    fn render_title(&self, buf: &mut Buffer, area: Rect, now: f64, t: f64) {
        let e = t - TITLE_AT;
        let cx = area.x as f64 + area.width as f64 / 2.0;
        let cy = area.y as f64 + area.height as f64 / 2.0;
        draw_vortex(
            buf,
            area,
            cx,
            cy,
            2.0 + ease_out_cubic((e / 3.0).min(1.0))
                * area.width.min(area.height * 2) as f64
                * 0.45,
            now * 0.5,
            &[Rgb(255, 120, 200), Rgb(110, 230, 255), Rgb(255, 205, 90)],
            0.35,
        );
        let lines = ["LE COSMOS", "S'ÉVEILLE"];
        let big = lines
            .iter()
            .all(|l| bigfont::text_width(l) + 4 <= area.width);
        let mid = area.y + area.height / 2;
        for (k, text) in lines.iter().enumerate() {
            if big {
                let tw = bigfont::text_width(text);
                let x0 = area.x + (area.width - tw) / 2;
                let y0 = (mid + k as u16 * 4).saturating_sub(4);
                draw::clear(buf, Rect::new(x0.saturating_sub(1), y0, tw + 2, 3));
                bigfont::layout(text, |dx, dy, _, ch| {
                    let c = gradient_cyclic(&SPECTRUM, dx as f64 / 30.0 - now * 0.35);
                    draw::put_styled(
                        buf,
                        area,
                        (x0 + dx) as i32,
                        (y0 + dy) as i32,
                        ch,
                        theme::bold(c),
                    );
                });
            } else {
                centered(buf, area, mid + k as u16, text, theme::bold(theme::GOLD));
            }
        }
        if e < 0.6 {
            effects::flash(buf, area, theme::WHITE, 1.0 - e / 0.6);
        }
    }

    /// Un acte : son décor, son titre, ses chiffres, en fondu.
    fn render_chapter(&self, buf: &mut Buffer, area: Rect, now: f64, t: f64) {
        let e = t - CHAPTERS_AT;
        let index = ((e / CHAPTER) as usize).min(self.data.chapters.len().saturating_sub(1));
        let local = e - index as f64 * CHAPTER;
        let alpha = (local / 0.8)
            .min(1.0)
            .min((CHAPTER - local) / 0.8)
            .clamp(0.0, 1.0);
        let cx = area.x as f64 + area.width as f64 / 2.0;
        let cy = area.y as f64 + area.height as f64 / 2.0;
        match index {
            // Acte I : la poussière qui tourbillonne vers la fonderie.
            0 => {
                for i in 0..160 {
                    let a = hash3(i, 5, 1) * TAU + now * (0.2 + hash3(i, 6, 1));
                    let r = (0.15 + 0.85 * hash3(i, 7, 1)) * area.width as f64 * 0.5;
                    let x = cx + r * a.cos();
                    let y = cy + r * a.sin() / 2.0;
                    let c = theme::GOLD.dim(1.0 - alpha * 0.7);
                    draw::put(buf, area, x as i32, y as i32, '·', c);
                }
            }
            // Acte II : le vortex du Grand Attracteur.
            1 => draw_vortex(
                buf,
                area,
                cx,
                cy,
                area.width.min(area.height * 2) as f64 * 0.42,
                now * 0.6,
                &[Rgb(255, 210, 110), Rgb(190, 110, 255), Rgb(90, 150, 255)],
                0.4 * alpha,
            ),
            // Acte III : des systèmes reliés par des routes.
            2 => {
                let pts: Vec<(f64, f64)> = (0..14)
                    .map(|i| {
                        (
                            area.x as f64 + (0.08 + 0.84 * hash3(i, 9, 2)) * area.width as f64,
                            area.y as f64 + (0.1 + 0.8 * hash3(i, 10, 2)) * area.height as f64,
                        )
                    })
                    .collect();
                for w in pts.windows(2) {
                    let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                    let steps = ((x1 - x0).abs().max((y1 - y0).abs()) as usize).max(1);
                    for s in 0..steps {
                        let p = s as f64 / steps as f64;
                        let c = Rgb(110, 230, 255).dim(1.0 - alpha * 0.5);
                        draw::put(
                            buf,
                            area,
                            (x0 + (x1 - x0) * p) as i32,
                            (y0 + (y1 - y0) * p) as i32,
                            '·',
                            c,
                        );
                    }
                }
                for (x, y) in pts {
                    draw::put_styled(
                        buf,
                        area,
                        x as i32,
                        y as i32,
                        '✶',
                        theme::bold(theme::CYAN.dim(1.0 - alpha)),
                    );
                }
            }
            // Acte IV : la grille vivante.
            _ => {
                let pulse = 0.5 + 0.5 * (now * 3.0).sin();
                for row in 0..GRID_H {
                    for col in 0..GRID_W {
                        let x = cx - (GRID_W as f64 * 4.0) / 2.0 + col as f64 * 4.0;
                        let y = cy - GRID_H as f64 + row as f64 * 2.0;
                        let built = self
                            .data
                            .built
                            .get(row * GRID_W + col)
                            .copied()
                            .unwrap_or(false);
                        let c = if built {
                            theme::GOLD.glow(0.3 * pulse)
                        } else {
                            Rgb(60, 70, 110)
                        };
                        draw::put(buf, area, x as i32, y as i32, '◆', c.dim(1.0 - alpha * 0.6));
                    }
                }
            }
        }
        let Some(ch) = self.data.chapters.get(index) else {
            return;
        };
        let block: Vec<(String, Rgb, bool)> =
            std::iter::once((ch.title.clone(), theme::GOLD, true))
                .chain(std::iter::once((ch.when.clone(), theme::CYAN, false)))
                .chain(std::iter::once((String::new(), theme::TEXT, false)))
                .chain(ch.lines.iter().map(|l| (l.clone(), theme::TEXT, false)))
                .collect();
        self.block(buf, area, &block, alpha);
    }

    fn render_credits(&self, buf: &mut Buffer, area: Rect, now: f64, t: f64) {
        let e = t - CREDITS_AT;
        let alpha = (e / 1.0)
            .min(1.0)
            .min((THANKS_AT - t) / 0.8)
            .clamp(0.0, 1.0);
        let pulse = gradient_cyclic(&SPECTRUM, now * 0.2);
        let lines = vec![
            ("FONDERIE STELLAIRE".to_string(), pulse, true),
            (String::new(), theme::TEXT, false),
            ("Conçu et forgé par Ajustor".to_string(), theme::TEXT, true),
            (String::new(), theme::TEXT, false),
            (
                "Quatre actes, quinze univers, seize reliques".to_string(),
                theme::MUTED,
                false,
            ),
            (
                "et une poussière d'étoile à la fois.".to_string(),
                theme::MUTED,
                false,
            ),
        ];
        self.block(buf, area, &lines, alpha);
    }

    fn render_thanks(&self, buf: &mut Buffer, area: Rect, now: f64, t: f64) {
        let e = t - THANKS_AT;
        let alpha = (e / 1.0)
            .min(1.0)
            .min((INVITE_AT - t) / 0.8)
            .clamp(0.0, 1.0);
        let glow = 0.5 + 0.5 * (now * 2.0).sin();
        let mut lines: Vec<(String, Rgb, bool)> = Vec::new();
        for (i, l) in self.data.thanks.iter().enumerate() {
            let c = if i == 0 {
                theme::GOLD.glow(0.3 * glow)
            } else {
                theme::TEXT
            };
            lines.push((l.clone(), c, i == 0));
        }
        self.block(buf, area, &lines, alpha);
    }

    /// L'invitation : une carte et deux choix.
    fn render_invite(&self, buf: &mut Buffer, area: Rect, now: f64, t: f64) {
        let alpha = ((t - INVITE_AT) / 1.0).clamp(0.0, 1.0);
        let cx = area.x as f64 + area.width as f64 / 2.0;
        let cy = area.y as f64 + area.height as f64 / 2.0;
        draw_vortex(
            buf,
            area,
            cx,
            cy - 3.0,
            area.width.min(area.height * 2) as f64 * 0.3,
            now * 0.8,
            &[theme::GOLD, Rgb(255, 120, 200), theme::WHITE],
            0.35 * alpha,
        );
        let lines = vec![
            (
                "✦ UNE NOUVELLE GENÈSE T'ATTEND ✦".to_string(),
                theme::GOLD,
                true,
            ),
            (String::new(), theme::TEXT, false),
            (
                "Tout recommencer, Actes I à IV, en plus grand :".to_string(),
                theme::TEXT,
                false,
            ),
            (
                format!(
                    "+{} Étincelles, production ×10 et fragments ×2 pour toujours.",
                    self.data.sparks
                ),
                theme::CYAN,
                false,
            ),
            (
                "Succès, statistiques et Arbre de la Genèse sont gardés.".to_string(),
                theme::MUTED,
                false,
            ),
        ];
        let top = self.block(buf, area, &lines, alpha);
        if alpha < 1.0 {
            return;
        }
        // Deux boutons sous le texte.
        let y = (top + lines.len() as u16 + 1).min(area.bottom().saturating_sub(4));
        let labels = if self.touch {
            ["Découvrir la Genèse", "Rester ici"]
        } else {
            ["Découvrir la Genèse [Entrée]", "Rester ici [Échap]"]
        };
        let widths: Vec<u16> = labels
            .iter()
            .map(|l| l.chars().count() as u16 + 4)
            .collect();
        let total = widths[0] + widths[1] + 3;
        let stacked = total + 2 > area.width;
        let rects = if stacked {
            let w = widths[0].max(widths[1]).min(area.width.saturating_sub(2));
            let x = area.x + area.width.saturating_sub(w) / 2;
            (Rect::new(x, y, w, 3), Rect::new(x, y + 3, w, 3))
        } else {
            let x = area.x + area.width.saturating_sub(total) / 2;
            (
                Rect::new(x, y, widths[0], 3),
                Rect::new(x + widths[0] + 3, y, widths[1], 3),
            )
        };
        let pulse = 0.5 + 0.5 * (now * 2.5).sin();
        button(buf, area, rects.0, labels[0], theme::GOLD.glow(0.3 * pulse));
        button(buf, area, rects.1, labels[1], theme::GREY);
        self.buttons.set(Some(rects));
    }

    /// Bloc de lignes centré, en fondu ; renvoie sa première ligne.
    fn block(
        &self,
        buf: &mut Buffer,
        area: Rect,
        lines: &[(String, Rgb, bool)],
        alpha: f64,
    ) -> u16 {
        let n = lines.len() as u16;
        let top = (area.y + area.height / 2)
            .saturating_sub(n / 2 + 2)
            .max(area.y + 1);
        for (i, (text, color, bold)) in lines.iter().enumerate() {
            if text.is_empty() {
                continue;
            }
            let shown = draw::fit(text, area.width.saturating_sub(4) as usize);
            let w = shown.chars().count() as u16;
            let x = area.x + area.width.saturating_sub(w) / 2;
            let y = top + i as u16;
            if y >= area.bottom() {
                break;
            }
            draw::clear(buf, Rect::new(x.saturating_sub(1), y, w + 2, 1));
            let c = Rgb(10, 10, 20).lerp(*color, alpha);
            let style = if *bold { theme::bold(c) } else { theme::fg(c) };
            draw::text(buf, x, y, &shown, style, area.right());
        }
        top
    }
}

fn button(buf: &mut Buffer, clip: Rect, r: Rect, label: &str, color: Rgb) {
    let r = clip.intersection(r);
    if r.height < 3 || r.width < 4 {
        return;
    }
    draw::clear(buf, r);
    let top = format!("╭{}╮", "─".repeat(r.width as usize - 2));
    let bottom = format!("╰{}╯", "─".repeat(r.width as usize - 2));
    draw::text(buf, r.x, r.y, &top, theme::fg(color), r.right());
    draw::text(buf, r.x, r.y + 2, &bottom, theme::fg(color), r.right());
    draw::put(buf, clip, r.x as i32, (r.y + 1) as i32, '│', color);
    draw::put(
        buf,
        clip,
        r.right() as i32 - 1,
        (r.y + 1) as i32,
        '│',
        color,
    );
    let shown = draw::fit(label, r.width.saturating_sub(4) as usize);
    let w = shown.chars().count() as u16;
    draw::text(
        buf,
        r.x + (r.width.saturating_sub(w)) / 2,
        r.y + 1,
        &shown,
        theme::bold(color),
        r.right() - 1,
    );
}

fn centered(buf: &mut Buffer, area: Rect, y: u16, text: &str, style: ratatui::style::Style) {
    let w = text.chars().count() as u16;
    draw::text(
        buf,
        area.x + area.width.saturating_sub(w) / 2,
        y,
        text,
        style,
        area.right(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> FinaleData {
        FinaleData {
            chapters: (1..=4)
                .map(|i| Chapter {
                    title: format!("ACTE {i}"),
                    when: format!("atteint en {i} h"),
                    lines: vec![format!("chiffre {i}")],
                })
                .collect(),
            thanks: vec!["Merci, Nova !".into(), "Un cosmos entier.".into()],
            sparks: 61,
            built: vec![true; 45],
        }
    }

    fn text_at(f: &FinaleSequence, now: f64, w: u16, h: u16) -> String {
        let area = Rect::new(0, 0, w, h);
        let mut buf = Buffer::empty(area);
        f.render(&mut buf, area, now);
        (0..h)
            .map(|y| {
                (0..w)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    #[test]
    fn the_finale_tells_the_journey_then_invites_to_the_genesis() {
        let f = FinaleSequence::new(0.0, data());
        assert!(
            text_at(&f, 2.0, 100, 30).contains('◆'),
            "la grille s'allume"
        );
        for i in 0..4 {
            let at = CHAPTERS_AT + i as f64 * CHAPTER + 2.5;
            let text = text_at(&f, at, 100, 30);
            assert!(text.contains(&format!("ACTE {}", i + 1)), "{text}");
        }
        assert!(text_at(&f, CREDITS_AT + 3.0, 100, 30).contains("Conçu et forgé par Ajustor"));
        assert!(text_at(&f, THANKS_AT + 3.0, 100, 30).contains("Merci, Nova !"));
        let text = text_at(&f, INVITE_AT + 2.0, 100, 30);
        assert!(text.contains("UNE NOUVELLE GENÈSE T'ATTEND"), "{text}");
        assert!(text.contains("+61 Étincelles"));
        assert!(text.contains("Découvrir la Genèse"));
        assert!(f.buttons.get().is_some());
    }

    #[test]
    fn it_can_be_skipped_to_the_invitation_after_five_seconds() {
        let mut f = FinaleSequence::new(0.0, data());
        assert!(!f.can_skip(4.0) && f.can_skip(5.0));
        f.skip(6.0);
        assert!(f.inviting(6.0));
        // Écran de téléphone : boutons l'un sous l'autre, sans panique.
        let text = text_at(&f, 8.0, 44, 40);
        assert!(text.contains("Rester ici"), "{text}");
    }
}
