//! Consigne de la quête ouverte par `006c57b8` → `006c9af0` → `006ca48c`
//! (research/135). Le HUD P0 porte déjà la surface de consigne : portrait
//! 107, bulle 109, bouton 110, texte 113 (research/79 et 86).
use reborn_formats::quests::QuestDef;

/// Fiche 52 du HUD P0 : c'est l'onglet des quêtes, son libellé vient de la clé
/// `.LANG` `MessageHUD_Quest` (« GOALS » / « OBJECTIFS », `hud.rs`). La flèche
/// de la consigne le désigne : une quête vient d'être ouverte pour le joueur.
pub(super) const TAB_ROW: usize = 52;

/// Animation de pointage de la table 01673110 (objet cible nul, direction 1),
/// celle du pas 0 du tutoriel Habitat (research/79). Le pas 1 utilise 53.
pub(super) const POINTER_ANIM: usize = 52;

/// `006f8860` : le point de visée est la position de la fiche visée moins
/// `01658690` (50) fois le facteur global, ici 1. Même règle en Y que le pas 0.
pub(super) const POINTER_LIFT: f32 = 50.;

/// `005540c4` : la fiche 109 prend la frame 99 pour moins de deux lignes, et
/// 98 sinon (même règle que les consignes du tutoriel Habitat, `hud.rs`).
pub(super) fn bubble_frame(lines: usize) -> usize {
    if lines < 2 {
        99
    } else {
        98
    }
}

/// Clé `.LANG` de la consigne d'une quête : le champ `loc_hint` de `21_003`
/// (`Quest_Hint_<Nom>`), la phrase de consigne de la quête.
///
/// Les champs `loc_title` (`Quest_Title_<Nom>`) et `loc_end` sont le nom de la
/// quête et son texte de fin : ils appartiennent au panneau de quête
/// (`006ce860`, panneau 8, non décodé) et ne sont pas écrits ici.
pub(super) fn consigne_key(def: &QuestDef) -> Option<&str> {
    (!def.loc_hint.is_empty()).then_some(def.loc_hint.as_str())
}

/// Consigne prête à peindre : texte replié et frame de la bulle.
pub(super) struct Consigne {
    pub text: String,
    pub bubble: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(hint: &str) -> QuestDef {
        QuestDef {
            name: "Breeding1".to_owned(),
            a: 0,
            b: 0,
            prereqs: Vec::new(),
            tasks: Vec::new(),
            reward_a: 0,
            reward_b: 0,
            reward_c: 0,
            entity: String::new(),
            loc_intro: "Quest_Intro_Breeding1".to_owned(),
            intro_flag: 0,
            loc_title: "Quest_Title_Breeding1".to_owned(),
            loc_hint: hint.to_owned(),
            loc_end: "Quest_End_Breeding1".to_owned(),
            quest_id: 0,
            condition: String::new(),
            flags: [0; 4],
            extra_u16: Vec::new(),
            tail: [0; 2],
        }
    }

    /// La consigne d'une quête est son champ `loc_hint`, jamais son titre.
    #[test]
    fn consigne_comes_from_the_hint_field_only() {
        let breeding = def("Quest_Hint_Breeding1");
        assert_eq!(consigne_key(&breeding), Some("Quest_Hint_Breeding1"));
        assert_eq!(consigne_key(&def("")), None);
    }

    /// `005540c4` : une ligne → 99, deux lignes ou plus → 98.
    #[test]
    fn bubble_frame_follows_the_line_count() {
        assert_eq!(bubble_frame(0), 99);
        assert_eq!(bubble_frame(1), 99);
        assert_eq!(bubble_frame(2), 98);
        assert_eq!(bubble_frame(5), 98);
    }

    /// La cible de la flèche est l'onglet des quêtes du HUD P0.
    #[test]
    fn pointer_targets_the_quest_tab() {
        assert_eq!(TAB_ROW, 52);
        assert_eq!(POINTER_ANIM, 52);
        assert_eq!(POINTER_LIFT, 50.);
    }
}
