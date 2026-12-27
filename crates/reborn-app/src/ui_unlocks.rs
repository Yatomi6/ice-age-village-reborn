//! Panneau Déblocages (L3) : paliers `21_018` avec condition de niveau.
//!
//! Extrait de `main.rs` par C25 sans changement de rendu. Le kit commun
//! (`Ui`, `Rect`, `Effect`, `Align`, `with_alpha`, couleurs) reste dans
//! `main.rs`/`ui_reborn.rs`. Provenance : `research/65-ui-socle.md`,
//! `docs/progress/progression-app.md`, table `21_018`.

use super::*;
use reborn_core::progression::check_unlock_tier;

const HEADER_OFFSET: f32 = 60.0;
const ROW_STEP: f32 = 15.0;
const FOOTER_MARGIN: f32 = 80.0;

fn panel_rows(ph: f32) -> usize {
    (((ph - FOOTER_MARGIN) / ROW_STEP).max(1.0)) as usize
}

fn row_line(name: &str, open: bool, need: u32, lang: &HashMap<String, String>) -> String {
    let level = ui_minigames::unlock_badge(lang, need).unwrap_or_else(|| need.to_string());
    format!("{} {} — {}", if open { "[x]" } else { "[ ]" }, level, name)
}

/// Paliers `21_018` avec leur état de déblocage au niveau courant :
/// `(libellé, débloqué, niveau requis)`.
pub(crate) fn unlock_tier_lines(
    tables: &ProgressionTables,
    level: u32,
    lang: &HashMap<String, String>,
) -> Vec<(String, bool, u32)> {
    tables
        .tiers
        .iter()
        .map(|tier| {
            let name = ui_reborn::localized(lang, &tier.desc_key)
                .unwrap_or_else(|| ui_minigames::undecoded_label(lang));
            let open = check_unlock_tier(tier, level).is_ok();
            (name, open, tier.level)
        })
        .collect()
}

/// Panneau Déblocages (L3) : paliers `21_018` avec condition de niveau.
pub(crate) fn draw_unlocks_panel(ui: &Ui, prog_tables: &ProgressionTables, level: u32, fx: Effect) {
    draw_unlocks_page(ui, prog_tables, level, fx, 0, None);
}
pub(super) fn draw_unlocks_page(
    ui: &Ui,
    prog_tables: &ProgressionTables,
    level: u32,
    fx: Effect,
    start: usize,
    filter: Option<bool>,
) {
    let title =
        ui_reborn::localized(ui.lang, "MessageLevelUpUnlock").unwrap_or_else(|| level.to_string());
    let (px, py, pw, ph) = ui.panel(fx, &title, false);
    let a = fx.alpha;
    let dim = with_alpha(Color::from_rgba(225, 235, 245, 255), a);
    let lines = unlock_tier_lines(prog_tables, level, ui.lang);
    let lines: Vec<_> = lines
        .into_iter()
        .filter(|(_, open, _)| filter.is_none_or(|f| f == *open))
        .collect();
    let start = start.min(lines.len().saturating_sub(1));
    let mut y = py + HEADER_OFFSET;
    if lines.is_empty() {
        ui.text(
            &ui_minigames::undecoded_label(ui.lang),
            px + 16.0,
            y,
            0.6,
            dim,
            Align::Left,
            fx,
        );
    }
    let rows = panel_rows(ph);
    for (name, open, need) in lines.iter().skip(start).take(rows) {
        let line = row_line(name, *open, *need, ui.lang);
        let col = if *open {
            with_alpha(Color::from_rgba(120, 255, 140, 255), a)
        } else {
            dim
        };
        let fit = ui.fit(&line, pw - 40.0, 0.58);
        ui.text(&fit, px + 16.0, y, 0.58, col, Align::Left, fx);
        y += ROW_STEP;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_core::progression::parse_unlock_tiers;

    fn put_str(d: &mut Vec<u8>, s: &str) {
        d.extend_from_slice(&(s.len() as u16).to_le_bytes());
        d.extend_from_slice(s.as_bytes());
    }

    fn unlock_table(entries: &[(&str, u16)]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        for (name, level) in entries {
            put_str(&mut d, name);
            put_str(&mut d, "desc");
            put_str(&mut d, "UI");
            d.extend_from_slice(&[0u8; 6]); // a, b, c
            d.extend_from_slice(&level.to_le_bytes());
            d.extend_from_slice(&0u16.to_le_bytes()); // empty list
        }
        d
    }

    #[test]
    fn unlock_tiers_report_conditions_by_level() {
        let tables = ProgressionTables {
            tiers: parse_unlock_tiers(&unlock_table(&[("KUNG_FU_SCRAT", 3), ("DINO_WORLD", 25)]))
                .unwrap(),
            ..Default::default()
        };
        let lang = HashMap::new();
        let lines = unlock_tier_lines(&tables, 3, &lang);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], ("?".to_string(), true, 3));
        assert_eq!(lines[1], ("?".to_string(), false, 25));
        let lines = unlock_tier_lines(&tables, 25, &lang);
        assert!(lines.iter().all(|(_, open, _)| *open));
    }

    #[test]
    fn unlock_rows_and_lines_match_original_layout() {
        assert_eq!(panel_rows(180.0), 6);
        assert_eq!(panel_rows(0.0), 1);
        let lang = HashMap::from([("MarketItemUnlockLevel".into(), "L%d".into())]);
        assert_eq!(row_line("X", true, 6, &lang), "[x] L6 — X");
        assert_eq!(row_line("X", false, 6, &lang), "[ ] L6 — X");
    }
    #[test]
    fn level_announcements() {
        use reborn_core::progression::{LevelCurve, LevelUpPolicy, Progression};
        let mut p =
            Progression::new(LevelCurve::from_steps(vec![3, 4]).unwrap(), 1, 0, 10).unwrap();
        let t = ProgressionTables {
            tiers: parse_unlock_tiers(&unlock_table(&[("a", 2), ("b", 2), ("c", 3)])).unwrap(),
            ..Default::default()
        };
        let lang = HashMap::from([("desc".into(), "X".into())]);
        let count = |level| {
            unlock_tier_lines(&t, level, &lang)
                .iter()
                .filter(|(_, open, _)| *open)
                .count()
        };
        assert_eq!(count(p.level()), 0);
        p.tick(20);
        let policy = LevelUpPolicy {
            base_coins: None,
            benefits: &[],
            labels: &reborn_core::progression::VipLabels::from_entries(vec![]),
            vip_level: 0,
        };
        let (level, events) = p.add_xp_with_rewards(p.xp_to_next().unwrap(), &policy);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].at_ms, 20);
        assert_eq!(count(level), 2);
        assert_eq!(count(p.add_xp(4)), 3);
        assert_eq!(p.level(), p.max_level());
        assert!(p.add_xp_with_rewards(1, &policy).1.is_empty());
        assert!(unlock_tier_lines(&ProgressionTables::default(), level, &lang).is_empty());
    }
}
