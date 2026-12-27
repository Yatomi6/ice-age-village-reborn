//! Panneau Succès (`21_005`, `IceAgeNewAchievements`), module dédié.
//!
//! Extrait de `main.rs` par C25 sans changement de rendu. Le kit commun
//! (`Ui`, `Rect`, `Effect`, `Align`, `label`, `with_alpha`, couleurs) reste
//! dans `main.rs`/`ui_reborn.rs`. Provenance : `research/65-ui-socle.md`,
//! table `21_005`, confiance élevée sur la table.

use super::*;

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

pub(super) fn achievement_rows(
    log: &AchievementLog,
    lang: &HashMap<String, String>,
    level: u32,
    filter: Option<bool>,
) -> Vec<(String, bool)> {
    log.defs()
        .iter()
        .filter_map(|def| {
            let done = log.is_unlocked(&def.name);
            if filter.is_some_and(|want| want != done) {
                return None;
            }
            let mut fields = Vec::new();
            if def.kind() == 2 && def.threshold() > 0 {
                fields.push(format!(
                    "{}/{}",
                    if done {
                        def.threshold()
                    } else {
                        level.min(def.threshold())
                    },
                    def.threshold()
                ));
            }
            for key in [&def.loc_title, &def.loc_desc] {
                if let Some(text) = ui_reborn::localized(lang, key) {
                    fields.push(text.replace('\n', " "));
                }
            }
            if fields.is_empty() {
                fields.push(ui_minigames::undecoded_label(lang));
            }
            Some((row_line(&fields.join(" — "), done), done))
        })
        .collect()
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
    draw_achievements_page(ui, sess, start, fx, debug, None);
}

pub(super) fn draw_achievements_page(
    ui: &Ui,
    sess: &Session,
    start: usize,
    fx: Effect,
    debug: bool,
    filter: Option<bool>,
) {
    let log = sess.achievements();
    let title = format!("{} / {}", log.unlocked_count(), log.defs().len());
    let (px, py, pw, ph) = ui.panel(fx, &title, false);
    let a = fx.alpha;

    let dim = with_alpha(Color::from_rgba(225, 235, 245, 255), a);
    let lines = achievement_rows(log, ui.lang, sess.simulation().game().level, filter);
    let mut y = py + HEADER_OFFSET;
    let rows = panel_rows(ph);
    let start = start.min(lines.len().saturating_sub(1));
    for (line, done) in lines.into_iter().skip(start).take(rows) {
        let col = if done {
            with_alpha(Color::from_rgba(120, 255, 140, 255), a)
        } else {
            dim
        };

        let fit = ui.fit(&line, pw - 40.0, 0.58);
        ui.text(&fit, px + 16.0, y, 0.58, col, Align::Left, fx);
        y += ROW_STEP;
    }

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
            (HEADER_OFFSET, ROW_STEP, DEBUG_HINT),
            (60.0, 15.0, "[R6] Echap: retour")
        );
    }

    #[test]
    fn earned_once() {
        use reborn_formats::{collections::AchievementDef, table_roundtrip::encode_achievements};
        let defs = ["a", "b"].map(|name| AchievementDef {
            name: name.into(),
            a: 2,
            loc_title: "title".into(),
            loc_desc: "desc".into(),
            reference: String::new(),
            vals: [2, 0, 0, 0, 0, 0],
        });
        let table = encode_achievements(&defs).unwrap();
        let mut log = AchievementLog::from_table(&table).unwrap();
        let lang = HashMap::from([("title".into(), "T".into()), ("desc".into(), "D".into())]);
        assert!(log.on_level(1).is_empty());
        assert!(achievement_rows(&log, &lang, 1, Some(true)).is_empty());
        assert_eq!(
            achievement_rows(&log, &lang, 1, Some(false))[0].0,
            "[ ] 1/2 — T — D"
        );
        assert_eq!(log.on_level(2).len(), 2);
        assert_eq!(log.take_sns_notifications().len(), 2);
        let save = log.to_plaintext();
        assert_eq!(achievement_rows(&log, &lang, 2, Some(true)).len(), 2);
        assert_eq!(log.to_plaintext(), save);
        let mut restored = AchievementLog::from_plaintext(&table, &save).unwrap();
        restored.take_sns_notifications();
        assert!(restored.on_level(2).is_empty());
        assert!(restored.take_sns_notifications().is_empty());
        assert_eq!(
            achievement_rows(&restored, &HashMap::new(), 2, None)[0].0,
            "[x] 2/2"
        );
    }
}
