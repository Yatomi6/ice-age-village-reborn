//! Panneau Succès (`21_005`, `IceAgeNewAchievements`), module dédié.
//!
//! Extrait de `main.rs` par C25 sans changement de rendu. Le kit commun
//! (`Ui`, `Rect`, `Effect`, `Align`, `label`, `with_alpha`, couleurs) reste
//! dans `main.rs`/`ui_reborn.rs`. Provenance : `research/65-ui-socle.md`,
//! table `21_005`, confiance élevée sur la table.

use super::*;

const TITLE: &str = "Succès";
const HEADER_OFFSET: f32 = 60.0;
const ROW_STEP: f32 = 15.0;
const FOOTER_MARGIN: f32 = 80.0;
const DEBUG_HINT: &str = "[R6] Echap: retour";

fn panel_rows(ph: f32) -> usize {
    (((ph - FOOTER_MARGIN) / ROW_STEP).max(1.0)) as usize
}

fn row_line(title: &str, done: bool) -> String {
    format!("{} {}", if done { "[x]" } else { "[ ]" }, title)
}

/// Panneau Succès (`21_005`, `IceAgeNewAchievements`) : 37 entrées, titres
/// localisés `Achievement_*`.
pub(crate) fn draw_achievements_panel(
    ui: &Ui,
    sess: &Session,
    start: usize,
    fx: Effect,
    debug: bool,
) {
    let (px, py, pw, ph) = ui.panel(fx, TITLE, false);
    let a = fx.alpha;
    let gold = with_alpha(Color::from_rgba(255, 214, 90, 255), a);
    let dim = with_alpha(Color::from_rgba(225, 235, 245, 255), a);
    let defs = sess.achievements().defs();
    let mut y = py + HEADER_OFFSET;
    let rows = panel_rows(ph);
    for a_def in defs.iter().skip(start).take(rows) {
        let title = label(ui.lang, &a_def.loc_title, &a_def.name);
        let done = sess.achievements().is_unlocked(&a_def.name);
        let col = if done {
            with_alpha(Color::from_rgba(120, 255, 140, 255), a)
        } else {
            dim
        };
        let line = row_line(&title, done);
        let fit = ui.fit(&line, pw - 40.0, 0.58);
        ui.text(&fit, px + 16.0, y, 0.58, col, Align::Left, fx);
        y += ROW_STEP;
    }
    let _ = gold;
    if debug {
        ui.text(
            DEBUG_HINT,
            px + 14.0,
            py + ph - 10.0,
            0.5,
            dim,
            Align::Left,
            fx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn achievement_rows_and_lines_match_original_layout() {
        assert_eq!(panel_rows(180.0), 6);
        assert_eq!(panel_rows(80.0), 1);
        assert_eq!(panel_rows(0.0), 1);
        assert_eq!(row_line("Titre", true), "[x] Titre");
        assert_eq!(row_line("Titre", false), "[ ] Titre");
        assert_eq!(
            (TITLE, HEADER_OFFSET, ROW_STEP, DEBUG_HINT),
            ("Succès", 60.0, 15.0, "[R6] Echap: retour")
        );
    }
}
