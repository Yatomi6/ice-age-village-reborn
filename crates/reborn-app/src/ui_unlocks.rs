//! Panneau Déblocages (L3) : paliers `21_018` avec condition de niveau.
//!
//! Extrait de `main.rs` par C25 sans changement de rendu. Le kit commun
//! (`Ui`, `Rect`, `Effect`, `Align`, `with_alpha`, couleurs) reste dans
//! `main.rs`/`ui_reborn.rs`. Provenance : `research/65-ui-socle.md`,
//! `docs/progress/progression-app.md`, table `21_018`.

use super::*;
use reborn_core::progression::check_unlock_tier;

const TITLE: &str = "DEBLOCAGES";
const EMPTY_MESSAGE: &str = "table 21_018 absente du cache";
const HEADER_OFFSET: f32 = 60.0;
const ROW_STEP: f32 = 15.0;
const FOOTER_MARGIN: f32 = 80.0;

fn panel_rows(ph: f32) -> usize {
    (((ph - FOOTER_MARGIN) / ROW_STEP).max(1.0)) as usize
}

fn row_line(name: &str, open: bool, need: u32) -> String {
    format!(
        "{} {}  (niveau {})",
        if open { "[x]" } else { "[ ]" },
        name,
        need
    )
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
            let name = lang
                .get(&tier.desc_key)
                .cloned()
                .unwrap_or_else(|| tier.name.clone());
            let open = check_unlock_tier(tier, level).is_ok();
            (name, open, tier.level)
        })
        .collect()
}

/// Panneau Déblocages (L3) : paliers `21_018` avec condition de niveau.
pub(crate) fn draw_unlocks_panel(ui: &Ui, prog_tables: &ProgressionTables, level: u32, fx: Effect) {
    let (px, py, pw, ph) = ui.panel(fx, TITLE, false);
    let a = fx.alpha;
    let dim = with_alpha(Color::from_rgba(225, 235, 245, 255), a);
    let lines = unlock_tier_lines(prog_tables, level, ui.lang);
    let mut y = py + HEADER_OFFSET;
    if lines.is_empty() {
        ui.text(EMPTY_MESSAGE, px + 16.0, y, 0.6, dim, Align::Left, fx);
    }
    let rows = panel_rows(ph);
    for (name, open, need) in lines.iter().take(rows) {
        let line = row_line(name, *open, *need);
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
        assert_eq!(lines[0], ("KUNG_FU_SCRAT".to_string(), true, 3));
        assert_eq!(lines[1], ("DINO_WORLD".to_string(), false, 25));
        let lines = unlock_tier_lines(&tables, 25, &lang);
        assert!(lines.iter().all(|(_, open, _)| *open));
    }

    #[test]
    fn unlock_rows_and_lines_match_original_layout() {
        assert_eq!(panel_rows(180.0), 6);
        assert_eq!(panel_rows(0.0), 1);
        assert_eq!(row_line("SOCIAL", true, 6), "[x] SOCIAL  (niveau 6)");
        assert_eq!(row_line("SOCIAL", false, 6), "[ ] SOCIAL  (niveau 6)");
        assert_eq!(
            (TITLE, EMPTY_MESSAGE, HEADER_OFFSET, ROW_STEP),
            ("DEBLOCAGES", "table 21_018 absente du cache", 60.0, 15.0)
        );
    }
}
