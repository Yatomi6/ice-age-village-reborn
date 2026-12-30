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
//! - `0071e6bc` (slot `+0x80` de `01934c40`, la surcharge du QuestNPC, absente
//!   du dump mais lue dans `.rela.dyn` et déassemblée) est le vrai dessin :
//!   il sort si `+0x128` est nul ou si l'entier 16 bits `+0x2a6` vaut 0 ou
//!   dépasse `0xff` (c'est-à-dire bulle éteinte ou déjà servie), pose le
//!   sprite `+0x128` au point projeté de l'acteur **échelle 1,0**, écrit
//!   l'alpha par `008565f4`, blitte `00856964`, puis blitte **l'icône de la
//!   quête** : ressource `/34` entrée 1 (`34_001`), animation `+0x358`
//!   (`= définition +0xf0`, `0071eae8` ; `0x42` si nul), au point
//!   `(x, y − trunc(0,5 × hauteur de l'image 70))` (`0078b868`), échelle 1,0 ;
//! - `0073cb08` rend 1 quand le doigt est dans le rectangle de ce même sprite
//!   (`005522d0` le consulte pour désigner l'élément sous le curseur) ;
//! - `0071f160` sert le clic : `006c89b0(gestionnaire, +0x344, 1, 0)` ouvre la
//!   confirmation de la quête (`006f36cc`, texte `Quest_Intro_<Nom>`), puis
//!   `004973e0(UI, 9)` ;
//! - `00499958(UI, numéro d'acteur)`, la seule action du pas `006f611c` :
//!   `0071ed54` deux fois puis `0071b7fc` **arrêtent l'acteur**, et
//!   `008699d4` pose la caméra sur lui (`y − (DAT_0198695c >> 2) / zoom`,
//!   `DAT_0198695c = 640`, donc 160 divisé par l'échelle).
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

/// `006e1844(gestionnaire, "/34", 1)` : l'icône de la quête, `34_001`.
pub(in crate::loading) const ICON_SHEET: u16 = 1;

/// Clé interne de la carte `sheets` de `village.rs` pour `34_001`.
pub(in crate::loading) const ICON_SHEET_KEY: u16 = u16::MAX - 1;

/// `0071e6bc` : une animation d'icône nulle est remplacée par `0x42` (66).
pub(in crate::loading) const ICON_FALLBACK: u32 = 0x42;

/// `00499958` : la caméra se pose sur l'acteur, `DAT_0198695c >> 2` (640 / 4
/// = 160) divisé par l'échelle au-dessus de son point.
pub(in crate::loading) const FOCUS_LIFT: i32 = 640 >> 2;

/// `008697e0(param_1 = x, param_2 = y, param_3 = zoom, param_4 = 0x42480000,
/// param_5 = 0x3ecccccd, caméra)` : seul point d'entrée d'un mouvement de
/// caméra dans le binaire. `param_4` est le seuil de déclenchement du
/// déplacement (`00869888` : `00739b88` distance au carré, le mouvement ne
/// démarre que si elle atteint le carré du seuil) ; `0050bf6c` cas 4 / 0xb /
/// 0xc / 0x1d / 0x1e / 0x30 et `00533d54` passent tous deux le littéral
/// `0x42480000`, soit 50.
pub(in crate::loading) const CAMERA_THRESHOLD: f32 = 50.;

/// `008697e0` : `param_5 = 0x3ecccccd` (0,4), la tolérance de zoom que
/// `00869948` teste avant d'armer un changement d'échelle (research/91).
pub(in crate::loading) const CAMERA_ZOOM_TOLERANCE: f32 = 0.4;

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

/// Quête offerte : l'acteur qui porte la bulle et l'animation de son icône
/// (`+0x358`, posé par `0071eae8` depuis le champ `+0xf0` de la définition).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::loading) struct Offer {
    pub actor: u32,
    pub icon: u32,
}

pub(in crate::loading) fn offer(def: &QuestDef) -> Option<Offer> {
    Some(Offer {
        actor: carrier(def)?,
        icon: if def.a == 0 { ICON_FALLBACK } else { def.a },
    })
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

    /// `0071eae8` et `0071e6bc` : porteur = champ `+0x104`, icône = champ
    /// `+0xf0` de la définition, `0x42` quand il est nul.
    #[test]
    fn the_offer_carries_the_actor_and_the_icon_animation() {
        let breeding = def(0);
        assert_eq!(breeding.a, 36);
        assert_eq!(offer(&breeding), Some(Offer { actor: 0, icon: 36 }));
        let mut empty = def(0);
        empty.a = 0;
        assert_eq!(
            offer(&empty),
            Some(Offer {
                actor: 0,
                icon: ICON_FALLBACK
            })
        );
        assert_eq!(offer(&def(12)), None);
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

    /// `008697e0` : seuil 50 et tolérance de zoom 0,4, les deux flottants
    /// littéraux que `0050bf6c` et `00533d54` passent à la caméra.
    #[test]
    fn the_camera_call_takes_the_two_literals_of_008697e0() {
        assert_eq!(CAMERA_THRESHOLD, 50.);
        assert_eq!(CAMERA_ZOOM_TOLERANCE, 0.4);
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
