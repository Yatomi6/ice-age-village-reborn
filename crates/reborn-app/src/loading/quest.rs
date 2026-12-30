//! Bulle orange de quête au-dessus du personnage (acteur du circuit QuestNPC).
//!
//! Sources Ghidra (`~/tmp/reborn-exports/all.txt`), résumées dans
//! `research/137-suite-apres-dialogue-3.md` :
//!
//! - `0071e1f8`, le constructeur des acteurs que `006cc45c` crée, appelle le
//!   slot `+0xd0` de la table `01934c40` (`0071e3bc`) : le sprite `+0x128` est
//!   pris dans `/24` entrée 4 (`24_004`, `006e1844`), puis `0085664c(sprite,
//!   0x30, 0, 0)` arme l'animation **48** ;
//! - `0071eae8` (appelé par `006cc798`) cherche, pour chaque acteur, la
//!   définition de quête dont le champ `+0x104` vaut le numéro d'acteur
//!   `+0x340` (`006cc45c` écrit ce numéro, 0..11 comme `006cd5c8` qui indexe
//!   une table de douze entrées par le même champ). Quête en attente
//!   (`+0x52` non nul) → `+0x2a6 = 1`, sinon `+0x2a6 = 0` et `+0x2a7 = 1` ;
//! - `0073c2bc` (slot `+0x80` de `01934d90`) dessine ce sprite quand `+0x2a6`
//!   est non nul : position projetée de l'acteur (`+0x240`, `+0x244` par
//!   `00869bcc`), puis `008565dc`/`008565f4(0xff)`/`008565e4(0x3f800000)`,
//!   c'est-à-dire **échelle 1,0** — le corps du marcheur, lui, passe par
//!   `0071c050` et son facteur 0,75 ;
//! - `0073cb08` rend 1 quand le doigt est dans le rectangle de ce même sprite
//!   (`005522d0` le consulte pour désigner l'élément sous le curseur) ;
//! - `0071f160` sert le clic : `006c89b0(gestionnaire, +0x344, 1, 0)` ouvre la
//!   confirmation de la quête (`006f36cc`, texte `Quest_Intro_<Nom>`), puis
//!   `004973e0(UI, 9)`.
//!
//! Le dessin se fait dans le dessin de l'acteur (`village.rs`), au moment où
//! `00551f60` appelle le slot `+0x60` (corps) puis le slot `+0x80` (bulle) du
//! même élément : la bulle suit donc l'acteur dans la liste triée.
use reborn_formats::quests::QuestDef;

/// `006e1844(gestionnaire, "/24", 4)` : la ressource `24_004`.
pub(in crate::loading) const SHEET: u16 = 4;

/// Clé interne de la carte `sheets` de `village.rs` pour `24_004` :
/// `sprite_archive` ne sait pas désigner l'archive 24 (46 + 2·seau).
pub(in crate::loading) const SHEET_KEY: u16 = u16::MAX;

/// `0085664c(sprite, 0x30, 0, 0)` : animation 48 de `24_004`, une seule
/// image (image 70, bornes −42, −100, 85 × 104 : la bulle est ancrée 100 px
/// au-dessus du point de l'acteur).
pub(in crate::loading) const ANIMATION: usize = 0x30;

/// `008565e4(0x3f800000, sprite)` : échelle fixe 1,0, sans le zoom du corps.
pub(in crate::loading) const SCALE: f32 = 1.;

/// `0071eae8` borne les numéros d'acteur à douze (`006cd5c8` : table
/// `01671fe0` de douze entrées, repli `0x1f` au-delà).
pub(in crate::loading) const ACTORS: u32 = 12;

/// `0073cb08` : le doigt doit tomber dans le rectangle de la bulle, bornes
/// comprises (`local_58 <= x && x <= local_50 && local_54 <= y && y <= local_4c`).
pub(in crate::loading) fn inside(rect: [f32; 4], x: f32, y: f32) -> bool {
    let [left, top, width, height] = rect;
    left <= x && x <= left + width && top <= y && y <= top + height
}

/// Numéro d'acteur QuestNPC qui porte la bulle de cette quête : le champ
/// `+0x104` de la définition, comparé au `+0x340` de l'acteur par `0071eae8`.
/// C'est le champ `intro_flag` de `21_003` (les entiers de la définition sont
/// rangés `a` `+0xf0`, `b` `+0xf4`, récompenses `+0xf8`/`+0xfc`/`+0x100`,
/// `intro_flag` `+0x104`, `quest_id` `+0x108`).
pub(in crate::loading) fn carrier(def: &QuestDef) -> Option<u32> {
    (def.intro_flag < ACTORS).then_some(def.intro_flag)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(intro_flag: u32) -> QuestDef {
        QuestDef {
            name: "Breeding1".to_owned(),
            a: 36,
            b: 0,
            prereqs: Vec::new(),
            tasks: Vec::new(),
            reward_a: 1000,
            reward_b: 0,
            reward_c: 5,
            entity: String::new(),
            loc_intro: "Quest_Intro_Breeding1".to_owned(),
            intro_flag,
            loc_title: "Quest_Title_Breeding1".to_owned(),
            loc_hint: "Quest_Hint_Breeding1".to_owned(),
            loc_end: "Quest_End_Breeding1".to_owned(),
            quest_id: 23287,
            condition: "0_Always".to_owned(),
            flags: [1; 4],
            extra_u16: Vec::new(),
            tail: [0; 2],
        }
    }

    /// `0071eae8` : le porteur est le champ `+0x104` de la définition.
    #[test]
    fn the_carrier_is_the_definition_field() {
        assert_eq!(carrier(&def(0)), Some(0));
        assert_eq!(carrier(&def(11)), Some(11));
        // `006cd5c8` refuse au-delà de douze acteurs.
        assert_eq!(carrier(&def(12)), None);
        assert_eq!(carrier(&def(0x1f)), None);
    }

    /// `0071e3bc` et `0073c2bc` : ressource `/24` entrée 4, animation 48,
    /// échelle 1,0 (le corps du marcheur garde son 0,75, `0071c050`).
    #[test]
    fn the_bubble_sprite_is_the_one_0071e3bc_builds() {
        assert_eq!(SHEET, 4);
        assert_eq!(ANIMATION, 48);
        assert_eq!(SCALE, 1.);
    }

    /// `0073cb08` : bornes comprises, comme le test du binaire.
    #[test]
    fn the_click_test_includes_the_bounds() {
        let rect = [10., 20., 30., 40.];
        assert!(inside(rect, 10., 20.));
        assert!(inside(rect, 40., 60.));
        assert!(inside(rect, 25., 40.));
        assert!(!inside(rect, 9.9, 40.));
        assert!(!inside(rect, 25., 60.1));
    }
}
