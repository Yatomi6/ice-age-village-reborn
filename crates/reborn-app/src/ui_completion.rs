//! Popup de collection complète et de succès (`MessageCollectionComplete_*`,
//! `Achievement_Popup_Complete`, checklist 06).
//!
//! Extrait de `main.rs` par C25 sans changement de rendu. Le kit commun
//! (`Ui`, `Effect`, `Align`, `label`, `with_alpha`, couleurs) reste dans
//! `main.rs`/`ui_reborn.rs`.

use super::*;

/// Popup de collection complète (`MessageCollectionComplete_*`, checklist 06) :
/// titre, description avec le nom de la collection, récompense, boutons OK et
/// Partager (`_Button_OK`, `_Button_Share`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Completion {
    Collection(String),
    Achievement(String),
}

fn reward_line(reward_label: &str, coins: u32, acorns: u32, acorns_label: &str) -> String {
    format!(
        "{} {} coins + {} {}",
        reward_label, coins, acorns, acorns_label
    )
}

pub(crate) fn draw_completion(ui: &Ui<'_, '_>, sess: &Session, item: &Completion, fx: Effect) {
    let a = fx.alpha;
    let gold = with_alpha(Color::from_rgba(255, 214, 90, 255), a);
    let dim = with_alpha(Color::from_rgba(225, 235, 245, 255), a);
    let w = 520.0;
    let h = 220.0;
    let x = (ui.w - w) * 0.5 + fx.offset[0];
    let y = (ui.h - h) * 0.5 + fx.offset[1];
    let bounds = Rect::new(x, y, w, h);
    if !ui.skin.panel(ui.pixel_rect(bounds), with_alpha(WHITE, a)) {
        ui.rectangle(bounds, with_alpha(Color::from_rgba(12, 26, 46, 245), a));
    }
    ui.outline(
        bounds,
        2.0,
        with_alpha(Color::from_rgba(255, 214, 90, 230), a),
    );
    let ok = label(ui.lang, "MessageCollectionComplete_Button_OK", "OK");
    let name = match item {
        Completion::Collection(name) => name,
        Completion::Achievement(name) => {
            let title = label(ui.lang, "Achievement_Popup_Complete", "Succès");
            let text = sess
                .achievements()
                .def(name)
                .and_then(|a| ui.lang.get(&a.loc_title))
                .map_or("", String::as_str);
            for (line, baseline, scale, color) in [
                (title.as_str(), 34., 1., gold),
                (text, 78., 0.65, dim),
                (ok.as_str(), h - 34., 0.7, gold),
            ] {
                ui.text(
                    &ui.fit(line, w - 40., scale),
                    x + w * 0.5,
                    y + baseline,
                    scale,
                    color,
                    Align::Center,
                    fx,
                );
            }
            return;
        }
    };
    let Some(def) = sess.collections().def(name) else {
        return;
    };
    let title = label(
        ui.lang,
        "MessageCollectionComplete_Title",
        "FELICITATIONS !",
    );
    ui.text(
        &ui.fit(&title, w - 32.0, 1.0),
        x + w * 0.5,
        y + 34.0,
        1.0,
        gold,
        Align::Center,
        fx,
    );
    let loc_name = label(ui.lang, &def.loc_name, &def.name);
    let desc = label(
        ui.lang,
        "MessageCollectionComplete_Desc",
        "Ta collection %s est complete !",
    )
    .replace("%s", &loc_name);
    let fit = ui.fit(&desc, w - 40.0, 0.55);
    ui.text(&fit, x + w * 0.5, y + 78.0, 0.55, dim, Align::Center, fx);
    let reward_label = label(ui.lang, "MessageCollectionComplete_Reward", "RECOMPENSES !");
    let acorns_label = label(ui.lang, "MainHelp_Resources_Cash_Title", "ACORNS");
    let reward = reward_line(&reward_label, def.reward, def.acorns(), &acorns_label);
    ui.text(
        &ui.fit(&reward, w - 40.0, 0.65),
        x + w * 0.5,
        y + 124.0,
        0.65,
        gold,
        Align::Center,
        fx,
    );
    let share = label(
        ui.lang,
        "MessageCollectionComplete_Button_Share",
        "PARTAGER",
    );
    ui.text(&ok, x + w * 0.3, y + h - 34.0, 0.7, gold, Align::Center, fx);
    ui.text(
        &share,
        x + w * 0.7,
        y + h - 34.0,
        0.7,
        dim,
        Align::Center,
        fx,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_reward_line_keeps_original_format() {
        assert_eq!(
            reward_line("RECOMPENSES !", 5000, 5, "ACORNS"),
            "RECOMPENSES ! 5000 coins + 5 ACORNS"
        );
    }

    #[test]
    fn completion_variants_identify_popup_kind() {
        assert_eq!(
            Completion::Collection("c".into()),
            Completion::Collection("c".into())
        );
        assert_ne!(
            Completion::Collection("c".into()),
            Completion::Achievement("c".into())
        );
    }
}
