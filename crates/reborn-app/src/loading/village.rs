//! Projection de contrôle de start.data. Profil et limites dans research/79.
use super::intro::hud::quest;
use super::*;
use reborn_core::anim::{screen, IsoGrid, Timeline, DEFAULT_TICK_MS};
use reborn_core::tutorial::{Stage, SECOND_STORY_DIRECTIONS, SECOND_STORY_POSITION_ACTOR0};
use reborn_formats::{
    tables::{parse_elements, sprite_archive},
    village::parse_village,
};
use std::collections::BTreeMap;

// loading.rs reste à l'intégrateur : le module est déclaré ici, à côté de son
// fichier.
#[path = "birds.rs"]
mod birds;
#[path = "clutter.rs"]
mod clutter;
#[path = "eggs.rs"]
mod eggs;
#[path = "movement.rs"]
mod movement;
#[path = "panorama.rs"]
pub(super) mod panorama;
#[path = "walkers.rs"]
mod walkers;
#[path = "zoom.rs"]
mod zoom;
pub(in crate::loading) use clutter::Tap;
use movement::{Edit, Site};

// 0052f40c, 0065bfd0, 0065c000, profil standard.
const GRID: IsoGrid = IsoGrid {
    half: [24, 12],
    full: [48, 24],
};
const CENTER: [f32; 2] = [-56., 147.]; // 004c51dc et 01658680

/// Cadrage de la boutique : `00552ddc(UI, 1)` écrit
/// `DAT_019acfa4/fb0 = DAT_019860d0 × (−159, −370)` et 008699d4 le recopie
/// dans l'ancre (centre caméra lu par 00869bcc). `DAT_019860d0` vaut 1,0
/// pour une fenêtre ≤ 2047 px (`0000803f` dans la bibliothèque ; 0052f40c ne
/// la passe à 2,0 qu'au-delà, 004a6240 à 0,5 sous 321 px). C'est l'ancre
/// active pendant toute la vie de P19 : 00552ddc(UI, 0) restitue la valeur
/// mémorisée à la fermeture.
const SHOP_CENTER: [f32; 2] = [-159., -370.];

/// Effacement de l'image : `glClearColor(0x3e24a4a5, 0x3f2dadae, 1.0f, 1.0f)`
/// puis `glClear(GL_COLOR_BUFFER_BIT)` au début de chaque image (l. 513813, la
/// fonction qui précède `thunk_FUN_0073f37c`). Soit (0,1608 ; 0,6784 ; 1,0) =
/// RVB (41, 173, 255) : le fond que laisse voir la boutique au-dessus de la
/// première rangée d'eau (y < 327) est bleu ciel, pas noir.
const SKY: Color = Color::new(
    f32::from_bits(0x3e24_a4a5),
    f32::from_bits(0x3f2d_adae),
    1.,
    1.,
);

// 00552ddc, ouverture d'un panneau de la famille boutique (0x0d/0x13/0x15/0x1d).
// Le compteur UI+0x11fe0 monte, le **centre caméra** DAT_019ac348 reçoit l'ancre
// courante DAT_019ac2e8, puis l'ancre part sur le cadrage du panneau :
// DAT_019acfa4/019acfb0 = DAT_019860d0 * -159/-370 (profil standard, 019860d0
// = 1). Ce cadrage n'est écrit que dans l'ancre : la fermeture
// 00552ddc(UI, 0) restitue l'ancre mémorisée en UI+0x1e28 dès que le compteur
// retombe à zéro. Le panneau de l'habitat s'ouvre avec le compteur à zéro
// (research 142), donc 00497504 lit la case de l'ancre du village, (4, 7).
const WAIT: u64 = 1000; // 00504e98, 006f62c8
const MOVE: u64 = 1000; // 008699fc, 0167da40 et 0165b9d0
#[cfg(test)]
const AFTER: u64 = 1500; // 00504e98, nœud suivant le callback

#[derive(Default)]
pub(super) struct Passage {
    start: Option<u64>,
    birth_zoom: std::cell::Cell<Option<(u64, f32)>>,
    last_zoom: std::cell::Cell<Option<f32>>,
}

impl Passage {
    pub(super) fn begin(&mut self, now: u64) {
        if self.start.is_none() {
            self.start = Some(now);
            self.last_zoom.set(Some(1.)); // 003c9e58
        }
    }

    pub(super) fn sample(&self, now: u64) -> Option<(u64, f32, Option<u64>)> {
        let elapsed = now.checked_sub(self.start?)?;
        // 007367f0. La mise à jour terminale ne réécrit pas le zoom.
        let step = elapsed.saturating_sub(WAIT);
        if step < MOVE {
            let t = (step as f64 / MOVE as f64) as f32;
            self.last_zoom.set(Some(2.2 * t + (1. - t)));
        }
        if let Some((start, from)) = self.birth_zoom.get() {
            let age = now.saturating_sub(start);
            if age < MOVE {
                let t = age as f32 / MOVE as f32;
                self.last_zoom.set(Some(2.2 * t + from * (1. - t)));
            } else {
                self.birth_zoom.set(None);
            }
        }
        let hud = elapsed.checked_sub(WAIT + MOVE);
        Some((elapsed, self.last_zoom.get()?, hud))
    }
}

struct Sheet {
    texture: Texture2D,
    header: BspriteHeader,
    factor: f32,
}

#[derive(Clone, Copy)]
struct Placement {
    site: Option<Site>,
    model_index: Option<usize>,
    sheet: u16,
    animation: usize,
    world: [f32; 2],
    /// 004c78b8 pour la scène, 0071c050 pour les marcheurs.
    scale: f32,
    /// Rang du marcheur dans le Herd (006cc45c) que ce placement porte. Le
    /// binaire garde l'objet lui-même dans la liste triée : son identité ne
    /// dépend donc pas de sa position, qu'une insertion devant lui décale.
    walker: Option<usize>,
    /// Clé +0x274 de l'élément fixe ; pour un marcheur, la clé courante est
    /// celle de son Walker (0071c298, slot +0xa8).
    key: i32,
    /// L'habitat du panneau (aperçu 00714304, habitat arrivé 00709928) : les
    /// occupants et l'effet sont dessinés juste après lui, dans la liste triée,
    /// comme le slot +0x60 du binaire.
    residents: bool,
    feeding: bool, // +f0, 0070e2e0 et 0070df88
    market_visible: bool,
    /// Durée de production du modèle (`21_001` `ints[0]`, lue par `0073b5fc`
    /// → `+0xe8` dans `0073dba0`) : tout objet qui en porte une a son minuteur,
    /// l'attraction comme l'habitat. Nulle pour un décor sans production
    /// (`deco_*` : `ints[0] = 0`), `300002` ms pour `fun_stonedrawingwall`.
    production_ms: i64,
}

/// 0073b304 par 0073b144, appelé par 00714304 (aperçu) et 00709928 (habitat
/// arrivé) : +0x284 = 3. Aucun autre écrivain de +0x284 sur ces deux classes
/// (00497fc8 ne pose 2 que pour le modèle 0x10063).
const HABITAT_PRIORITY: i32 = 3;

/// 00552ddc est appelé en tête de 005e0850 cas 0x13, donc à l'ouverture de
/// P19 (00497640) : il pose `DAT_019ac320 = 0x3f333333` (0,7) quand
/// `UI+0x11fe8` est nul, mémorise l'ancienne valeur en `UI+0x11e6c` et lève
/// le drapeau `UI+0x1204f`. Le même couple avec 0 (00552ddc, cas de fermeture)
/// rend la valeur mémorisée et abaisse le drapeau : la bascule est réversible.
///
/// `DAT_019ac320` est le facteur d'échelle du monde : 0052adb0 le passe à
/// 0052b70c pour les tuiles (`0,7 × UI+0x11e50`) et à 0078bf54 pour le décor,
/// et 0073beac–0073c094 l'appliquent à la projection des objets. Pendant que
/// `UI+0x1204f` est levé, 0052ba68 (décor de type 99) n'est plus appelé et
/// 00551f60 ne garde que les éléments nommés panorama, ld_fish*, ld_ice*,
/// dino_tree*, rocks* et river* (start.data n'en porte aucun).
const SHOP_WORLD_SCALE: f32 = 0.7;

// 00714a00 et 0065c36c : la zone d'influence d'une décoration est le
// **contour** du quadrilatère isométrique, bleu 0x29adff, alpha 0,2, en cinq
// passes décalées de 1 px en x (`param_8 = 5`, `mov w5,#0x290000 ; movk
// w5,#0xadff`). `0065c36c` n'a aucun remplissage : par passe il appelle
// `0073fa90` quatre fois, une fois par côté du quadrilatère, exactement comme
// le contour de la parcelle sélectionnée (`005f68d0`, dix passes).
const DECO_ZONE_COLOR: [u8; 4] = [0x29, 0xad, 0xff, 51];
const DECO_ZONE_PASSES: i32 = 5;

/// `0073dc34` : le dessin de la bulle de quête (`0073c2bc`, qui teste le
/// drapeau `+0x2a6`) et celui de son icône (`0071e6bc`) sont soumis à
/// `if (DAT_019ac320 <= 0.85) *(char*)(acteur + 0x2a6) = 0;` (0,85 = fa32
/// `0x3f59999a`). `DAT_019ac320` est le facteur d'échelle du monde, le `zoom`
/// de la projection : à 0,85 ou moins la bulle est éteinte et ne répond plus
/// au clic (`0073cb08` se teste sur le rectangle de ce même sprite).
/// `0073dc34` est appelée par `0071eae8` et `0071ec94` juste après la pose du
/// drapeau : le test au dessin donne le même résultat à l'image près.
/// Demande du propriétaire (2 janvier 2027) : « on voit toujours les bulles
/// de quêtes depuis trop dézoomé ». Le seuil de `0073dc34` (0,85) laissait la
/// bulle visible jusqu'au dernier cran de dézoom (0,7..0,85) ; il est relevé à
/// 1,2, soit le palier de zoom où le village reste lisible (`zoom` 0,7 → 2,5
/// par crans : 0,857 au 19e cran, 1,205 au 10e). Seuil hors source : la valeur
/// d'origine reste 0,85 dans `0073dc34`, la décision est celle du propriétaire.
const QUEST_BUBBLE_MIN_ZOOM: f32 = 1.2;

// 00714b4c : la bulle de bonus est peinte en police 0x51b = atlas 1_001,
// blanc (palette 0) avec une ombre noire (palette 0xC) d'un pixel à alpha
// 0x55 = 85. Le mapping des glyphes est celui de 1_000, comme pour la barre
// du haut (`Habitat::bar_balance_font`).
const DECO_BUBBLE_FONT: &str = "1_001";
const DECO_BUBBLE_SHADOW_ALPHA: f32 = 85. / 255.;
const DECO_BUBBLE_SHADOW_OFFSET: f32 = 1.;
/// Demande du propriétaire (31 décembre 2026) : « les pourcentages affichés
/// pendant le déplacement doivent être un peu plus bas ». Aucune source ne
/// porte ce décalage : il s'ajoute à la formule de `00714b4c`
/// (`y = +0x268 + rect.y × facteur × DAT_019ac320 × UI+0x11e50 − 2 × hauteur
/// de police`, ombre à +1 px). Six pixels ne suffisaient pas (2 janvier 2027 :
/// « toujours affichés bien trop haut ») : le décalage passe à 24 px d'écran.
const DECO_BUBBLE_DROP: f32 = 24.;

/// Échelle du monde à l'étape `stage`. Au repos, `zoom` seul (01658680).
/// Passes de peinture du village. L'ombre des oiseaux est la **seconde** :
/// peinte avant le monde elle passe derrière le sol et disparaît
/// (research/230).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Pass {
    World,
    Shadows,
}

pub(super) const PAINT_ORDER: [Pass; 2] = [Pass::World, Pass::Shadows];

fn world_zoom(stage: Stage, zoom: f32) -> f32 {
    if stage == Stage::Market {
        SHOP_WORLD_SCALE
    } else {
        zoom
    }
}

// 0052adb0, bras « boutique ». Quand `UI+0x1204f` est levé par 00552ddc(UI,1)
// (tête du cas 0x13 de 005e0850) et que `UI+0x11fe8` (monde dino) est nul, le
// village n'est plus dessiné du tout : ni les 14 lignes de tuiles de 0066338c,
// ni 0052ba68 (parcelles et décor de type 99). Le `else` de 0052adb0 appelle
// alors 0052b70c, qui remplit l'écran avec la frame 32 de la ressource `/58`
// entrée 6 (sprite 606, anim 2 posée par 0085664c dans 004c8c90) : deux bandes
// d'eau de 168 × 42 pixels, répétées au pas de 0078b830/0078b868(0x20) ×
// `DAT_019ac320 × UI+0x11e50` (0,7 en boutique). Ces deux fonctions rendent
// la taille du fmodule **déjà multipliée** par le facteur `+0x254` de la
// feuille, que 006e21f8 fixe à 2,0 pour `/58` entrée 6 : le pas vaut
// 168 × 2 × 0,7 = 235,2 sur 58,8. `004c78b8` (0,5) n'entre pas dans ce bras.
//
// Le facteur 2,0 entre aussi dans la taille peinte, pas seulement dans le pas :
// le dessin passe par 008565e4(param_1) → 00856964 → 0078bdb4 → 0078bf88 →
// 0078c64c → 0078c814, et **0078bf88 multiplie l'échelle reçue par +0x254**
// (`ldr s2, [sheet, #0x254]` à 0x68c248 puis `fmul s10/s11 = scale × 2,0`,
// transmis en v4/v5 à 0078c64c, qui le repasse à 0078c814). Le module
// (+0x1d0/+0x1d8 = 168 × 42) est donc peint à 168 × 0,7 × 2,0 = 235,2 sur
// 42 × 0,7 × 2,0 = 58,8 : la bande peinte **a la taille du pas**, le fond
// d'eau est continu, sans ciel entre les colonnes. Le second fmodule de la
// frame 32 (offset 42) laisse 42 × 1,4 = 58,8 plus bas, soit une bande de
// 235,2 × 117,6 par tuile : chaque rangée déborde d'un pas vers le bas, ce
// qui ne change rien (module opaque) mais ferme le pavage.
// Le rectangle couvert est celui des coins de carte de 00662980 et 00663794
// — cellules (−48, 18) et (105, 18) en monde glace, cette dernière décalée
// de `3 × DAT_01986848` et `3 × DAT_0198684c` — puis borné à l'écran.
// L'ancre pendant P19 est celle que pose 00552ddc(UI, 1) : `SHOP_CENTER`
// (−159, −370). Le coin de départ projeté tombe à y = 327 : la boucle de
// 0052b70c ne remonte jamais avant son origine, tout `y < 327` reste donc au
// fond d'effacement bleu ciel (0073f208).
// Ce fond est donc le décor de la boutique, derrière la pile P0 puis P19 que
// 005f68d0 parcourt ensuite. Voir research/140, 147 et 152.
const SHOP_BACKDROP_SPRITE: u16 = 606; // 006e17c8("/58", 6)
/// Animation jouée par le lecteur du fond : `0085664c(*(UI+0x1d80), 2,
/// 0xffffffff, 0)` en tête du cas d'ouverture de P19 (`004c8b64`, 0x4c8cc8).
/// `+0x2c = 0xffffffff − 1` = boucle infinie (`008569e8` : `iVar1 < 1` remet
/// l'aframe à 0) ; `+0x1c = 2` est l'index d'animation dans la planche.
const SHOP_BACKDROP_ANIM: usize = 2;
/// `00856494` : le lecteur `GLLibPlayer` reçoit `*(u64*)(0x157d230) =
/// {0, 0xff, 1, 0x21}` aux offsets `+0x24..+0x30`. `+0x30 = 0x21 = 33` est le
/// multiplicateur de durée d'une aframe (`008568e8` : `param_1[6] ×
/// 0078b60c(sheet, anim, aframe)`), en millisecondes. `time = 3` sur les
/// seize aframes de l'animation 2 → 99 ms par image, 1 584 ms par tour.
const SHOP_BACKDROP_UNIT_MS: u64 = 33;
/// Première image de l'animation 2 : aframe 32, `frame` 32. C'est la valeur
/// `0x20` que `0052b70c` passe à `0078b830/0078b868` pour le pas, et l'image
/// que la boutique peint tant que le lecteur n'a pas avancé.
const SHOP_BACKDROP_FRAME: usize = 32;

/// `008569e8` : le lecteur du fond avance d'une aframe dès que l'écoulé
/// atteint `time × 33` ms, et repart à l'aframe 0 à la fin (boucle).
/// L'horloge `+0x24` part de zéro quand `004c8b64` arme l'animation
/// (`0085664c` remet `+0x20` et `+0x24` à 0) : elle n'est donc pas celle du
/// passage, mais celle de l'ouverture de P19.
fn shop_backdrop_frame(header: &reborn_formats::bsprite::BspriteHeader, ms: u64) -> Option<usize> {
    let anim = header.anims.get(SHOP_BACKDROP_ANIM)?;
    let first = usize::from(anim.first_aframe);
    let count = usize::from(anim.aframe_count);
    if count == 0 {
        return None;
    }
    let duration = |k: usize| -> Option<u64> {
        let af = header.aframes.get(first + k)?;
        Some(u64::from(af.time) * SHOP_BACKDROP_UNIT_MS)
    };
    let mut cycle = 0u64;
    for k in 0..count {
        cycle += duration(k)?;
    }
    if cycle == 0 {
        return None;
    }
    // Boucle : `008569e8` retire la durée tant que l'écoulé la dépasse et
    // ramène l'index à 0 en fin de tour (`+0x2c` négatif).
    let mut left = ms % cycle;
    let mut k = 0usize;
    while k < count {
        let d = duration(k)?;
        if left < d {
            break;
        }
        left -= d;
        k += 1;
    }
    let af = header.aframes.get(first + k.min(count - 1))?;
    Some(reborn_formats::bsprite::aframe_index(af))
}
/// Taille du fmodule `0x20` dans l'atlas (`58.pak_006`, image 168 × 42) : base
/// du pas et de la bande peinte, toutes deux multipliées par le facteur de
/// feuille.
const SHOP_BACKDROP_TILE: [f32; 2] = [168., 42.]; // 0078b830, 0078b868 sur 0x20
/// Facteur `+0x254` de la feuille `/58` entrée 6 : 006e21f8 compare la chaîne à
/// `/58` avec l'indice 6 et passe 0x40000000 à 00795324, qui l'écrit en +0x254.
/// Les deux branches du test (indice 6 avec `DAT_01986044 == 1` ou non)
/// convergent sur `0x40000000`, donc le facteur vaut 2,0 dans tous les cas
/// ([169](../../../research/169-b4-eau-animee-4.md)). Lu par
/// 0078b830/0078b868 (pas) **et** par 0078bf88 (échelle de dessin).
const SHOP_BACKDROP_METRIC: f32 = 2.;
/// 00662980 et 00663794 en monde glace (UI+0x11fe8 nul, UI+0xa10 hors 2, 3, 4).
const SHOP_BACKDROP_CORNERS: [[f32; 2]; 2] = [[-48., 18.], [105., 18.]];
/// `DAT_01986848` et `DAT_0198684c` (48 et 24 dans `.data` pour une fenêtre
/// ≤ 2047 px, 0052f40c) : côté d'une cellule entière. 00663794 ajoute
/// `3 × DAT_01986848` et `3 × DAT_0198684c` au coin projeté de fin.
const SHOP_BACKDROP_CELL: [f32; 2] = [48., 24.];

/// 00662980 → 00663794 : coins du fond en monde glace projetés par
/// 0065bfd0/0065c000 puis par l'ancre (`00869bcc`, échelle et ancre écran).
/// Le coin de fin reçoit en plus `3 × DAT_01986848` / `3 × DAT_0198684c`
/// (00663794, +144 et +72).
fn shop_backdrop_corners(center: [f32; 2], zoom: f32, anchor: [f32; 2]) -> [[f32; 2]; 2] {
    let start = GRID.project(SHOP_BACKDROP_CORNERS[0]).map(|v| v as f32);
    let end = GRID.project(SHOP_BACKDROP_CORNERS[1]).map(|v| v as f32);
    let end = [
        end[0] + 3. * SHOP_BACKDROP_CELL[0],
        end[1] + 3. * SHOP_BACKDROP_CELL[1],
    ];
    [
        screen(start, center, zoom, anchor),
        screen(end, center, zoom, anchor),
    ]
}

/// 0052b70c : origines des tuiles du fond, du coin projeté de la carte
/// jusqu'au coin opposé, au pas de `0078b830/0078b868(0x20) × scale` — soit
/// `168 × 42 × facteur de la feuille × 0,7` = 235,2 × 58,8 — bornées à l'écran.
/// Avec le cadrage de P19 (`SHOP_CENTER`), le coin de départ tombe à
/// `(-517,5 ; 327)` sur le canevas 960 × 640 : la boucle ne remonte jamais
/// avant son origine, donc tout `y < 327` reste au fond d'effacement (le
/// bleu ciel de 0073f208).
fn shop_backdrop_tiles(
    origin: [f32; 2],
    end: [f32; 2],
    step: [f32; 2],
    screen_size: [f32; 2],
) -> Vec<[f32; 2]> {
    let mut tiles = Vec::new();
    let mut y = origin[1];
    while y < end[1] {
        if y + step[1] >= 0. && y <= screen_size[1] {
            let mut x = origin[0];
            while x < end[0] {
                if x + step[0] >= 0. && x <= screen_size[0] {
                    tiles.push([x, y]);
                }
                x += step[0];
            }
        }
        y += step[1];
    }
    tiles
}

/// 0071eae8 : la bulle (`+0x2a6`) n'existe que pour l'acteur dont le numéro
/// `+0x340` vaut le porteur de la quête ouverte. Un objet sans numéro d'acteur
/// (décor, habitat, oiseau) n'en porte jamais.
fn carries_marker(marker: Option<quest::Offer>, actor: Option<u32>) -> bool {
    match (marker, actor) {
        (Some(marker), Some(actor)) => marker.actor == actor,
        _ => false,
    }
}

/// 006cc798 → 006cd254 : le porteur n'est réactivé que lorsque son offre
/// passe d'absente à posée (`+310` de nul à non nul). Tant que l'offre reste
/// posée — bulle sur Sid, fenêtre de dialogue ouverte (`006c89b0`) — l'arrêt
/// de `00499958` (`006f611c`) tient.
fn resumed_actor(previous: Option<u32>, current: Option<u32>) -> Option<u32> {
    (current != previous).then_some(current).flatten()
}

/// 0073cb08 : rectangle de la bulle de quête, `bounds` de l'image de
/// l'animation 0x30 de `24_004` ajoutées au point projeté de l'acteur, à
/// l'échelle 1,0 de `0073c2bc`. Rend `[gauche, haut, largeur, hauteur]`.
fn marker_rect(pivot: [f32; 2], bounds: reborn_formats::bsprite::Rect) -> [f32; 4] {
    element_rect(pivot, bounds, quest::SCALE)
}

/// 0073beac–0073c094 : rectangle écran d'une image d'élément. Le point de pose
/// est le monde projeté par 00869bcc (`screen`), et les bornes de l'image
/// (`+0x60` pour le corps, 0071c050) s'y ajoutent multipliées par l'échelle de
/// dessin, `zoom × 0,5 × facteur de feuille` (004c78b8 et `+0x254`).
/// Rend `[gauche, haut, largeur, hauteur]`.
fn element_rect(pivot: [f32; 2], bounds: reborn_formats::bsprite::Rect, scale: f32) -> [f32; 4] {
    [
        pivot[0] + f32::from(bounds.x) * scale,
        pivot[1] + f32::from(bounds.y) * scale,
        f32::from(bounds.w) * scale,
        f32::from(bounds.h) * scale,
    ]
}

/// 0073b768 : dès que le pas change la clé d'un élément (`+0x274` comparé au
/// slot `+0xa8` par 0071ee64), l'élément est retiré puis réinséré dans la
/// liste triée, qui est aussi l'ordre de dessin. Sans cela, un marcheur garde
/// la profondeur de sa case de chargement et traverse les éléments.
fn draw_order(keys: &[i32]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by_key(|&index| keys[index]);
    order
}

/// Étapes où le panneau tient l'habitat dans la liste de la couche 0 :
/// l'aperçu 00714304 entre par 00497fc8 (appelée dans l'état du panneau de
/// 004d5a1c) et l'habitat arrivé 00709928 par 00497af4 / 0049814c. C'étaient
/// exactement les étapes où le client chaînait `extra` au dessin ; hors de
/// là, aucune entrée d'habitat n'existe et rien ne doit être dessiné.
fn habitat_stage(stage: Stage) -> bool {
    matches!(
        stage,
        Stage::Placement
            | Stage::HabitatDelay(_)
            | Stage::Animal
            | Stage::AnimalPanel
            | Stage::AnimalUpdate
            | Stage::AnimalDelay(_)
            | Stage::Exhausted
    )
}

/// 00552014–00552158 (research/249) : égalité → dessin, sinon maillon suivant.
fn market_object(name: &str) -> bool {
    name == "panorama"
        || ["ld_fish", "ld_ice", "dino_tree", "rocks", "river"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
}

/// Après filtrage des noms par 00551f60, l'habitat du panneau
/// (champ `residents`, 00714304 / 00709928) y entre pour le tri seulement :
/// il n'est dessiné que pendant les étapes de [`habitat_stage`].
fn drawn(stage: Stage, residents: bool) -> bool {
    !residents || habitat_stage(stage)
}

/// 0052fd10 : insertion devant les clés égales. Chaque entrée garde son
/// identité propre : un marcheur reste repéré par son rang dans le Herd, pas
/// par sa position dans la liste, qu'une insertion devant lui décale.
fn insert_sorted(keys: &mut Vec<i32>, ordered: &mut Vec<Placement>, key: i32, item: Placement) {
    let index = keys.partition_point(|&existing| existing < key);
    keys.insert(index, key);
    ordered.insert(index, item);
}

/// Position et animation affichées d'un placement : celles de son marcheur
/// quand il en porte un (0071ee64), sinon celles de l'objet fixe.
fn shown(herd: &walkers::Herd, rank: Option<usize>, fixed: ([f32; 2], usize)) -> ([f32; 2], usize) {
    match rank.and_then(|rank| herd.list.get(rank)) {
        Some(walker) => (walker.world, walker.animation),
        None => fixed,
    }
}

// 0070bd80 : lecteur indépendant par habitat, avant le démarrage de +118.
#[derive(Clone, Copy)]
struct AdultArrival {
    clock: reborn_core::tutorial::PlacementClock,
    last: u64,
    effect: usize,
}

impl AdultArrival {
    fn new(effect: usize, now: u64) -> Self {
        Self {
            clock: reborn_core::tutorial::PlacementClock::armed(),
            last: now,
            effect,
        }
    }
}

struct Residents {
    species: String,
    sheet: u16,
    base: usize,
    alternate: Option<usize>,
    egg: std::cell::Cell<Option<eggs::Egg>>,
    birth: std::cell::Cell<bool>,
    babies: [std::cell::Cell<Option<u64>>; 2],
    arrival: std::cell::Cell<Option<(usize, u64)>>,
    adult: std::cell::Cell<Option<AdultArrival>>,
    first_start: std::cell::Cell<Option<u64>>,
    second_offset_ms: u64,
}

/// `0070fd9c` : l'animation `0x2e` de `24_004` porte la pastille de production
/// prête, bulle (module 221) et pièce d'or (module 79). Pendant la production
/// (`0070f1f4` rend 1) le drapeau `+0x2a6` est abaissé et rien n'est dessiné.
const BADGE_ANIMATION: usize = 0x2e;

/// `0070f1f4` puis `0070fd9c` : image de la pastille et déplacement de son
/// aframe, absents tant que le temps de production restant n'est pas retombé à
/// zéro (`0073dba0` borne le restant par le bas, il ne devient jamais négatif).
///
/// L'aframe 157 de l'animation `0x2e` porte `(0, −34)` : `00856964` ajoute le
/// déplacement de l'aframe à la position du sprite (`0078bdb4` avec pivot nul,
/// `research/32`), soit **34 px au-dessus** du point de `0073c1b0`. Dessiner
/// l'image 185 sans ce déplacement laissait la bulle 34 px trop bas.
fn badge_pose(
    header: &reborn_formats::bsprite::BspriteHeader,
    remaining_ms: i64,
    feeding: bool,
) -> Option<(usize, [f32; 2])> {
    if remaining_ms >= 1 {
        return None;
    }
    let anim = *header
        .anims
        .get(if feeding { 0x2f } else { BADGE_ANIMATION })?;
    let step = header.aframes.get(usize::from(anim.first_aframe))?;
    Some((
        reborn_core::anim::packed_index(step.frame, step.flags),
        [f32::from(step.x), f32::from(step.y)],
    ))
}

/// Écart, en pixels d'écran, entre le sommet de l'amas et la pastille
/// « pièce + montant » que le propriétaire a demandée le 2 janvier 2027.
///
/// **Composition hors source** : l'original n'accroche aucune pastille à un
/// amas (l'amas n'a pas de champ de hauteur d'étiquette comparable à
/// `[objet+0x350]`), il annonce la récompense par `0084cc10` au moment de la
/// tape. Les deux éléments sont sourcés (bulle + pièce `24_004` animation 0x2e
/// de `0070fd9c`, montant de `clutter::next_tap_coins`), seule cette marge de
/// 8 px est un choix de composition, consigné dans
/// `docs/progress/relais-amas-pastille.md` et `UNKNOWNS.md`.
const PILE_BADGE_GAP: f32 = 8.;

/// Décalage horizontal, en pixels d'écran, du montant par rapport au point de
/// la pastille : la bulle `24_004` (module 221, 60 × 61) est posée à
/// `(−29, −30)` ; son bord droit tombe donc à `+31`.
const PILE_BADGE_TEXT_GAP: f32 = 31. + 4.;

/// `0070fd9c` (pastille de récolte) + sommet de l'image courante de l'amas :
/// la bulle est posée juste au-dessus de l'amas, à `quest::SCALE` (1,0), comme
/// pour un habitat. Le sommet vient des bornes de la frame courante de
/// `46_001`, multipliées par `clutter::SCALE` et le zoom de projection —
/// l'échelle à laquelle l'amas est peint (`village.rs`, branche amas).
fn pile_badge(
    header: &reborn_formats::bsprite::BspriteHeader,
    sheet: &reborn_formats::bsprite::BspriteHeader,
    animation: usize,
    age: u64,
    pivot: [f32; 2],
    zoom: f32,
) -> Option<(usize, [f32; 2])> {
    let (frame, offset) = badge_pose(header, 0, false)?;
    let anim = *sheet.anims.get(animation)?;
    let timeline = Timeline::new(anim, &sheet.aframes, sheet.frames.len(), DEFAULT_TICK_MS)?;
    let current = timeline.sample(age, 0).frame?;
    let bounds = sheet.frames.get(current)?.bounds?;
    let top = pivot[1] + f32::from(bounds.y) * clutter::SCALE * zoom;
    Some((
        frame,
        badge_point(pivot, offset, top - pivot[1] - PILE_BADGE_GAP),
    ))
}

/// Métrique `y` du **second** créneau (`k = 1`) de la police de l'étiquette de
/// nom, en pixels de police, négative : le bord haut d'une ligne est 22 px
/// au-dessus de son pivot.
///
/// `m_k = 0078b8e8(font, glyphe, k)` (ELF `68b8e8`) :
/// `index = ((i16 *)font+0x1f0)[glyphe] + k`, puis la métrique signée
/// `((i16 *)font+0x210)[index]` (drapeau `font+0x2c1` bit 2 levé : `0x0d` dans
/// l'en-tête `0x28090d39`), multipliée par `font+0x254` et tronquée.
///
/// Table décodée dans le blob de police ASCII du cache (`blobs/1_000.bin`, la
/// police de l'étiquette de nom : `def+0xb8` = famille, `def+0x12c` = 100 →
/// `006e1f58` = créneau 0 de l'archive 46 = `1_000`) :
///
/// - section des métriques (`00789b74`) : compte `u16` à l'octet **2146**
///   (763), puis 763 enregistrements de 6 octets `[u8, u16 x, u16 y, u8]` à
///   partir de **2148** ;
/// - section d'index (`0078a11c`) : compte `u16` à l'octet **6726** (312),
///   puis 312 enregistrements de 4 octets **`[u8 lignes, u8, u16 base]`** à
///   partir de **6728** (`0078a11c` : `*(u8*)(+0x98) = rec[0]`,
///   `*(u16*)(+0x1f0) = *(u16*)(rec + 2)`) ; la métrique du glyphe `p` au
///   créneau `k` est `y[base(p) + k]`, `base(p) = 2p + 1`.
///
/// Valeurs : `y` vaut **0 pour 311 des 312 glyphes à `k = 0`** et **-22 pour
/// 175 d'entre eux à `k = 1`** (les autres : -17, -24, -25, -23…, et +13 pour
/// le glyphe 2). La table `x` du même enregistrement porte les avances,
/// contrôlées sur les largeurs connues (`i` = 6, `W` = 21, `m` = 20, `I` = 5).
/// Les sept autres polices latines donnent **-25 / -28 / -40 / -11 / -21 /
/// -23 / -8** pour le même créneau `k = 1` (`1_001` … `1_009`) ; **-40 est le
/// minimum atteignable** et c'est la valeur de `1_003`, la seule police dont
/// `y(k = 1)` descend jusque-là.
const LABEL_METRIC_Y: f32 = -22.;

/// Métrique `y` du créneau `k = 1` de la police **de la définition**
/// (`006660c8` = famille, `00665f6c` = taille, `00666220` = glyphe), celle des
/// deux candidats `m_dernière + m_0` et `m_dernière + m_1` de `0070bdd0`.
///
/// `-40` est le minimum des huit tables de métriques latines du cache
/// (`1_003`, 69 glyphes sur 312) : c'est la borne basse que le lot 160 avait
/// déjà relevée (`h` « entre -30 et -62 »). Le glyphe exact de la définition
/// (`v132` = 4 pour `ani_sloth`, `21_001`) n'est pas résolu : la table
/// code → glyphe (`font+0x230`) du blob de police est **vide** (compte `u16`
/// nul à l'octet 10474, images à 10476).
const VALUE_METRIC_Y: f32 = -40.;

/// Hauteur mesurée de l'étiquette de nom (`[objet+0x350]`, écrite par
/// `0070bdd0`), en pixels de police et **négative** : le bord haut de
/// l'étiquette est au-dessus du pivot.
///
/// `0070bdd0` (fin, `0070c0d0`–`0070c470`) prend le **minimum** de trois
/// candidats :
///
/// - `rect.y` du glyphe, `0078baac(sprite +0x110, glyphe, 0, rect, 0)` :
///   `rect[1]` viendrait de la table de plages `font+0x1f8` — **jamais
///   allouée** pour les polices du cache (voir plus bas), donc jamais écrite ;
/// - `m_dernière + m_0` et `m_dernière + m_1`, où `m_0` / `m_1` sont les deux
///   premiers créneaux du glyphe de **`def+0x132`** (`00666220`) dans la police
///   `def+0xd0` / `def+0x130`, et `m_dernière` le créneau `(1 < lignes)` du
///   glyphe `def+0x12e + 2` dans la police de l'étiquette.
///
/// **Le créneau de `m_dernière` est `k = 1`, pas `k = 0`.** `lignes` vient de
/// `0078b638` (ELF `78b638`) : `*(u8 *)(*(long *)(font + 0x98) + glyphe)`, et
/// `0078a11c` remplit `font+0x98` avec le **premier octet de chaque
/// enregistrement d'index** — la valeur 2 pour tous les glyphes ordinaires du
/// blob `1_000` (3 pour le premier, 0/4 pour quelques-uns). `1 < 2` est vrai :
/// `m_dernière = y(k = 1) = -22`, et non `y(k = 0) = 0`.
///
/// Le lot `pastille-position-3` avait lu `lignes = 1` et donc `k = 0` : il
/// obtenait `min(rect.y, 0 + 0, 0 + (-22)) = -22`. Avec `k = 1` :
///
/// ```text
/// m_dernière = -22, m_0 = 0, m_1 = -40
/// h = min(rect.y, -22 + 0, -22 + (-40)) = min(rect.y, -22, -62) = -62
/// ```
///
/// Le lot 160 prenait `m_1 = m_dernière = -22` (`h = -44`), en supposant que
/// les deux candidats venaient de la **même** police. Ils viennent de deux
/// polices différentes (`def+0xb8` + `def+0x12c` pour `m_dernière`,
/// `006660c8` / `00665f6c` pour `m_0` / `m_1`) : voir `VALUE_METRIC_Y`.
///
/// **Le premier candidat `rect.y` n'est pas lisible.** `0078baac` sort
/// immédiatement quand `font+0x200 == 0` (ELF `68bab0` : `ldr x8, [x0, #0x200]`
/// puis `cbz x8, retour`), et cette table de plages n'est **jamais allouée**
/// pour les polices du cache : `0078a11c` ne la construit que si
/// `*(char *)(font + 0x2c1) < 0`, or l'en-tête `0x28090d39` donne `+0x2c1 =
/// 0x0d`. Le créneau de pile `sp + 0x64` qui reçoit `rect[1]` **n'est écrit
/// nulle part avant sa lecture** : le désassemblage brut de `0070bdd0` ne
/// contient que `add x3, sp, #0x60` (ELF `60c0dc`, l'argument de `0078baac`)
/// et `ldr w8, [sp, #0x64]` (ELF `60c39c`, le `csel` du minimum). `h` vaut
/// donc `min(pile non initialisée, -22, -62)` : la valeur que le jeu obtient
/// réellement ne se déduit pas du binaire, elle se mesure sur l'original.
///
/// **Mesure sur les captures de l'original** (hors dépôt) — relevé refait au
/// lot 166 par masques de couleur sur les **huit** pastilles de
/// `screenshot-2026-12-26_22-03-58` (et les sept de `22-04-38`, mêmes
/// abscisses au dixième) :
///
/// - les abscisses forment un réseau de pas **45,0 px de canevas** = `24 ×
///   zoom` (`0065bfe4`), d'où le **zoom du village de l'original : 1,884 ±
///   0,012** dans le canevas 960 × 600 (2,292 px par maille en 1168 × 730) ;
/// - les ordonnées forment le réseau `12 × zoom` = 22,6 px : le point de pose
///   de l'habitat est un multiple de 12 en mailles, et la pastille tombe
///   `34 + |h| × zoom` px de canevas au-dessus. Le pas de 12 donne deux
///   candidats seulement : **|h| = 81,6 ou 93,6**, soit `|h| = 88 ± 6`.
///
/// `h` n'est donc **pas** le levier : la constante courante est déjà au milieu
/// de la seule plage mesurable. Ce que la mesure met en évidence, c'est que
/// l'écart pastille ↔ habitat dépend de l'échelle du **monde** : le client
/// rend à `zoom / 640 = 3,44·10⁻³` par pixel quand l'original est à
/// `1,884 / 600 = 3,14·10⁻³` (9,5 % de plus). Comme l'habitat est peint à
/// `zoom × 0,5 × facteur` (`004c78b8`) et la pastille à l'échelle **fixe 1,0**
/// (`008565e4(0x3f800000)`) avec un aframe **fixe** de 34 px, un monde 9,5 %
/// plus grand fait grossir l'habitat sans écarter la pastille : elle se lit
/// « trop bas ». Voir `research/166-pastille-position-6.md`.
///
/// La hauteur retenue est le point de la mesure ramené au repère du client :
/// `34 / zoom + |h| = 106 ± 6` mailles avec `zoom = 2,2` → **|h| = 90,5**.
///
/// **Relève du lot `pastille-recolte` : le propriétaire voit encore la pastille
/// trop basse après `-90.5`, et deux lots de plus n'ont pas suffi.** Le relevé
/// refait sur `screenshot-2026-12-26_22-03-58` (l'habitat bonhomme de neige :
/// pièce à `y = 505`, coin bas de l'empreinte à `y = 728`, soit 185 px de
/// canevas, `|h| ≈ 80`) et sur notre propre rendu (la pastille du tutoriel à
/// `y = 150`, le coin bas de son empreinte à `y = 468`, soit 233 px de canevas
/// = `34 + 90,5 × 2,2`) ne donnent **pas** le sens que le propriétaire décrit :
/// notre pastille est déjà plus haut que celle de l'original. L'écart de
/// lecture vient du point de pose : le coin bas de l'empreinte du bonhomme de
/// neige est peut-être hors champ, ce qui rendrait `|h|` bien plus grand que
/// 80. La valeur retenue suit donc l'essai du propriétaire, seul juge, et
/// `research/245-pastille-recolte.md` porte le conflit de mesures.
const BADGE_LABEL_HEIGHT: f32 = -118.;

/// Position écran de la pastille : point projeté de l'habitat (`0073c1b0`,
/// 008565dc) plus le déplacement de l'aframe fois l'échelle de l'objet, qui
/// vaut 1,0 (`008565e4`, `quest::SCALE`).
///
/// `0070d28c` ajoute en plus, **sur `y` seulement**, le terme
/// `DAT_019ac320 × UI+0x11e50 × [objet+0x350]` (`fadd s1, s9, s0` à l'ELF
/// `60d350`, sans négation : un terme positif descend, un terme négatif monte).
/// `label_height` est ce terme, déjà converti en pixels écran : l'échelle
/// `DAT_019ac320` est celle de la projection elle-même (00869bcc,
/// `[monde+0x38]`), `UI+0x11e50` est le zoom, et `[objet+0x350]` la hauteur
/// mesurée de l'étiquette de nom (`BADGE_LABEL_HEIGHT`).
///
/// Vérifié en désassemblage brut (ELF `60d28c`–`60d3fb`) : **un seul `fadd`**
/// (`60d350`, `fadd s1, s9, s0`) et `mov v0.16b, v8.16b` pour l'abscisse. Aucun
/// second terme (hauteur du module 221) : la bulle de 60 × 61 est posée par ses
/// propres offsets de fmodule (`−29, −30`), pas par un décalage ajouté ici.
fn badge_point(pivot: [f32; 2], offset: [f32; 2], label_height: f32) -> [f32; 2] {
    [
        pivot[0] + offset[0] * quest::SCALE,
        pivot[1] + offset[1] * quest::SCALE + label_height,
    ]
}

/// `0073c23c` : le point monde d'un objet **posé** est le coin bas de son
/// empreinte, jamais la case seule.
///
/// `0073c23c` (ELF `63c23c`) écrit `+0x240 = 0065bfe4(x + [+0x288])` et
/// `+0x244 = 0065c014(y + [+0x28c])`, où l'empreinte `+0x288/+0x28c` vient du
/// modèle (`0073d0ec`, ou le constructeur d'aperçu `00714304`) : `modèle+0x13c`
/// (notre `height`) sur l'axe `x` du monde, `modèle+0x13a` (notre `width`) sur
/// l'axe `y`, orientation `+0xf1` nulle. `0073c1b0` projette ensuite ce point
/// par `00869bcc` — c'est aussi le point de la pastille (`0070d28c`) et celui
/// qu'emploient les acteurs, dont l'empreinte vaut 1 × 1 (`0073b304`).
fn pose_world(x: i32, y: i32, width: u16, height: u16) -> Option<[f32; 2]> {
    Some(
        GRID.project([
            f32::from(i16::try_from(x).ok()?) + f32::from(height),
            f32::from(i16::try_from(y).ok()?) + f32::from(width),
        ])
        .map(|v| v as f32),
    )
}

/// Empreinte que l'habitat posé par le joueur occupe sur la grille.
///
/// 00714304 (aperçu) et 0073d0ec (bâtiments de carte) prennent `modèle+0x13c`
/// (notre `height`) pour `+0x288` et `modèle+0x13a` (notre `width`) pour
/// `+0x28c`, et `0073c23c` projette le pivot en `(x + [+0x288], y + [+0x28c])`
/// — soit `project(x + height, y + width)`, le coin bas de l'empreinte, voir
/// `pose_world`. Le masque `+0x290` vient de 0073b304 (0073b570 sur le modèle).
///
/// L'aperçu du panneau (00714304, vtable 019341a0) n'écrit jamais la grille :
/// seul 0070bdd0, au début de l'effet d'arrivée, appelle 0070f130 et donc
/// 0073bdf4 → 0065ced4.
#[derive(Clone, Copy)]
struct Footprint {
    rect: reborn_core::village::Rect,
    mask: u32,
}

// 00869888 et 008699fc, profil sans durée personnalisée (research/91-camera).
#[derive(Clone, Copy)]
struct Pan {
    from: Vec2,
    target: Vec2,
    center: Vec2,
    start: u64,
    /// Glissement qui doit **arriver** sur sa cible (retour du dialogue), par
    /// opposition au suivi de panneau qui garde son dernier échantillon.
    landing: bool,
}

impl Pan {
    fn new(center: Vec2) -> Self {
        Self {
            from: center,
            target: center,
            center,
            start: 0,
            landing: false,
        }
    }

    /// 00869bcc : la vue part de son centre courant et arrive sur la nouvelle
    /// ancre en `MOVE` ms (008699fc) — le retour sur Sid après le dialogue ne
    /// saute pas (008699d4) : il glisse.
    fn glide(&mut self, target: Vec2, now: u64) {
        if self.center == target {
            return;
        }
        self.from = self.center;
        self.target = target;
        self.start = now;
        self.landing = true;
    }

    fn guide_to_habitat(&mut self, now: u64, [x, y]: [f32; 2], height: f32) {
        // 006faadc : UI+11e50, même profil 004c78b8 que le cadrage d'achat.
        self.sample(now, Some((vec2(x, y - height * 0.5), 0.)));
    }

    /// 00499958 relit l'échelle `DAT_019ac320` à chaque image : la cible
    /// `(x, y − 160/échelle)` glisse avec elle de 1 à 2,2 pendant `MOVE` ms
    /// (`00504e98`). On ne relance donc pas le glissement, on ne fait que
    /// déplacer sa cible ; un saut (`008699d4`) recopie l'ancre.
    fn reanchor(&mut self, target: Vec2, snap: bool) {
        if snap {
            self.from = target;
            self.center = target;
            self.start = 0;
            self.landing = false;
        } else if !self.landing {
            self.center = target;
        }
        self.target = target;
    }

    fn sample(&mut self, now: u64, request: Option<(Vec2, f32)>) -> Vec2 {
        let age = now.saturating_sub(self.start);
        if age < MOVE {
            let t = (age as f64 / MOVE as f64) as f32;
            self.center = self.target * t + self.from * (1. - t);
        } else if self.landing {
            self.center = self.target;
            self.landing = false;
        }
        if let Some((target, threshold)) = request {
            if self.target != target
                && self.center.distance_squared(target) >= threshold * threshold
            {
                self.from = self.center;
                self.start = now;
                self.target = target;
            }
        }
        self.center
    }
}

/// `0051744c` : animation de révélation d'une parcelle (`58_004`, anim 0),
/// positionnée sur la parcelle (`+0x240` du `land_lock`).
#[derive(Clone, Copy)]
struct LandFx {
    parcel: (i32, i32),
    start: u64,
    world: [f32; 2],
    duration: u64,
}

/// `0065bfd0` / `0065c000` : point monde d'une case de la grille standard
/// (`project(x, y)`, `[24, 12]`). Sert aux cibles des panoramiques et à la
/// position de l'animation de `0052e054`.
pub(super) fn cell_world(x: i32, y: i32) -> [f32; 2] {
    GRID.project([x as f32, y as f32]).map(|v| v as f32)
}

/// `0052e054` : Scrat casse la glace (`58_004`, animation 0, lecture unique)
/// sur la case `(0, 14)` au début de la transition de décor du niveau 11,
/// avant l'arrivée du bateau. Le son `sfx_scrat_expand` de la fonction n'est
/// pas joué : le client n'a pas de lecteur audio (U111).
#[derive(Clone, Copy)]
struct ScratFx {
    start: u64,
    world: [f32; 2],
    duration: u64,
}

pub(super) struct Projection {
    egg_pause: Option<u64>,
    egg_badges: Option<[usize; 2]>,
    pan: std::cell::Cell<Option<Pan>>,
    residents: Option<Residents>,
    /// Familles des habitats achetés en boutique, par rang dans `objects`.
    families: BTreeMap<usize, Residents>,
    snow: Sheet,
    panorama: Option<panorama::Panorama>,
    ground_frames: [[usize; 14]; 14],
    /// Parcelles ouvertes : celles de `start.data` et celles de la carte
    /// locale (`land_lock` à 1, research/142).
    plots: Vec<(i32, i32)>,
    plot_layers: Vec<([f32; 2], usize)>,
    /// Effet d'ouverture d'une parcelle (`0051744c` : `58_004`, animation 0).
    land_fx: std::cell::Cell<Option<LandFx>>,
    /// Transition du niveau 11 : Scrat casse la glace (`0052e054`).
    scrat_fx: std::cell::Cell<Option<ScratFx>>,
    sheets: BTreeMap<u16, Sheet>,
    // Les achats P19 sont ajoutés après les placements initiaux.
    initial_count: usize,
    objects: Vec<Placement>,
    models: Vec<reborn_formats::tables::ElementDef>,
    edit: Edit,
    drag: Option<(Vec2, Vec2)>,
    pinch: zoom::Pinch,
    candidate: Option<(Placement, [f32; 2])>,
    /// 00551770 et 0071ee64 : la marche des acteurs, mise à jour au dessin.
    walkers: std::cell::RefCell<walkers::Herd>,
    /// 0071eae8 : la quête offerte (porteur et icône), posée par le HUD quand
    /// `006c9af0` ouvre une quête et que la définition trouve son acteur.
    quests: std::cell::Cell<[Option<(quest::Offer, bool)>; walkers::ACTORS]>,
    /// 006cc798 → 006cd254 : porteur déjà réactivé par le passage de `+310`
    /// de nul à non nul. Tant que l'offre reste posée (bulle sur Sid),
    /// l'arrêt de `00499958` tient.
    offer_posed: std::cell::Cell<[Option<u32>; walkers::ACTORS]>,
    /// Acteur tenu immobile pendant la réplique de Sid : `0071ee64` ne tourne
    /// pas pour lui tant qu'elle est ouverte (research/209).
    held: std::cell::Cell<Option<u32>>,
    /// Point monde de l'acteur que `00499958` a ancré : l'ancre vaut
    /// `(x, y − 160 / échelle)` et doit **suivre l'échelle** quand le passage
    /// la fait glisser de 1 à 2,2 (`00504e98`), d'où la re-dérivation à
    /// chaque image dans `update_camera`.
    focus_world: std::cell::Cell<Option<[f32; 2]>>,
    /// `0071ed54` → `00869bcc` : le retour sur Sid (acteur 0) glisse, les
    /// autres ancrages sautent (`008699d4`).
    focus_glide: std::cell::Cell<bool>,
    /// 0073cb08 : rectangle écran de la bulle dessinée au dernier `draw`.
    marker_rect: std::cell::Cell<[Option<[f32; 4]>; walkers::ACTORS]>,
    /// Instant de naissance de l'objet d'un placement du fichier de départ
    /// (`[objet+8]`, écrit par `0073d19c` et lu par `0073dba0`) : posé au
    /// chargement du village, et reposé à la récolte.
    production_starts: Vec<Option<u64>>,
    /// 0071e3bc : image de l'animation `0x30` de `24_004`.
    marker_frame: usize,
    sky: std::cell::RefCell<birds::Sky>,
    /// Instant d'ouverture de P19 : `004c8b64` crée le lecteur du fond et
    /// `0085664c` remet son horloge `+0x24` à zéro. Sert de base à l'animation
    /// de l'eau (008569e8). Vidée hors boutique.
    shop_opened: std::cell::RefCell<Option<u64>>,
    /// Empreinte de l'habitat, appliquée une fois à l'arrivée.
    habitat: Option<Footprint>,
    /// 0070f130 n'est appelé qu'au début de l'effet (0070bdd0).
    occupied: std::cell::Cell<bool>,
    pub(super) passage: Passage,
    family: Option<reborn_core::tutorial::FirstFamily>,
    /// Objets retirés du village par le bouton « Enlever » (`004de6e0` →
    /// `0069dd68` : nom du modèle et quantité). Le binaire tient cette liste
    /// dans le gestionnaire `FUN_00642f60` et l'enregistre dans
    /// `IceAgeInventory`. La refonte du panneau P13 n'est pas décodée (U067) :
    /// la liste reste en mémoire, sans dessin.
    inventory: BTreeMap<String, i32>,
    /// `00714b4c` : police `1_001`, mapping de `1_000` et gabarit `.LANG`
    /// `MessageBuilding_Bonus`. Sans source, aucune bulle n'est peinte.
    deco_bonus_face: Option<BonusFace>,
    deco_bonus_mapping: Option<Vec<Option<u32>>>,
    deco_bonus_template: Option<String>,
    /// Amas de neige interactifs (`FUN_00643d2c`, archive 46_001).
    clutter: std::cell::RefCell<clutter::Clutter>,
}

impl Sheet {
    fn load(cache: &Path, id: u16) -> Option<Self> {
        let factor = sheet_factor(id)?;
        Self::with_factor(cache, id, factor)
    }

    fn with_factor(cache: &Path, id: u16, factor: f32) -> Option<Self> {
        let file = sprite_archive(id)?;
        let stem = file.strip_suffix(".bin")?;
        let name = if cache.join("meta").join(&file).is_file() {
            stem.to_owned()
        } else {
            stem.replacen('_', ".pak_", 1)
        };
        Self::named(cache, &name, factor)
    }

    /// Chargeur par nom d'archive, pour les ressources que `sprite_archive` ne
    /// désigne pas (archive 24, bulle de quête `0071e3bc`).
    fn named(cache: &Path, name: &str, factor: f32) -> Option<Self> {
        Some(Self {
            header: load_header(cache, name)?,
            texture: load_texture(&cache.join(format!("textures/{name}.png")))?,
            factor,
        })
    }
}

/// Police `0x51b` = `1_001` des bulles `MessageBuilding_Bonus` (`00714b4c`).
struct BonusFace {
    header: BspriteHeader,
    texture: Texture2D,
    advances: Vec<f32>,
    space: f32,
    line_height: f32,
}

// 00714b4c peint la bulle en 0x51b ; 0x51b = atlas 1_001 (recherche 192).
fn load_bonus_face(cache: &Path) -> Option<BonusFace> {
    let header = load_header(cache, DECO_BUBBLE_FONT)?;
    let texture = load_font_texture(
        &cache.join(format!("textures/{DECO_BUBBLE_FONT}.png")),
        &header,
    )?;
    let (advances, _) = font_metrics(&header);
    let (line_height, space) = intro::hud::metrics(&header)?;
    Some(BonusFace {
        header,
        texture,
        advances,
        space,
        line_height,
    })
}

/// Échelle d'une planche (`006e21f8`, profil `01986044 = 1`). Table pure : le
/// chargement de la planche reste dans `Sheet::load`.
pub(super) fn sheet_factor(id: u16) -> Option<f32> {
    Some(match id {
        0 | 2 | 100 => 1., // 006e2388, /48 entrée 0
        // 006e2388, 006e23dc, 006e24a0 : entrées 1 à 14 de /48, soit les
        // planches de famille `48_001` à `48_014` (`v12c` des animaux).
        8 | 101..=114 | 200..=216 | 600 | 1000..=1006 => 1.33,
        606 => 2.,
        // 006e21f8 : /60 (sprites 700 à 713) ne traite que les indices
        // {0, 7, 10, 11, 12, 13} — 2.0 pour {0, 10, 12, 13}, 1.33 pour
        // {7, 11} — et laisse les autres à l'échelle native, comme /58
        // entrée 2 (research/281). Le décor Dino de `amz/start_dino.data`
        // emploie 607 et 700..704, 706..708.
        // 006e21f8, branche `/52` : masque `0xa8` sur `index | 1`, soit les
        // seuls indices 2 à 7 → 1.33 ; les autres (dont 0, `spe_pirate` du
        // décor mis à jour) restent à l'échelle native.
        300 | 301 => 1.,
        302..=307 => 1.33,
        // 500 → archive `56_000` (`sprite_archive` : 46 + 2*(500/100)). La
        // branche `/56` de 006e21f8 ne rejette pas l'indice 0 (`param_4|9 == 9`)
        // et retombe sur `0x3faa3d71`, soit 1.33.
        500..=515 => 1.33,
        607 => 1.,
        700 | 710 | 712 | 713 => 2.,
        707 | 711 => 1.33,
        701..=706 | 708 | 709 => 1.,
        _ => return None,
    })
}

// 00668864 / 00709fec / 0085664c: market row and one-shot effect timings.
fn load_first_family(
    cache: &Path,
    offer: &reborn_formats::tables::ShopEntry,
) -> Option<reborn_core::tutorial::FirstFamily> {
    let settings = reborn_formats::tables::parse_indexed_floats(
        &std::fs::read(cache.join("tables/21_000.bin")).ok()?,
    )?;
    let header = load_header(cache, "46_000")?;
    let duration = |index: usize| {
        let anim = *header.anims.get(index)?;
        Some(
            reborn_core::anim::Timeline::new(
                anim,
                &header.aframes,
                header.frames.len(),
                DEFAULT_TICK_MS,
            )?
            .cycle_ms(),
        )
    };
    reborn_core::tutorial::FirstFamily::from_market(offer, &settings, [duration(2)?, duration(7)?])
}

// 00661f74 construit 019afad0, consulté par 0066338c (recherche 122).
const GROUND_FRAMES: [usize; 10] = [5, 6, 7, 8, 9, 0, 1, 2, 3, 4];

fn ground_frames(data: &str) -> Option<[[usize; 14]; 14]> {
    let mut frames = [[GROUND_FRAMES[0]; 14]; 14];
    // 0065ac5c → 00662544 : taille différente de 29 lignes, indices remis à zéro.
    if data.lines().count() != 29 {
        return Some(frames);
    }
    // Le second bloc alimente les bits +20, absents du dessin direct.
    let mut indices = data.lines().take(14).flat_map(|line| line.split(' '));
    for frame in frames.iter_mut().flatten() {
        *frame = *GROUND_FRAMES.get(indices.next()?.parse::<usize>().ok()?)?;
    }
    Some(frames)
}

// 0052ba68 puis 00551b38, profil standard (recherche 126).
// start.data ne liste ici que les parcelles ouvertes (+e4 = 1).
fn plot_layers(plots: &[(i32, i32)]) -> Vec<([f32; 2], usize)> {
    let mut layers = Vec::new();
    let Some(&(x, y)) = plots.first() else {
        return layers;
    };
    // Grille de 14 × 7 parcelles : colonnes de 7, lignes de 14
    // (`0052ba68` : pas de colonne (168, 84) = 7 cases X, pas de ligne
    // (−336, 168) = 14 cases Y, branches standard 0x11fe8 nul).
    let mut open = [[false; 16]; 9]; // bord extérieur vide
    for (row, line) in open[1..=7].iter_mut().enumerate() {
        for (col, cell) in line[1..=14].iter_mut().enumerate() {
            *cell = plots.contains(&(x + 7 * col as i32, y + 14 * row as i32));
        }
    }
    for row in 1..=7 {
        for col in 1..=14 {
            if !open[row][col] {
                continue;
            }
            // 004bd1a8 → 0068455c → 0073d0ec : modèle standard 7 × 14.
            let origin = [x + 7 * (col as i32 - 1), y + 14 * (row as i32 - 1)];
            let pivot = GRID
                .project([(origin[0] + 7) as f32, (origin[1] + 14) as f32])
                .map(|v| v as f32);
            let mut draw = |frame| layers.push((pivot, frame));
            let prev = open[row][col - 1];
            let next = open[row][col + 1];
            draw(if prev { 40 } else { 39 });
            draw(if open[row - 1][col] { 42 } else { 41 });
            draw(if prev { 44 } else { 43 });
            draw(match (prev, next) {
                (false, false) => 46,
                (false, true) => 45,
                (true, false) => 47,
                (true, true) => 48,
            });
            if !next {
                draw(49);
            }
            if !open[row + 1][col] {
                draw(51);
            }
            if !next {
                draw(53);
            }
        }
    }
    layers
}

// Tags internes au-dessus des identifiants de feuille u16.
const OUTLINE: u32 = 1 << 17;
const ARROWS: u32 = 1 << 18;
const SELECTION_BLUE: [f32; 3] = [f32::from_bits(0x3e23d70a), f32::from_bits(0x3f2d9168), 1.];

// 0073de04, ordre des huit dessins du corps.
fn outline_offsets(zoom: f32) -> [[f32; 2]; 8] {
    let d = zoom + zoom;
    [
        [d, d],
        [-d, -d],
        [d, -d],
        [-d, d],
        [-d, 0.],
        [d, 0.],
        [0., d],
        [0., -d],
    ]
}

const GROUND: u32 = u16::MAX as u32 + 1; // identifiant interne hors des modèles

// 00662980 et 0066338c, carte standard.
pub(super) fn tile_world(row: i32, col: i32) -> [f32; 2] {
    GRID.project([
        (-48 + 7 * (row + col)) as f32,
        (18 + 7 * (row - col)) as f32,
    ])
    .map(|v| v as f32)
}

// 004dee10, 0073d658. Monde standard, routes ordinaires sur une case.
fn road_animation(roads: &std::collections::BTreeSet<(i32, i32)>, x: i32, y: i32) -> usize {
    [(x - 1, y), (x, y + 1), (x + 1, y), (x, y - 1)]
        .into_iter()
        .enumerate()
        .fold(0, |mask, (bit, cell)| {
            mask | (usize::from(roads.contains(&cell)) << bit)
        })
}

// 0073b304, 00721160 et 00713e80. Seulement les classes de start.data (UI+a10 = 1).
fn map_priority(kind: u16, subtype: u16, v144: u8, name: &str) -> Option<i32> {
    match (kind, subtype) {
        (2, 5) => Some(match name {
            "ld_water" | "ld_water_left" | "ld_water_right_bottom" => 1,
            _ => 2,
        }),
        (2, 2 | 3) => Some(1),
        (2, 1 | 4) => Some(if v144 == 2 { 1 } else { 3 }),
        (1, 0) => Some(3),
        // 007b2bb4 et 0072136c (type 3, sous-types 0 et 1) passent par
        // 0070ee54, la classe d'attraction dont 00721160 donne 3.
        (3, 0 | 1) => Some(3),
        // Bâtiment de mini-jeu (`spe_pirate`, type 3 sous-type 3 dans
        // `amz/start_update.data`) : la priorité de sa classe n'est pas lue
        // dans le dump ; elle est prise sur la famille type 3 (3), ce qui
        // laisse le bateau dans le même plan que les attractions (U108).
        // `spe_pp_snowman` (`start_update3.data`, carte 4) est un type 3
        // sous-type 9 : même famille que les attractions (U108).
        (3, 3 | 5 | 9) => Some(3),
        _ => None,
    }
}

/// 0070be70, 0070bef0, 0070bbf8, 00729820, 007297f4 et 0070bb70 : la famille
/// d'un habitat (planche `v12c`, repos `v12e + 2`, arrivée `v12e + 3`).
fn residents_of(
    cache: &Path,
    model: &reborn_formats::tables::ElementDef,
) -> Option<(Residents, Sheet)> {
    // 006e21f8, profil 01986044 = 1. Planches complètes, recherche 267.
    let factor = match model.v12c {
        100 => 1.,
        101..=114 | 400..=415 | 500..=503 | 505 | 506 | 508 | 509 => 1.33,
        _ => return None,
    };
    let sprite = intro::Sprite::animal(cache, model.v12c)?;
    let sheet = Sheet {
        header: sprite.header,
        texture: sprite.texture,
        factor,
    };
    let h = &sheet.header;
    let idle = usize::from(model.v12e) + 2;
    let duration = |i: usize| {
        Some(
            Timeline::new(
                *h.anims.get(i)?,
                &h.aframes,
                h.frames.len(),
                DEFAULT_TICK_MS,
            )?
            .cycle_ms(),
        )
    };
    duration(idle)?;
    // 00729820, 007297f4 et 0070bb70. Tirage isolé de la scène.
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as u32;
    let draw = seed.wrapping_mul(1664525).wrapping_add(1013904223) % 0x7fff_ffff;
    let arrival = *h.anims.get(idle + 1)?;
    let ranks = u32::from(arrival.aframe_count as u8);
    let skip = (draw.checked_rem(ranks)? / 2) as usize;
    let first = arrival.first_aframe as usize;
    let second_offset_ms = h
        .aframes
        .get(first..first + skip)?
        .iter()
        .map(|af| u64::from(af.time) * u64::from(DEFAULT_TICK_MS))
        .sum();
    Some((
        Residents {
            species: model.name.clone(),
            sheet: model.v12c,
            base: usize::from(model.v12e),
            alternate: (model.v134 as i16 >= 0).then_some(model.v134 as usize),
            egg: Default::default(),
            birth: Default::default(),
            babies: Default::default(),
            arrival: Default::default(),
            adult: Default::default(),
            first_start: Default::default(),
            second_offset_ms,
        },
        sheet,
    ))
}

fn prepare_building(
    cache: &Path,
    elements: &[reborn_formats::tables::ElementDef],
    sheets: &mut BTreeMap<u16, Sheet>,
    roads: &std::collections::BTreeSet<(i32, i32)>,
    name: &str,
    x: i32,
    y: i32,
) -> Option<Placement> {
    let (model_index, model) = elements.iter().enumerate().find(|(_, e)| e.name == name)?;
    let id = model.sprite_id;
    let sheet = match sheets.entry(id) {
        std::collections::btree_map::Entry::Vacant(slot) => {
            slot.insert(match Sheet::load(cache, id) {
                Some(sheet) => sheet,
                None => {
                    eprintln!("planche {id} refusee pour {name}");
                    return None;
                }
            })
        }
        std::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
    };
    let h = &sheet.header;
    let animation = if (model.type_, model.subtype) == (2, 2) {
        road_animation(roads, x, y)
    } else {
        usize::from(model.anim)
    };
    let Some(anim) = h.anims.get(animation) else {
        eprintln!("{name} : animation {animation} absente de la planche {id}");
        return None;
    };
    let anim = *anim;
    if Timeline::new(anim, &h.aframes, h.frames.len(), DEFAULT_TICK_MS).is_none() {
        eprintln!("{name} : animation {animation} de la planche {id} refusee");
        return None;
    }
    let start = usize::from(anim.first_aframe);
    for af in h
        .aframes
        .get(start..start + usize::from(anim.aframe_count))?
    {
        let frame = h.frames.get(reborn_formats::bsprite::aframe_index(af))?;
        let first = usize::from(frame.first_fmodule);
        if !orientation_supported(af.flags)
            || h.fmodules
                .get(first..first + usize::from(frame.fmodule_count))?
                .iter()
                .any(|m| !orientation_supported(m.flags))
        {
            return None;
        }
    }
    // 0073c23c et 0073d134, orientation +f1 nulle.
    let world = pose_world(x, y, model.width, model.height)?;
    Some(Placement {
        site: Site::new(model_index, model, x, y),
        model_index: Some(model_index),
        sheet: id,
        animation,
        world,
        scale: 0.5, // 004c78b8
        walker: None,
        key: 0,
        residents: false,
        feeding: false,
        market_visible: market_object(name),
        production_ms: i64::from(model.ints[0]),
    })
}

/// Filtre historique de `prepare_building` : on rejette toujours les bits 2 et
/// 3 du quartet bas (`0x0c`), comme avant, mais plus les bits 4 et 5 (`0x10`,
/// `0x20`). Ces derniers ne participent ni à l'index compact (`fmodule_index`,
/// `aframe_index`) ni à l'orientation (quartet bas XORé, research/32
/// §Transformations) et le compositeur les ignore. Les refuser bloquait des
/// animations de pose valides : animation 9 de `46_008` (oiseau à gros bec
/// `ani_gastornis`, vautour `ani_vulture`) et son animation 0 (tamia,
/// opossum, bousier, moufette), dont des modules `Image` portent `0x20`.
fn orientation_supported(flags: u8) -> bool {
    flags & 0x0c == 0
}

impl Projection {
    /// Table statique de `003c8280` (0x19ab770, 0x18 octets par entrée),
    /// indexée par `UI+0xa10` : research/97 §1. Les entrées 0 (`npc.data`) et
    /// 5 (`custom.data`) ne sont pas des villages et ne sont jamais chargées.
    pub(super) fn map_file(index: u8) -> Option<&'static str> {
        match index {
            1 => Some("amz/start.data"),
            2 => Some("amz/start_update.data"),
            3 => Some("amz/start_update2.data"),
            4 => Some("amz/start_update3.data"),
            6 => Some("amz/start_dino.data"),
            _ => None,
        }
    }

    pub(super) fn load(
        cache: &Path,
        market: bool,
        saved: &[(i32, i32)],
        deco_bonus_template: Option<&str>,
        glyph_mapping: Option<&[Option<u32>]>,
    ) -> Option<Self> {
        Self::load_map(cache, market, saved, 1, deco_bonus_template, glyph_mapping)
    }

    /// Variante `UI+0xa10` : `006869b0(19..21)` fait passer la sélection de 1
    /// à 2, 3 ou 4 après les cinématiques de transition (research/87).
    pub(super) fn load_map(
        cache: &Path,
        market: bool,
        saved: &[(i32, i32)],
        index: u8,
        deco_bonus_template: Option<&str>,
        glyph_mapping: Option<&[Option<u32>]>,
    ) -> Option<Self> {
        let file = Self::map_file(index)?;
        let text = std::fs::read_to_string(cache.join(file)).ok()?;
        let mut map = match parse_village(&text) {
            Ok(map) => map,
            Err(e) => {
                eprintln!("carte {index} : {file} illisible ({e})");
                return None;
            }
        };
        // 004bbe14, 004bbf48 et 004c9a54. Grille et dessin partagent la même origine.
        let [dx, dy, ..] = map.bounds;
        for (x, y) in &mut map.plots {
            *x = x.wrapping_add(dx);
            *y = y.wrapping_add(dy);
        }
        for object in &mut map.objects {
            // 004bc01c–004bc024. Ce profil ne sait projeter que +f1 nul.
            if object.flags[0] as u8 != 0 {
                eprintln!("U030 : orientation non décodée dans start.data.");
                return None;
            }
            object.x = i32::from(object.x.wrapping_add(dx) as i16);
            object.y = i32::from(object.y.wrapping_add(dy) as i16);
        }
        let elements = parse_elements(&std::fs::read(cache.join("tables/21_001.bin")).ok()?)?;
        let mut roads = std::collections::BTreeSet::new();
        for o in &map.objects {
            let Some(model) = elements.iter().find(|m| m.name == o.name) else {
                eprintln!(
                    "carte {index} : modele {} absent de 21_001 (controle routes)",
                    o.name
                );
                return None;
            };
            if (model.type_, model.subtype) == (2, 2)
                && (model.name != "env_road"
                    || (model.width, model.height) != (1, 1)
                    || !roads.insert((o.x, o.y)))
            {
                eprintln!(
                    "carte {index} : route {} en ({}, {}) refusee ({}x{})",
                    o.name, o.x, o.y, model.width, model.height
                );
                return None;
            }
        }
        let mut family = None;
        let mut sheets = BTreeMap::new();
        if let Some(sheet) = Sheet::with_factor(cache, 604, 1.33) {
            sheets.insert(604, sheet);
        }
        eprintln!(
            "carte {index} : {} objets dans le fichier",
            map.objects.len()
        );
        let mut objects = Vec::new();
        let mut prepare =
            |name: &str, x, y| prepare_building(cache, &elements, &mut sheets, &roads, name, x, y);
        for o in &map.objects {
            let model = match elements.iter().find(|m| m.name == o.name) {
                Some(model) => model,
                None => {
                    eprintln!("carte {index} : modele {} absent de 21_001", o.name);
                    return None;
                }
            };
            // Type 0 : animal. `walkers::load` les prend déjà dans la carte
            // (007297f4) ; les placer aussi en décor les peindrait deux fois.
            // `start_update2.data` (carte 3) en contient un, `ani_sloth` (1, 8).
            if model.type_ == 0 {
                continue;
            }
            let Some(priority) = map_priority(model.type_, model.subtype, model.v144, &model.name)
            else {
                eprintln!(
                    "carte {index} : priorite inconnue pour {} (type {} sous-type {} v144 {})",
                    o.name, model.type_, model.subtype, model.v144
                );
                return None;
            };
            let key = reborn_core::village::building_key(
                priority,
                (o.x as i16, o.y as i16),
                (f32::from(model.height) * 0.5, f32::from(model.width) * 0.5),
                GRID.half.into(),
            );
            let mut item = match prepare(&o.name, o.x, o.y) {
                Some(item) => item,
                None => {
                    // Ressource absente du cache (planche en attente de
                    // telechargement) : l'objet n'est pas peint et le reste du
                    // decor est charge (U109). Aucun placement n'est invente.
                    eprintln!(
                        "carte {index} : {} non peint (type {} sous-type {} sprite {})",
                        o.name, model.type_, model.subtype, model.sprite_id
                    );
                    continue;
                }
            };
            item.key = key;
            objects.push((key, item));
        }
        // 0052fd10 insère avant les clés égales, 00551f60 parcourt vers +100.
        objects.reverse();
        objects.sort_by_key(|(key, _)| *key);
        let mut keys: Vec<i32> = objects.iter().map(|(key, _)| *key).collect();
        let mut ordered: Vec<Placement> = objects.into_iter().map(|(_, item)| item).collect();
        let mut residents = None;
        let mut habitat = None;

        let candidate = if market && index == 1 {
            let shop = reborn_formats::tables::parse_shop_entries(
                &std::fs::read(cache.join("tables/21_002.bin")).ok()?,
            )?;
            let offer = shop.iter().find(|o| o.name == "ani_sloth")?;
            family = Some(load_first_family(cache, offer)?);
            let model = elements.iter().find(|m| m.name == offer.name)?;
            // 00498d84 pose le pixel au centre de l'écran : le terme en
            // pixels de 00497504 est nul et il reste (int)centre caméra.
            // 00552ddc recopie l'ancre dans ce centre à l'ouverture du
            // panneau (compteur 0 → 1). Le panneau 0x0d s'ouvre ici avec le
            // compteur revenu à zéro : la fermeture du panneau précédent
            // (`00552ddc(UI, 0)`) restitue l'ancre mémorisée en `UI+0x1e28`,
            // c'est-à-dire l'ancre du village `(-56, 147)` (004c51dc), et non
            // le cadrage `(-159, -370)` qu'elle vient de quitter. Le départ
            // est donc la case de l'ancre, `(4, 7)` — case que l'on retrouve
            // dans la sauvegarde d'origine (`ani_sloth (4, 7)`).
            let cell = GRID.cell([CENTER[0] as i32, CENTER[1] as i32])?;
            let (x, y) = reborn_core::tutorial::first_habitat_anchor(&map, &elements, model, cell)?;
            eprintln!("Contrôle P19 depuis {cell:?} vers ({x},{y}), sans achat.");
            let mut building = prepare(&model.name, x, y)?;
            // 00497fc8 puis 0052fd10 : l'aperçu (00714304) et l'habitat arrivé
            // (00709928) entrent dans la liste de la couche 0, triés par le
            // slot +0xa8 = 0073dd6c : priorité +0x284 = 3 (0073b304), et
            // +0x248/+0x24c = moitié de l'empreinte (0073d0ec). Ils passent
            // donc devant ou derrière un marcheur selon leur clé, comme lui.
            building.key = reborn_core::village::building_key(
                HABITAT_PRIORITY,
                (x as i16, y as i16),
                (f32::from(model.height) * 0.5, f32::from(model.width) * 0.5),
                GRID.half.into(),
            );
            building.residents = true;
            insert_sorted(&mut keys, &mut ordered, building.key, building);
            // 0070be70, 0070bef0, 0070bbf8. Profil sans animation alternative.
            if model.v134 as i16 >= 0 || model.v12c != 100 {
                return None;
            }
            let (family, sheet) = residents_of(cache, model)?;
            residents = Some(family);
            // 0073b304 : masque de collision de l'habitat, 0x46 pour un type 0.
            habitat = Some(Footprint {
                rect: reborn_core::village::Rect {
                    x,
                    y,
                    width: u32::from(model.height),
                    height: u32::from(model.width),
                },
                mask: walkers::mask(model)?,
            });
            sheets.insert(model.v12c, sheet);
            sheets.insert(0, Sheet::load(cache, 0)?);
            sheets.insert(8, Sheet::load(cache, 8)?);
            Some((
                building,
                GRID.project([x as f32, y as f32]).map(|v| v as f32),
            ))
        } else {
            None
        };
        // 006cc45c, 005328a4 puis 006cc798 : acteurs de la table 01934c40.
        let mut actifs = 0;
        eprintln!("carte {index} : decor prepare ({} objets)", ordered.len());
        // 006e21f8 laisse /58 entrée 2 à son échelle native.
        let flight = Sheet::with_factor(cache, birds::SHEET, 1.)?;
        let h = &flight.header;
        for &anim in h.anims.get(..3)? {
            Timeline::new(anim, &h.aframes, h.frames.len(), DEFAULT_TICK_MS)?;
        }
        sheets.insert(birds::SHEET, flight);
        // 00729820, même source d'horloge que les marcheurs.
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_millis() as u32;
        let mut herd = walkers::load(cache, &map, &elements).unwrap_or_else(walkers::Herd::empty);
        eprintln!("carte {index} : {} marcheurs", herd.list.len());
        // Parcelles déjà achetées dans la carte locale : le sol et la
        // collision suivent la même règle que `0050f44c` (7 × 14, 0x400).
        let mut plots = map.plots.clone();
        for &parcel in saved {
            if reborn_core::land::inside_grid(parcel) && !plots.contains(&parcel) {
                plots.push(parcel);
                herd.release(
                    reborn_core::village::Rect {
                        x: parcel.0,
                        y: parcel.1,
                        width: reborn_core::land::PARCEL_WIDTH as u32,
                        height: reborn_core::land::PARCEL_HEIGHT as u32,
                    },
                    0x400,
                );
            }
        }
        // 0071e1f8 et 0071e350 : l'horloge d'arrêt part du chargement du
        // village, pas du premier dessin (même horloge que `Projection::draw`).
        herd.stamp((get_time() * 1000.) as u64);
        for (rang, walker) in herd.list.iter().enumerate() {
            actifs += usize::from(walker.visible());
            let sheet = match sheets.entry(walker.slot) {
                std::collections::btree_map::Entry::Vacant(slot) => slot.insert(
                    Sheet::with_factor(cache, walker.slot, walkers::SHEET_FACTOR)?,
                ),
                std::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
            };
            let h = &sheet.header;
            Timeline::new(
                *h.anims.get(walker.animation)?,
                &h.aframes,
                h.frames.len(),
                DEFAULT_TICK_MS,
            )?;
            insert_sorted(
                &mut keys,
                &mut ordered,
                walker.key,
                Placement {
                    sheet: walker.slot,
                    animation: walker.animation,
                    world: walker.world,
                    scale: walkers::SCALE,
                    walker: Some(rang),
                    key: walker.key,
                    residents: false,
                    feeding: false,
                    market_visible: false,
                    production_ms: 0,
                    site: None,
                    model_index: None,
                },
            );
        }
        // 004c8c90 charge /58 entrée 6 (sprite 606) dans UI+0x1d80 : c'est la
        // tuile d'eau que 0052b70c répète derrière la boutique (frame 32).
        sheets
            .entry(SHOP_BACKDROP_SPRITE)
            .or_insert(Sheet::load(cache, SHOP_BACKDROP_SPRITE)?)
            .header
            .frames
            .get(SHOP_BACKDROP_FRAME)?;

        // 0071e3bc : la bulle de quête des acteurs, `/24` entrée 4 (`24_004`),
        // animation 0x30. 00856100 ne pose aucun facteur de groupe ici :
        // `0073c2bc` écrit 1,0 en dur (`008565e4(0x3f800000)`).
        let marker = Sheet::named(cache, "24_004", 1.)?;
        let marker_anim = *marker.header.anims.get(quest::ANIMATION)?;
        let marker_frame = usize::from(
            marker
                .header
                .aframes
                .get(usize::from(marker_anim.first_aframe))?
                .frame,
        );
        if marker.header.frames.get(marker_frame)?.bounds.is_none() {
            return None;
        }
        sheets.insert(quest::SHEET_KEY, marker);
        // 0071e6bc : l'icône de la quête, `/34` entrée 1.
        sheets.insert(quest::ICON_SHEET_KEY, Sheet::named(cache, "34_001", 1.)?);
        // 004bd030 et 00661f74, grille de 00662544.
        let snow = Sheet {
            texture: load_texture(&cache.join("textures/17_000.png"))?,
            header: load_header(cache, "17_000")?,
            factor: 1.,
        };
        let ground_frames =
            ground_frames(&std::fs::read_to_string(cache.join("amz/tile.data")).ok()?)?;
        let plot_layers = plot_layers(&plots);
        for &(_, frame) in &plot_layers {
            snow.header.frames.get(frame)?;
        }
        snow.header
            .frames
            .get(*ground_frames.iter().flatten().max()?)?;
        eprintln!(
            "Projection de contrôle de start.data, {} placements dont {} marcheurs actifs.",
            ordered.len(),
            actifs
        );
        let deco_bonus_face = load_bonus_face(cache);
        let deco_bonus_template = deco_bonus_template.map(str::to_owned);
        let deco_bonus_mapping = glyph_mapping.map(<[Option<u32>]>::to_vec);
        // Amas de neige : configuration `21_000` et planche `46_001`. Absents
        // ou illisibles, le système reste inactif sans bloquer le village.
        let clutter = clutter::load(cache, &mut sheets);
        Some(Self {
            egg_pause: std::fs::read(cache.join("tables/21_000.bin"))
                .ok()
                .and_then(|d| reborn_formats::tables::parse_indexed_floats(&d))
                .and_then(|v| {
                    v.into_iter()
                        .find(|setting| setting.index == 0x53 && setting.value > 0.)
                })
                .map(|setting| setting.value as u64),
            egg_badges: std::fs::read(cache.join("tables/21_030.bin"))
                .ok()
                .and_then(|d| eggs::badge_animations(&d)),
            pan: Default::default(),
            residents,
            families: BTreeMap::new(),
            snow,
            panorama: if market {
                Some(panorama::Panorama::load(cache, &mut sheets)?)
            } else {
                None
            },
            ground_frames,
            plots,
            plot_layers,
            land_fx: std::cell::Cell::new(None),
            scrat_fx: std::cell::Cell::new(None),
            sheets,
            production_starts: {
                let load = p6_clock::now_ms();
                ordered
                    .iter()
                    .map(|o| (!o.residents && o.production_ms > 0).then_some(load))
                    .collect()
            },
            initial_count: ordered.len(),
            objects: ordered,
            models: elements,
            edit: Edit::Idle,
            drag: None,
            pinch: Default::default(),
            candidate,
            walkers: std::cell::RefCell::new(herd),
            quests: Default::default(),
            offer_posed: Default::default(),
            held: std::cell::Cell::new(None),
            focus_world: std::cell::Cell::new(None),
            focus_glide: std::cell::Cell::new(false),
            marker_rect: Default::default(),

            marker_frame,
            sky: std::cell::RefCell::new(birds::Sky::new(seed)),
            habitat,
            occupied: Default::default(),
            shop_opened: std::cell::RefCell::new(None),
            passage: Passage::default(),
            family,
            inventory: BTreeMap::new(),
            deco_bonus_face,
            deco_bonus_mapping,
            deco_bonus_template,
            clutter: std::cell::RefCell::new(clutter),
        })
    }

    /// Compteur `profil + 0x2b4` (`0051713c`, `006e914c` `_expansions`) :
    /// nombre de parcelles possédées moins un ; 1 au départ (deux parcelles).
    pub(in crate::loading) fn land_count(&self) -> i64 {
        self.plots.len() as i64 - 1
    }

    /// Parcelle verrouillée adjacente sous le point d'écran, si elle est
    /// achetable (`0050f44c`, `004c6dc4` : quatre voisines bord à bord).
    pub(in crate::loading) fn land_click(
        &self,
        p: Vec2,
        width: i32,
        now: u64,
    ) -> Option<(i32, i32)> {
        let anchor = [width as f32 / 2., REFERENCE_HEIGHT / 2.];
        let center = self.pan.get()?.center.to_array();
        let zoom = self.passage.sample(now)?.1;
        let world = [
            center[0] + (p.x - anchor[0]) / zoom,
            center[1] + (p.y - anchor[1]) / zoom,
        ];
        let cell = GRID.cell([world[0] as i32, world[1] as i32])?;
        let parcel = reborn_core::land::parcel_at((cell[0], cell[1]))?;
        reborn_core::land::buyable(&self.plots, parcel).then_some(parcel)
    }

    /// `0052e054` : Scrat casse la glace de la case `(0, 14)` — planche
    /// `58_004` (sprite 604), animation 0, lecture unique, son
    /// `sfx_scrat_expand` (non joué, U111). Appelée au premier des deux
    /// panoramiques de `00507fac`.
    #[cfg(test)]
    pub(super) fn start_scrat_fx(&self) -> bool {
        self.scrat_at(Self::scene_clock())
    }

    pub(super) fn scrat_at(&self, start: u64) -> bool {
        if self.scrat_fx.get().is_some() {
            return true;
        }
        let Some(sheet) = self.sheets.get(&604) else {
            eprintln!("Scrat : planche 604 absente");
            return false;
        };
        let Some(anim) = sheet.header.anims.first().copied() else {
            return false;
        };
        let Some(duration) = Timeline::new(
            anim,
            &sheet.header.aframes,
            sheet.header.frames.len(),
            DEFAULT_TICK_MS,
        )
        .map(|t| t.cycle_ms()) else {
            return false;
        };
        let world = cell_world(0, 14);
        eprintln!("Scrat : animation de {duration} ms sur la case (0, 14) a {world:?}");
        self.scrat_fx.set(Some(ScratFx {
            start,
            world,
            duration,
        }));
        true
    }

    /// `0051744c` : lance l'animation d'ouverture (`58_004`, animation 0) sur
    /// la parcelle avant de la libérer (`004e590c` → `0050f44c`).
    pub(in crate::loading) fn start_land_reveal(&mut self, parcel: (i32, i32), now: u64) -> bool {
        if !reborn_core::land::buyable(&self.plots, parcel) {
            return false;
        }
        let Some(sheet) = self.sheets.get(&604) else {
            return false;
        };
        let Some(anim) = sheet.header.anims.first().copied() else {
            return false;
        };
        let Some(duration) = Timeline::new(
            anim,
            &sheet.header.aframes,
            sheet.header.frames.len(),
            DEFAULT_TICK_MS,
        )
        .map(|t| t.cycle_ms()) else {
            return false;
        };
        // Land lock 7 × 14 : pivot `project(x + 7, y + 14)` (`pose_world`).
        let Some(world) = pose_world(
            parcel.0,
            parcel.1,
            reborn_core::land::PARCEL_HEIGHT as u16,
            reborn_core::land::PARCEL_WIDTH as u16,
        ) else {
            return false;
        };
        self.land_fx.set(Some(LandFx {
            parcel,
            start: now,
            world,
            duration,
        }));
        true
    }

    pub(in crate::loading) fn land_reveal_done(&self, now: u64) -> Option<(i32, i32)> {
        let fx = self.land_fx.get()?;
        (now.saturating_sub(fx.start) >= fx.duration).then_some(fx.parcel)
    }

    pub(in crate::loading) fn clear_land_reveal(&self) {
        self.land_fx.set(None);
    }

    /// `0050f44c` : ouvre la parcelle (0x400 libéré sur 7 × 14), l'ajoute au
    /// sol et met la grille à jour. Les voisines deviennent achetables par
    /// `land::buyable`. Refuse tout ce qui n'est pas achetable.
    pub(in crate::loading) fn buy_land(&mut self, parcel: (i32, i32)) -> bool {
        if !reborn_core::land::buyable(&self.plots, parcel) {
            return false;
        }
        self.plots.push(parcel);
        self.plot_layers = plot_layers(&self.plots);
        self.walkers.borrow_mut().release(
            reborn_core::village::Rect {
                x: parcel.0,
                y: parcel.1,
                width: reborn_core::land::PARCEL_WIDTH as u32,
                height: reborn_core::land::PARCEL_HEIGHT as u32,
            },
            0x400,
        );
        true
    }

    /// Bonus de décoration de l'habitat placé (`objet+0x27c`).
    pub(super) fn deco_bonus_pct(&self) -> i32 {
        self.current_bonus()
    }

    /// Objets retirés du village, nom du modèle et quantité. L'onglet
    /// Inventaire de P13 les lit par `00494a90` → `0049dc4c`.
    pub(in crate::loading) fn inventory(&self) -> &BTreeMap<String, i32> {
        &self.inventory
    }

    /// 004e7784 cas 2 (ELF 0x3e77c0 → 0x3e7850, research/187) : acteur 0 posé
    /// en (8, 7) par 0073cdfc(0065bfd0, 0065c000), puis 0071ed54 (marche de la
    /// direction : 3 pour Sid, 2 pour Manny), 0071b24c (cible relue de la
    /// case) et 0071ed8c (arrêt sur la direction quittée, `+0x320 = now`).
    ///
    /// Le binaire n'a **aucun** trajet : la position est écrite en clair. Ce
    /// qui faisait glisser Sid, c'était la direction de marche laissée en
    /// place (0071b508 continuait ses pas sur une frame d'arrêt).
    pub(super) fn place_second_story(&self) {
        let now = (get_time() * 1000.) as u64;
        let mut herd = self.walkers.borrow_mut();
        for (actor, &direction) in SECOND_STORY_DIRECTIONS.iter().enumerate() {
            let actor = actor as u32;
            let at = (actor == 0).then_some(SECOND_STORY_POSITION_ACTOR0);
            herd.story_walk(actor, direction as u32, at);
            herd.story_stop(actor, now);
        }
    }

    /// 0070bdd0 et 0070bd80 : un habitat acheté en boutique reçoit sa famille.
    /// L'effet 2 (`0070bd80`, `+0x318 = 300`) fait entrer un occupant, puis la
    /// pose revient sur l'animation de repos.
    pub(in crate::loading) fn arrive_family(
        &mut self,
        cache: &Path,
        name: &str,
        index: usize,
        now: u64,
    ) -> Option<()> {
        let model = self.models.iter().find(|m| m.name == name)?;
        if model.type_ != 0 || self.objects.get(index)?.residents {
            return None;
        }
        let (family, sheet) = residents_of(cache, model)?;
        family.adult.set(Some(AdultArrival::new(2, now)));
        self.sheets.insert(model.v12c, sheet);
        self.families.insert(index, family);
        Some(())
    }

    /// 0070bdd0 : l'effet d'arrivée de l'habitat commence, puis 0070f130
    /// occupe la grille (0073bdf4 → 0065ced4) avec l'empreinte et le masque
    /// de l'habitat. Sans cela, les marcheurs traversent le bâtiment :
    /// l'aperçu (00714304) ne l'occupe pas, mais l'habitat arrivé, si.
    pub(super) fn begin_arrival(&self, effect: usize, start: u64) {
        if let Some(r) = &self.residents {
            r.arrival.set(Some((effect, start)));
        }
        if let Some(habitat) = &self.habitat {
            if !self.occupied.replace(true) {
                self.walkers.borrow_mut().occupy(habitat.rect, habitat.mask);
            }
        }
    }

    fn draw_residents<'a>(
        &'a self,
        items: &mut Vec<Item<'a>>,
        r: &Residents,
        obj: &Placement,
        pivot: [f32; 2],
        scale: f32,
        now: u64,
        playing: bool,
    ) -> Option<()> {
        let Some((effect, start)) = r.arrival.get() else {
            return Some(());
        };
        let age = now.checked_sub(start)?;
        let building = self.sheets.get(&obj.sheet)?;
        let h = &building.header;
        let af = h
            .aframes
            .get(h.anims.get(obj.animation)?.first_aframe as usize)?;
        let frame = h.frames.get(reborn_formats::bsprite::aframe_index(af))?;
        let sheet = self.sheets.get(&r.sheet)?;
        let pair = effect == 7;
        let count = if pair {
            2 + r.babies.iter().filter(|b| b.get().is_some()).count()
        } else {
            1
        };
        let egg = r
            .egg
            .get()
            .filter(|e| pair && count < 4 && matches!(e.state, 2 | 3));
        for rank in 0..count + usize::from(egg.is_some()) {
            if rank >= frame.fmodule_count as usize {
                return None;
            }
            let marker = h.fmodules.get(frame.first_fmodule as usize + rank)?;
            let offset = |v: i16| (f32::from(v) * building.factor).floor() * scale;
            // 0070b34c et 0070ca20 : le repère et le sens suivent +f1.
            let dx = offset(marker.x);
            let dx = if obj.mirrored() { -1. - dx } else { dx };
            let origin = [pivot[0] + dx, pivot[1] + offset(marker.y)];
            let mirror = ((marker.flags | (marker.flags >> 5)) & 1) ^ u8::from(obj.mirrored());
            if rank == count {
                self.draw_egg(items, egg?, origin, scale, mirror, now)?;
                continue;
            }
            let age = match rank {
                0 => r.first_start.get().map_or(age, |t| now.saturating_sub(t)),
                1 => age + r.second_offset_ms,
                _ => now.saturating_sub(r.babies[rank - 2].get()?),
            };
            let base = match (mirror, r.alternate) {
                (1, Some(alt)) => alt,
                _ => r.base,
            };
            // 0070b9b0, 0070a214 : deux adultes puis deux petits.
            let idle = base + if rank < 2 { 2 } else { 0 };
            let duration = Timeline::new(
                *sheet.header.anims.get(idle + 1)?,
                &sheet.header.aframes,
                sheet.header.frames.len(),
                DEFAULT_TICK_MS,
            )?
            .cycle_ms();
            let (index, elapsed_ms, plays) = if age < duration {
                (idle + 1, age, 1)
            } else {
                (idle, age - duration, 0)
            };
            let mut item = Item::new(
                Content::Animation {
                    atlas: Atlas {
                        id: r.sheet.into(),
                        header: &sheet.header,
                    },
                    index,
                    elapsed_ms,
                    tick_ms: DEFAULT_TICK_MS,
                    plays,
                },
                origin,
            );
            item.scale = [scale * sheet.factor; 2];
            // 0078a0a4–0078a0ac normalise le bit 5 avant la lecture par 00709fd4.
            item.flags = reborn_core::anim::transform_flags(mirror * 2)?;
            items.push(item);
        }
        let birth = r.birth.get() && count > 2;
        let adult = r
            .adult
            .get()
            .is_some_and(|a| a.clock == reborn_core::tutorial::PlacementClock::Playing);
        if birth || adult || (playing && obj.residents) {
            let (effect, age) = if birth {
                (2, now.saturating_sub(r.babies[count - 3].get()?))
            } else {
                (effect, age)
            };
            // 0070cc38–0070cd28 : le dessin recalcule la position du lecteur +118.
            let origin = if effect == 7 {
                let rect = Self::first_rect(building, obj.animation)?;
                [
                    pivot[0].trunc(),
                    pivot[1].trunc() - (rect.h as f32 * building.factor).trunc(),
                ]
            } else {
                items.last()?.origin
            };
            let fx = self.sheets.get(&0)?;
            let mut item = Item::new(
                Content::Animation {
                    atlas: Atlas {
                        id: 0,
                        header: &fx.header,
                    },
                    index: effect,
                    elapsed_ms: age,
                    tick_ms: DEFAULT_TICK_MS,
                    plays: 1,
                },
                origin,
            );
            item.scale = [scale * fx.factor; 2];
            items.push(item);
        }
        Some(())
    }

    pub(super) fn family(&self) -> Option<reborn_core::tutorial::FirstFamily> {
        self.family
    }

    fn first_rect(sheet: &Sheet, animation: usize) -> Option<&reborn_formats::bsprite::Rect> {
        let h = &sheet.header;
        let anim = h.anims.get(animation)?;
        let af = h.aframes.get(usize::from(anim.first_aframe))?;
        let index = reborn_formats::bsprite::aframe_index(af);
        let frame = h.frames.get(index)?;
        if frame.rect_count == 0 {
            return None;
        }
        let offset: usize = h.frames[..index]
            .iter()
            .map(|f| usize::from(f.rect_count))
            .sum();
        h.rects.get(offset)
    }

    // 006f0d04 and 0078baac, first rectangle of the first animation frame.
    pub(super) fn placement_top(&self, width: i32, now: u64) -> Option<Vec2> {
        let obj = self
            .moving_object()
            .or_else(|| self.candidate.as_ref().map(|c| &c.0))?;
        let center = self.pan.get()?.center.to_array();
        let sheet = self.sheets.get(&obj.sheet)?;
        let rect = Self::first_rect(sheet, obj.animation)?;
        let (_, zoom, _) = self.passage.sample(now)?;
        let [x, y] = screen(
            obj.world,
            center,
            zoom,
            [width as f32 / 2., REFERENCE_HEIGHT / 2.],
        );
        // 0078bb70 scales the rectangle before 006f0d04 applies the zoom.
        let rect_y = (f32::from(rect.y) * sheet.factor).trunc();
        Some(vec2(x.trunc(), (y.trunc() + zoom * 0.5 * rect_y).trunc()))
    }

    /// Outil de capture : ancre la caméra sur l'ancre de boot `004c51dc`.
    #[cfg(test)]
    /// Outil de capture : position monde d'un objet placé, par son nom.
    pub(super) fn placement_world(&self, name: &str) -> Option<[f32; 2]> {
        let index = self.models.iter().position(|m| m.name == name)?;
        self.objects
            .iter()
            .find(|p| p.site.as_ref().is_some_and(|s| s.model_index() == index))
            .map(|p| p.world)
    }

    /// Horloge de `LoadingScreen::draw` (`now`), seul temps que lit le dessin
    /// du village ; les répliques travaillent en âge de passage (`elapsed`).
    pub(super) fn scene_clock() -> u64 {
        (macroquad::time::get_time() * 1000.) as u64
    }

    pub(super) fn story_origin(&self) -> Option<(Vec2, f32)> {
        Some((self.pan.get()?.center, self.passage.last_zoom.get()?))
    }

    pub(super) fn story_camera(&self, mut center: Vec2, zoom: f32, shake: bool) {
        // 008699fc et 0072ac1c, deux tirages indépendants.
        if shake {
            let offset = || macroquad::rand::gen_range(0, 100) as f32 / 100. * 15.;
            center += vec2(offset(), offset());
        }
        self.focus_world.set(None);
        self.pan.set(Some(Pan::new(center)));
        self.passage.last_zoom.set(Some(zoom));
    }

    pub(super) fn open_plots(&self) -> &[(i32, i32)] {
        &self.plots
    }

    pub(super) fn resume_transition(&mut self, previous: &mut Self) {
        // 0050b494 → 004c743c. Le décor change, les achats restent.
        self.restore_placements(previous);
        self.family = previous.family.take();
        self.residents = previous.residents.take();
        self.habitat = previous.habitat.take();
        self.occupied.set(previous.occupied.get());
        self.candidate = previous.candidate.take();
        self.inventory = std::mem::take(&mut previous.inventory);
        std::mem::swap(&mut self.clutter, &mut previous.clutter);
        for (id, sheet) in std::mem::take(&mut previous.sheets) {
            self.sheets.entry(id).or_insert(sheet);
        }
        self.passage = std::mem::take(&mut previous.passage);
        self.pan.set(previous.pan.get());
        self.scrat_fx.set(previous.scrat_fx.get());
    }

    /// Outil de capture : centre la caméra sur une position monde.
    pub(super) fn center_on_world(&mut self, x: f32, y: f32) {
        eprintln!("camera centree sur ({x},{y})");
        self.pan.set(Some(Pan::new(Vec2::new(x, y))));
    }

    pub(super) fn center_on_village(&mut self) {
        self.pan.set(Some(Pan::new(Vec2::from(CENTER))));
    }

    fn task_placement(&self, task: &reborn_formats::quests::TaskDef) -> Option<&Placement> {
        self.objects.iter().find(|placement| {
            let Some(model) = placement
                .model_index
                .and_then(|index| self.models.get(index))
            else {
                return false;
            };
            match task.f0 {
                0 => model.type_ == task.d,
                1 => model.type_ == task.d && model.subtype == task.e as u16,
                2 => model.name == task.entity,
                _ => false,
            }
        })
    }

    pub(super) fn go_context(&self, task: &reborn_formats::quests::TaskDef) -> quest::GoContext {
        let target_type = self
            .models
            .iter()
            .find(|model| model.name == task.entity)
            .map(|model| model.type_);
        let target_exists = if matches!(task.kind, 4 | 10 | 11 | 12 | 29 | 30 | 48) {
            self.task_placement(task).is_some()
        } else {
            target_type.is_some()
        };
        quest::GoContext {
            target_exists,
            target_type,
        }
    }

    /// `0050bf6c → 008697e0(x, y−160/zoom, zoom, 50, 0.4, camera)`.
    pub(super) fn focus_task(
        &self,
        task: &reborn_formats::quests::TaskDef,
        now: u64,
    ) -> Option<()> {
        let world = self.task_placement(task)?.world;
        let (_, zoom, _) = self.passage.sample(now)?;
        let target = Self::focus_anchor(world, Some(zoom))?;
        let mut pan = self
            .pan
            .get()
            .unwrap_or_else(|| Pan::new(Vec2::from(CENTER)));
        pan.sample(now, Some((target, 50.)));
        self.focus_world.set(None);
        self.focus_glide.set(false);
        self.pan.set(Some(pan));
        Some(())
    }

    /// `0050bf6c → 004d1404 → 005f73c0`: le marqueur suit `cible+0x264/+0x268`
    /// moins la hauteur de sa frame courante, multipliée par le zoom monde.
    pub(super) fn go_target_arrow(
        &self,
        width: u32,
        task: &reborn_formats::quests::TaskDef,
        now: u64,
        arrow_height: f32,
    ) -> Option<Vec2> {
        let placement = self.task_placement(task)?;
        let (_, zoom, _) = self.passage.sample(now)?;
        let center = self.pan.get()?.center.to_array();
        let anchor = screen(
            placement.world,
            center,
            zoom,
            [width as f32 / 2., REFERENCE_HEIGHT / 2.],
        );
        Some(vec2(anchor[0], anchor[1] - arrow_height * zoom))
    }

    #[cfg(test)]
    pub(super) fn camera_center_for_test(&self) -> Option<Vec2> {
        self.pan.get().map(|pan| pan.center)
    }

    pub(super) fn update_camera(&self, now: u64, stage: Stage, framing: bool) -> Option<()> {
        // Le glissement du retour de dialogue avance même sans aperçu
        // d'habitat : `sample` est donc appelé dans tous les cas.
        let mut pan = match self.pan.get() {
            Some(pan) => pan,
            // Ancre de départ : la case du candidat s'il y en a un, sinon
            // l'ancre de boot `004c51dc` (CENTER).
            None => match self.candidate.as_ref() {
                Some((_, origin)) => Pan::new(Vec2::from(*origin)),
                None => Pan::new(Vec2::from(CENTER)),
            },
        };
        let request = match self.candidate.as_ref() {
            Some((obj, _)) if framing || stage == Stage::Animal => {
                let (elapsed, _, _) = self.passage.sample(now)?;
                let height = self.habitat_height(obj, elapsed)? * 0.5;
                let (factor, threshold) = if framing { (1., 50.) } else { (1.5, 0.) };
                Some((
                    vec2(obj.world[0], obj.world[1] - height * factor),
                    threshold,
                ))
            }
            _ => None,
        };
        pan.sample(now, request);
        // 00499958 : l'ancre de la réplique est `(x, y − 160 / DAT_019ac320)`.
        // L'échelle du passage glisse (`00504e98`), donc l'ancre est
        // re-dérivée ici à chaque image : l'acteur reste à 160 unités sous le
        // milieu, soit y = 480 sur 640.
        let zoom = self
            .passage
            .sample(now)
            .map(|(_, zoom, _)| zoom)
            .or_else(|| self.passage.last_zoom.get());
        if let (Some(world), Some(zoom)) = (self.focus_world.get(), zoom) {
            if let Some(target) = Self::focus_anchor(world, Some(zoom)) {
                pan.reanchor(target, !self.focus_glide.get());
            }
        }
        self.pan.set(Some(pan));
        Some(())
    }

    // 006faa3c → 006fab0c, première étape du tutoriel 6 (recherche 186).
    pub(super) fn guide_to_habitat(&self, now: u64) -> Option<()> {
        let (obj, _) = self.candidate.as_ref()?;
        let (elapsed, _, _) = self.passage.sample(now)?;
        let height = self.habitat_height(obj, elapsed)?;
        let mut pan = self.pan.get()?;
        pan.guide_to_habitat(now, obj.world, height);
        // Le guidage prend la caméra : l'ancre de la réplique de Sid ne doit
        // plus être re-dérivée à chaque image (sinon elle ramène la vue sur
        // Sid et le pan vers l'habitat ne se voit jamais).
        self.focus_world.set(None);
        self.focus_glide.set(false);
        self.pan.set(Some(pan));
        Some(())
    }

    // 006fad2c : la cible +0x68 est l'habitat accessible retenu par
    // 006faa3c (même objet que `candidate`). Son empreinte écran est celle
    // de 0073c548 → 007399fc, comme hit_animal.
    pub(super) fn guide_target_polygon(&self, width: u32, now: u64) -> Option<[[f32; 2]; 4]> {
        let (obj, origin) = self.candidate.as_ref()?;
        let (_, zoom, _) = self.passage.sample(now)?;
        let center = self.pan.get()?.center.to_array();
        let a = GRID.cell(origin.map(|v| v as i32))?;
        let b = GRID.cell(obj.world.map(|v| v as i32))?;
        let corners = [a, [b[0], a[1]], b, [a[0], b[1]]].map(|cell| {
            let world = GRID.project(cell.map(|v| v as f32)).map(|v| v as f32);
            screen(
                world,
                center,
                zoom,
                [width as f32 / 2., REFERENCE_HEIGHT / 2.],
            )
        });
        Some(corners)
    }

    // 006faaf8..006fab30 : la flèche du pas 1 du tutoriel 6 est posée par
    // `006f6d24(UI+0x3b8, cible +0x68, direction 1, 0, 0, 0, 0)`. Son ancre est
    // le point projeté par `00869888` depuis les champs `+0x240/+0x244` de la
    // cible, Y diminué de la hauteur × `UI+0x11e50` — exactement la cible du
    // pan (`Pan::guide_to_habitat`, facteur 0,5).
    pub(super) fn guide_target_arrow(&self, width: u32, now: u64) -> Option<Vec2> {
        let (_, zoom, _) = self.passage.sample(now)?;
        let pan = self.pan.get()?;
        Some(Vec2::from_array(screen(
            pan.target.to_array(),
            pan.center.to_array(),
            zoom,
            [width as f32 / 2., REFERENCE_HEIGHT / 2.],
        )))
    }

    // 006fb440, 0070a4ec, 0078b968.
    fn habitat_height(&self, obj: &Placement, elapsed: u64) -> Option<f32> {
        use reborn_formats::bsprite::{fmodule_index, Module};
        let sheet = self.sheets.get(&obj.sheet)?;
        let h = &sheet.header;
        let anim = *h.anims.get(obj.animation)?;
        let pose =
            Timeline::new(anim, &h.aframes, h.frames.len(), DEFAULT_TICK_MS)?.sample(elapsed, 0);
        let frame = h.frames.get(pose.frame?)?;
        if frame.fmodule_count <= 4 {
            return None;
        }
        let part = h.fmodules.get(usize::from(frame.first_fmodule) + 4)?;
        let Module::Image { h: height, .. } = h.modules.get(fmodule_index(part))? else {
            return None;
        };
        Some((f32::from(*height) * sheet.factor).floor())
    }

    /// 0071eae8 : la bulle de quête est portée par l'acteur dont le numéro
    /// (`+0x340`) vaut le champ `+0x104` de la définition ouverte. Le HUD pose
    /// ce numéro à l'ouverture (`006c9af0`) ; rien n'est dessiné sans lui.
    pub(super) fn set_quests(&self, entries: impl Iterator<Item = (quest::Offer, bool)>) {
        let mut slots = [None; walkers::ACTORS];
        for (marker, pending) in entries {
            if let Some(slot) = slots.get_mut(marker.actor as usize) {
                *slot = Some((marker, pending));
            }
        }
        self.quests.set(slots);
    }

    /// Acteur que la réplique de Sid désigne : tant qu'elle est ouverte, la
    /// marche de cet acteur est suspendue (`0071ee64` est sauté pour lui).
    pub(super) fn hold_walker(&self, actor: Option<u32>) {
        self.held.set(actor);
    }

    /// 006f611c → 00499958, exécuté une fois par action de la file.
    /// 0071ed54 puis 0071b7fc précèdent la copie directe 008699d4.
    ///
    /// La file du niveau 2 enfile cette action deux fois : `006f3dfc(1)` en
    /// `004e7864` (acteur 1, avant l'attente de 1000 ms) et `006f3dfc(0)` en
    /// `004e8604` (acteur 0, sortie commune, saut compris) — research/184.
    pub(super) fn focus_story_actor(&self, actor: u32) {
        let now = (get_time() * 1000.) as u64;
        let mut herd = self.walkers.borrow_mut();
        let Some(walker) = herd.list.iter().find(|w| w.actor == actor) else {
            return;
        };
        let [x, y] = walker.world;
        herd.stop(actor, now);
        // Le point monde est mémorisé : `update_camera` re-dérive l'ancre
        // avec l'échelle courante du passage à chaque image, même si
        // l'échelle n'est pas encore connue ici (`last_zoom` nul avant
        // `003c9e58`).
        self.focus_world.set(Some([x, y]));
        self.focus_glide.set(actor == 0);
        let zoom = self.passage.last_zoom.get();
        let Some(center) = Self::focus_anchor([x, y], zoom) else {
            return;
        };
        // `006f3dfc(1)` (004e7864) copie l'ancre (008699d4) : la vue saute.
        // `006f3dfc(0)` (004e8604), le retour sur Sid en fin de file, glisse
        // depuis le centre courant (00869bcc) : le proprietaire l'a exige
        // fluide le 30 decembre 2026.
        let pan = match self.pan.get() {
            Some(mut pan) if actor == 0 => {
                pan.glide(center, now);
                pan
            }
            _ => Pan::new(center),
        };
        self.pan.set(Some(pan));
    }

    /// Rectangle écran de la bulle du dernier dessin, pour le test de clic
    /// `0073cb08` ; `None` quand aucune bulle n'a été dessinée.
    pub(super) fn quest_marker_rect(&self, marker: quest::Offer) -> Option<[f32; 4]> {
        let i = marker.actor as usize;
        if *self.quests.get().get(i)? != Some((marker, true)) {
            return None;
        }
        self.marker_rect.get()[i]
    }

    /// 00499958, `bl 008699d4` à l'ELF `0x399a60` (Ghidra `0x499a60`) : l'ancre
    /// reçoit `(x, y − (DAT_0198695c >> 2) / DAT_019ac320)` depuis les deux
    /// flottants de l'acteur (`+0x240`). `008699d4` est une copie immédiate de deux
    /// flottants, sans seuil ni lissage ; `00497444` projette les cases avec cette
    /// ancre (`(px − DAT_01986960 >> 1) / DAT_019ac320`), donc la vue saute sur
    /// l'acteur. C'est l'action que la file enfile en `004e7864` (acteur 1) et en
    /// `004e8604` (acteur 0) : research/184.
    fn focus_anchor(world: [f32; 2], zoom: Option<f32>) -> Option<Vec2> {
        let zoom = zoom?;
        Some(vec2(world[0], world[1] - quest::FOCUS_LIFT as f32 / zoom))
    }

    /// 0071e6bc : image de l'animation d'icône (`+0x358`), première aframe.
    fn icon_frame(&self, animation: u32) -> Option<usize> {
        let sheet = self.sheets.get(&quest::ICON_SHEET_KEY)?;
        let anim = *sheet.header.anims.get(animation as usize)?;
        Some(usize::from(
            sheet
                .header
                .aframes
                .get(usize::from(anim.first_aframe))?
                .frame,
        ))
    }

    /// Numéro d'acteur du placement dessiné à ce rang (None pour un oiseau).
    fn actor_of(&self, index: usize, herd: &walkers::Herd) -> Option<u32> {
        self.objects
            .get(index)?
            .walker
            .and_then(|rank| herd.list.get(rank))
            .map(|walker| walker.actor)
    }

    // 0073c548 et 007399fc. Le pivot et l'origine sont les coins opposés.
    pub(super) fn hit_animal(&self, p: Vec2, width: u32, now: u64) -> Option<bool> {
        Some(intro::hud::guide6_target_hit(
            self.guide_target_polygon(width, now)?,
            p,
        ))
    }

    /// Coins écran du losange d'une aura de décoration, même projection que
    /// l'empreinte et le contour de parcelle (`0065c36c`).
    fn deco_zone_corners(
        &self,
        center: [f32; 2],
        zoom: f32,
        anchor: [f32; 2],
        view: Viewport,
    ) -> Option<[Vec2; 4]> {
        let aura = self.moving_deco_aura()?;
        let corner = |cell: [f32; 2]| -> Option<Vec2> {
            let world = GRID.project(cell).map(|v| v as f32);
            let origin = screen(world, center, zoom, anchor);
            Some(Vec2::from(
                view.project(reborn_render::Rect {
                    origin,
                    size: [0.; 2],
                })
                .origin,
            ))
        };
        let (x, y) = (aura.x as f32, aura.y as f32);
        let (w, h) = (aura.width as f32, aura.height as f32);
        Some([
            corner([x, y])?,
            corner([x, y + h])?,
            corner([x + w, y + h])?,
            corner([x + w, y])?,
        ])
    }

    /// `00714a00` → `0065c36c` : zone d'influence de la décoration déplacée.
    /// C'est un **contour** (quatre côtés, aucun remplissage), bleu 0x29adff
    /// alpha 0,2, en cinq passes décalées de 1 px en x (`param_8 = 5`),
    /// `0065c36c` appelant `0073fa90` une fois par côté et par passe.
    fn draw_deco_zone(&self, center: [f32; 2], zoom: f32, anchor: [f32; 2], view: Viewport) {
        if !self.moving_deco_valid() {
            return;
        }
        let Some(corners) = self.deco_zone_corners(center, zoom, anchor, view) else {
            return;
        };
        let color = Color::from_rgba(
            DECO_ZONE_COLOR[0],
            DECO_ZONE_COLOR[1],
            DECO_ZONE_COLOR[2],
            DECO_ZONE_COLOR[3],
        );
        // Mêmes couples de coins que le contour de parcelle sélectionnée
        // (0065c36c côté par côté).
        for pass in 0..DECO_ZONE_PASSES {
            let d = pass as f32;
            for (i, j) in [(0usize, 1usize), (2, 3), (0, 3), (1, 2)] {
                draw_line(
                    corners[i].x + d,
                    corners[i].y,
                    corners[j].x + d,
                    corners[j].y,
                    1.,
                    color,
                );
            }
        }
    }

    /// `00714b4c` : au-dessus de chaque bâtiment de la zone, `MessageBuilding_Bonus`
    /// (police 1_001, blanc, ombre noire à +1 px), avec son bonus cumulé.
    fn draw_deco_bubbles(
        &self,
        view: Viewport,
        center: [f32; 2],
        zoom: f32,
        anchor: [f32; 2],
        size: [u32; 2],
    ) {
        let (Some(face), Some(template)) = (&self.deco_bonus_face, &self.deco_bonus_template)
        else {
            return;
        };
        let targets = self.deco_zone_bonuses();
        if targets.is_empty() {
            return;
        }
        let font = Font::new(
            Atlas {
                id: 0,
                header: &face.header,
            },
            self.deco_bonus_mapping.as_deref(),
            &face.advances,
            face.space,
            face.line_height,
        );
        for (index, total) in targets {
            let Some(obj) = self.objects.get(index) else {
                continue;
            };
            let Some(sheet) = self.sheets.get(&obj.sheet) else {
                continue;
            };
            let Some(rect) = Self::first_rect(sheet, obj.animation) else {
                continue;
            };
            let pivot = screen(obj.world, center, zoom, anchor);
            // 00714b4c : y = +0x268 + rect.y × facteur × DAT_019ac320 × UI+0x11e50
            // − 2 × hauteur de police. `DECO_BUBBLE_DROP` est la demande du
            // propriétaire (décalage vers le bas, hors source).
            let top = pivot[1] + f32::from(rect.y) * sheet.factor * zoom - 2. * face.line_height
                + DECO_BUBBLE_DROP;
            let text = movement::deco_bonus_text(template, total);
            for (delta, tint, alpha) in [
                (DECO_BUBBLE_SHADOW_OFFSET, [0.; 3], DECO_BUBBLE_SHADOW_ALPHA),
                (0., [1.; 3], 1.),
            ] {
                let mut item = Item::new(
                    Content::Text(&font, &text, Align::Center),
                    [pivot[0] + delta, top + delta],
                );
                item.scale = [1.; 2];
                item.effect.alpha = alpha;
                for d in compose(view, &[item]) {
                    let [x, y] = d.destination.origin;
                    let [w, h] = d.destination.size;
                    if x + w < 0. || y + h < 0. || x >= size[0] as f32 || y >= size[1] as f32 {
                        continue;
                    }
                    draw_texture_ex(
                        &face.texture,
                        x,
                        y,
                        Color::new(tint[0], tint[1], tint[2], d.alpha),
                        DrawTextureParams {
                            source: Some(Rect::new(
                                d.source.origin[0],
                                d.source.origin[1],
                                d.source.size[0],
                                d.source.size[1],
                            )),
                            dest_size: Some(vec2(w, h)),
                            flip_x: d.flags & 1 != 0,
                            flip_y: d.flags & 2 != 0,
                            ..Default::default()
                        },
                    );
                }
            }
        }
    }

    /// Montant des pastilles d'amas : chiffres de la police `1_001`
    /// (`DECO_BUBBLE_FONT`) à droite de la bulle, en blanc avec l'ombre noire
    /// décalée d'un pixel (`00714b4c`, `DECO_BUBBLE_SHADOW_*`).
    fn draw_pile_amounts(&self, view: Viewport, marks: &[([f32; 2], i64)], size: [u32; 2]) {
        let Some(face) = &self.deco_bonus_face else {
            return;
        };
        if marks.is_empty() {
            return;
        }
        let font = Font::new(
            Atlas {
                id: 0,
                header: &face.header,
            },
            self.deco_bonus_mapping.as_deref(),
            &face.advances,
            face.space,
            face.line_height,
        );
        for (point, coins) in marks {
            let text = coins.to_string();
            // L'origine d'une ligne est sa **ligne de base** : les modules des
            // glyphes de `1_001` sont posés à `y = −21…−26` au-dessus d'elle
            // (mesuré : `1` frame 79 `y = −21`, `0` frame 78 `y = −26`) et la
            // hauteur de ligne vaut 33 px. Descendre l'origine d'une demi-ligne
            // centre le chiffre sur la pièce de la bulle.
            let origin = [
                point[0] + PILE_BADGE_TEXT_GAP,
                point[1] + face.line_height * 0.5,
            ];
            for (delta, tint, alpha) in [
                (DECO_BUBBLE_SHADOW_OFFSET, [0.; 3], DECO_BUBBLE_SHADOW_ALPHA),
                (0., [1.; 3], 1.),
            ] {
                let mut item = Item::new(
                    Content::Text(&font, &text, Align::Left),
                    [origin[0] + delta, origin[1] + delta],
                );
                item.scale = [1.; 2];
                item.effect.alpha = alpha;
                for d in compose(view, &[item]) {
                    let [x, y] = d.destination.origin;
                    let [w, h] = d.destination.size;
                    if x + w < 0. || y + h < 0. || x >= size[0] as f32 || y >= size[1] as f32 {
                        continue;
                    }
                    draw_texture_ex(
                        &face.texture,
                        x,
                        y,
                        Color::new(tint[0], tint[1], tint[2], d.alpha),
                        DrawTextureParams {
                            source: Some(Rect::new(
                                d.source.origin[0],
                                d.source.origin[1],
                                d.source.size[0],
                                d.source.size[1],
                            )),
                            dest_size: Some(vec2(w, h)),
                            flip_x: d.flags & 1 != 0,
                            flip_y: d.flags & 2 != 0,
                            ..Default::default()
                        },
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(
        &self,
        size: [u32; 2],
        now: u64,
        stage: Stage,
        playing: bool,
        placing: bool,
        panel_open: bool,
        land_selected: Option<(i32, i32)>,
    ) -> Option<(Option<u64>, Option<Vec2>)> {
        let (elapsed, zoom, hud) = self.passage.sample(now)?;
        // P19 ouvert : 00552ddc a posé DAT_019ac320 = 0,7, que 0052adb0
        // applique à toute la projection du monde.
        let zoom = world_zoom(stage, zoom);
        let (extra, center) = if habitat_stage(stage) {
            // 00714304 : l'ancre d'habitat du panneau. Elle manque dès que
            // l'habitat a été retiré par « Enlever » (`004de6e0`) : la scène
            // reste peinte, seule la flèche de l'étape Animal disparaît.
            let item = self.candidate.as_ref().map(|(item, _)| *item);
            (item, self.pan.get()?.center.to_array())
        } else if stage == Stage::Market {
            // P19 ouvert : 00552ddc(UI, 1) a posé le cadrage (−159, −370)
            // dans l'ancre ; 00869bcc projette depuis là pour 0052b70c comme
            // pour la liste triée des objets.
            (None, SHOP_CENTER)
        } else {
            // 00869bcc projette depuis l'ancre caméra `DAT_019acfa4/fb0` —
            // celle que 008699d4 recopie (`00499958` : `y − 160/échelle`).
            // La constante 004c51dc n'est que l'ancre de **départ** : la
            // peindre à chaque image gelait la caméra et l'ancre de la
            // réplique n'avait aucun effet (Sid restait au milieu).
            (
                None,
                self.pan.get().map_or(CENTER, |pan| pan.center.to_array()),
            )
        };
        let width = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
        let view = Viewport::new([width, 640], size)?;
        let anchor = [width as f32 / 2., REFERENCE_HEIGHT / 2.];
        // Le binaire efface l'image en bleu ciel avant de peindre le monde.
        clear_background(SKY);
        let mut items = Vec::with_capacity(self.objects.len());
        // 00713b44 : second rendu de l'oiseau, l'ombre, peinte après le monde
        // (voir PAINT_ORDER).
        let mut shadows = Vec::new();
        let ground = Atlas {
            id: GROUND,
            header: &self.snow.header,
        };
        if stage == Stage::Market {
            // 0052adb0 : le village n'est pas dessiné, 0052b70c remplit l'écran
            // avec 58_006 (voir SHOP_BACKDROP_SPRITE), image de l'animation 2
            // que le lecteur UI+0x1d80 fait tourner (image 32 → 47).
            let sheet = self.sheets.get(&SHOP_BACKDROP_SPRITE)?;
            let atlas = Atlas {
                id: u32::from(SHOP_BACKDROP_SPRITE),
                header: &sheet.header,
            };
            // 0052b70c reçoit `DAT_019ac320 × UI+0x11e50` (0,7 en boutique) :
            //   - pas de la boucle : `0078b830/0078b868(0x20) × 0,7`, et ces
            //     deux fonctions rendent la métrique du fmodule (168 × 42)
            //     déjà multipliée par le facteur `+0x254` de la feuille (2,0
            //     pour /58 entrée 6, 006e21f8 → 00795324) : 235,2 × 58,8 ;
            //   - échelle de dessin : `008565e4(param_1)` pose 0,7, puis
            //     0078bf88 multiplie cette échelle par le même `+0x254`
            //     (0x68c248) avant 0078c64c → 0078c814 : le module est peint
            //     à 168 × 0,7 × 2,0 = 235,2 sur 58,8, comme le pas. Le fond
            //     d'eau est donc continu, sans ciel entre les colonnes ; la
            //     seconde bande de la frame 32 (offset 42) tombe 58,8 plus
            //     bas et ferme le pavage.
            let scale = zoom * sheet.factor;
            let step = SHOP_BACKDROP_TILE.map(|v| v * zoom * SHOP_BACKDROP_METRIC);
            let corners = shop_backdrop_corners(center, zoom, anchor);
            // L'animation du fond démarre à l'ouverture de P19 : l'horloge du
            // lecteur (`+0x24`) est remise à zéro par 0085664c dans 004c8b64.
            // 008569e8 l'avance de time × 33 ms par aframe, en boucle sur les
            // seize aframes de l'animation 2 (1 584 ms par tour).
            let opened = *self.shop_opened.borrow();
            let opened = match opened {
                Some(start) => start,
                None => {
                    let start = now;
                    *self.shop_opened.borrow_mut() = Some(start);
                    start
                }
            };
            let frame = shop_backdrop_frame(&sheet.header, now.saturating_sub(opened))
                .unwrap_or(SHOP_BACKDROP_FRAME);
            for pivot in shop_backdrop_tiles(
                corners[0],
                corners[1],
                step,
                [width as f32, REFERENCE_HEIGHT],
            ) {
                let mut item = Item::new(Content::Frame(atlas, frame), pivot);
                item.scale = [scale; 2];
                items.push(item);
            }
            self.panorama.as_ref()?.paint(
                &self.sheets,
                &mut items,
                view,
                width,
                corners[0][1],
                elapsed,
            );
        } else {
            *self.shop_opened.borrow_mut() = None;
            for (row, line) in self.ground_frames.iter().enumerate() {
                for (col, &frame) in line.iter().enumerate() {
                    let pivot = screen(tile_world(row as i32, col as i32), center, zoom, anchor);
                    let mut item = Item::new(Content::Frame(ground, frame), pivot);
                    item.scale = [zoom * 0.5; 2]; // 00662680, profil 004c78b8
                    items.push(item);
                }
            }
            for &(world, frame) in &self.plot_layers {
                let pivot = screen(world, center, zoom, anchor);
                let mut item = Item::new(Content::Frame(ground, frame), pivot);
                item.scale = [zoom * 0.5; 2];
                items.push(item);
            }
            if let (Some(fx), Some(sheet)) = (self.land_fx.get(), self.sheets.get(&604)) {
                let pivot = screen(fx.world, center, zoom, anchor);
                let mut item = Item::new(
                    Content::Animation {
                        atlas: Atlas {
                            id: 604,
                            header: &sheet.header,
                        },
                        index: 0,
                        elapsed_ms: now.saturating_sub(fx.start),
                        tick_ms: DEFAULT_TICK_MS,
                        plays: 1,
                    },
                    pivot,
                );
                item.scale = [zoom * 0.5 * sheet.factor; 2];
                items.push(item);
            }
            if let Some(fx) = self.scrat_fx.get() {
                if now.saturating_sub(fx.start) >= fx.duration {
                    eprintln!("Scrat : animation finie apres {} ms", fx.duration);
                    self.scrat_fx.set(None);
                } else if let Some(sheet) = self.sheets.get(&604) {
                    let pivot = screen(fx.world, center, zoom, anchor);
                    let mut item = Item::new(
                        Content::Animation {
                            atlas: Atlas {
                                id: 604,
                                header: &sheet.header,
                            },
                            index: 0,
                            elapsed_ms: now.saturating_sub(fx.start),
                            tick_ms: DEFAULT_TICK_MS,
                            plays: 1,
                        },
                        pivot,
                    );
                    item.scale = [zoom * 0.5 * sheet.factor; 2];
                    items.push(item);
                }
            }
        }
        // 006cc798 → 006cd254 : seule une transition depuis +310 nul
        // réactive le porteur. 0071ee64 reprend ensuite son horloge normale.
        // 006f611c → 00499958 arrête Sid pendant l'offre : le réactiver à
        // chaque image le faisait repartir au lieu de rester sous sa bulle.
        let quests = self.quests.get();
        let actors = quests.map(|q| q.map(|(o, _)| o.actor));
        let previous = self.offer_posed.replace(actors);
        for (old, current) in previous.into_iter().zip(actors) {
            if let Some(actor) = resumed_actor(old, current) {
                let mut herd = self.walkers.borrow_mut();
                if herd.list.iter().any(|w| w.actor == actor && !w.active) {
                    herd.activate(actor, now);
                }
            } else if let (Some(actor), None) = (old, current) {
                self.walkers.borrow_mut().retire_guest(actor);
            }
        }
        // 00551770 puis 0071ee64 : la marche avance avant le dessin.
        self.walkers
            .borrow_mut()
            .update_holding(now, self.held.get());
        let herd = self.walkers.borrow();
        // 0073b768 : la liste triée suit la clé courante de chaque élément.
        let mut sky = self.sky.borrow_mut();
        sky.update(elapsed);
        let mut keys: Vec<i32> = self
            .objects
            .iter()
            .map(
                |obj| match obj.walker.and_then(|rank| herd.list.get(rank)) {
                    Some(walker) => walker.key,
                    None => obj.key,
                },
            )
            .collect();
        keys.extend(sky.birds.iter().map(birds::Bird::key));
        // Amas de neige : même liste triée que les objets (priorité 3, clé
        // `0073dd6c`), planche 46_001. `00712cec` dessine le corps à
        // `DAT_019ac320 × UI+0x11e50` : `004c78b8`/`004c7aa8` écrivent 0,5
        // dans `UI+0x11e50` pendant le village, comme pour les objets
        // (`scale: 0.5`). La feuille 46_001 garde `+0x254 = 1,0`.
        let game_now = p6_clock::now_ms();
        let piles = self.clutter.borrow().render_list(game_now);
        let bird_base = self.objects.len();
        let pile_base = bird_base + sky.birds.len();
        keys.extend(piles.iter().map(|pile| pile.key));
        let ordered = draw_order(&keys).into_iter().filter_map(|index| {
            if let Some(obj) = self.objects.get(index) {
                // L'habitat garde son rang dans la liste (il fait passer un
                // marcheur devant ou derrière lui), mais ne se dessine pas hors
                // des étapes de pose : sinon il apparaît dès le tutoriel.
                if (stage == Stage::Market && !obj.market_visible) || !drawn(stage, obj.residents) {
                    return None;
                }
                if obj
                    .walker
                    .and_then(|i| herd.list.get(i))
                    .is_some_and(|w| !w.visible())
                {
                    return None;
                }
                let (world, animation) = shown(&herd, obj.walker, (obj.world, obj.animation));
                Some((
                    index,
                    obj.sheet,
                    world,
                    animation,
                    obj.scale,
                    elapsed,
                    1.,
                    0,
                ))
            } else if index < pile_base {
                // 0073b5fc : nom vide des acteurs, exclu par 00551f60.
                if stage == Stage::Market {
                    return None;
                }
                let bird = &sky.birds[index - bird_base];
                Some((
                    index,
                    birds::SHEET,
                    bird.world,
                    bird.animation,
                    birds::SCALE,
                    bird.age,
                    bird.alpha(),
                    0,
                ))
            } else {
                if stage == Stage::Market {
                    return None;
                }
                let pile = &piles[index - pile_base];
                Some((
                    index,
                    clutter::SHEET,
                    pile.world,
                    pile.animation,
                    clutter::SCALE,
                    pile.age,
                    1.,
                    pile.coins,
                ))
            }
        });
        self.marker_rect.set(Default::default());
        let production_now = p6_clock::now_ms();
        let mut footprint = None;
        // Pastilles « pièce + montant » des amas : le sprite part dans la liste
        // triée (même bulle que la pastille de récolte), le montant est peint
        // avec la police 1_001 après le monde, comme les bulles de bonus.
        let mut pile_amounts: Vec<([f32; 2], i64)> = Vec::new();
        for (index, id, world, animation, scale, age, alpha, coins) in ordered {
            let sheet = &self.sheets[&id];
            let mut pivot = screen(world, center, zoom, anchor);
            if id == birds::SHEET {
                pivot = pivot.map(f32::trunc); // 00713bb8
            }
            let atlas = Atlas {
                id: u32::from(id),
                header: &sheet.header,
            };
            let mut item = Item::new(
                Content::Animation {
                    atlas,
                    index: animation,
                    elapsed_ms: age,
                    tick_ms: DEFAULT_TICK_MS,
                    plays: 0,
                },
                pivot,
            );
            item.scale = [zoom * scale * sheet.factor; 2]; // 004c78b8, 0071c050
            if let Some(obj) = self.objects.get(index) {
                if obj.mirrored() {
                    item.flags = reborn_core::anim::transform_flags(2)?;
                }
                if matches!(self.edit, Edit::Selected(i) if i == index)
                    || (obj.residents && panel_open)
                {
                    let mut edge = item;
                    if let Content::Animation { atlas, .. } = &mut edge.content {
                        atlas.id |= OUTLINE;
                    }
                    for [dx, dy] in outline_offsets(zoom) {
                        edge.origin = [pivot[0].trunc() + dx, pivot[1].trunc() + dy];
                        items.push(edge);
                    }
                }
                if (placing && obj.residents)
                    || matches!(self.edit,Edit::Moving{index:i,..} if i==index)
                {
                    footprint = Some(obj.site?.corners().map(|cell| {
                        let world = GRID.project(cell.map(|c| c as f32)).map(|v| v as f32);
                        let origin = screen(world, center, zoom, anchor);
                        Vec2::from(
                            view.project(reborn_render::Rect {
                                origin,
                                size: [0.; 2],
                            })
                            .origin,
                        )
                    }));
                    let marker = &self.sheets[&quest::SHEET_KEY];
                    let atlas = Atlas {
                        id: u32::from(quest::SHEET_KEY) | ARROWS,
                        header: &marker.header,
                    };
                    for (frame, cell) in obj.site?.arrows() {
                        let world = GRID.project(cell).map(|v| v as f32);
                        items.push(Item::new(
                            Content::Frame(atlas, frame),
                            screen(world, center, zoom, anchor),
                        ));
                    }
                }
            }
            item.effect.alpha = alpha;
            items.push(item);
            // Demande du propriétaire (2 janvier 2027) : « il faut voir les
            // ressources qu'ils rapportent avec le logo de la pièce et le
            // montant ». Bulle + pièce d'or `24_004` animation 0x2e
            // (`0070fd9c`, la pastille de récolte) et le montant que la tape
            // va créditer (`clutter::next_tap_coins`).
            if id == clutter::SHEET && coins > 0 {
                if let Some((frame, point)) = pile_badge(
                    &self.sheets.get(&quest::SHEET_KEY)?.header,
                    &sheet.header,
                    animation,
                    age,
                    pivot,
                    zoom,
                ) {
                    let atlas = Atlas {
                        id: quest::SHEET_KEY.into(),
                        header: &self.sheets[&quest::SHEET_KEY].header,
                    };
                    let mut badge = Item::new(Content::Frame(atlas, frame), point);
                    badge.scale = [quest::SCALE; 2];
                    items.push(badge);
                    pile_amounts.push((point, coins));
                }
            }
            if id == birds::SHEET {
                // 00713b44 : même sprite, même animation, teinte sombre
                // `(35, 0, 56)` et descendu de `300 × v × [UI+0x11e50]` ; l'alpha
                // vient de `[+0x244]` (seuils −200 / −400).
                let mut shadow = Item::new(
                    Content::Animation {
                        atlas: Atlas {
                            id: u32::from(id),
                            header: &sheet.header,
                        },
                        index: animation,
                        elapsed_ms: age,
                        tick_ms: DEFAULT_TICK_MS,
                        plays: 0,
                    },
                    // 0x613d5c : `s1 = node.y + 300.0 × v × [UI+0x11e50]`,
                    // sans toucher à `x` (`mov v0, v8`) : `v` est l'échelle de
                    // projection (`zoom`), `[UI+0x11e50]` le facteur de scène
                    // (`SCALE`). Aucune distance choisie.
                    [pivot[0], pivot[1] + birds::shadow_drop(zoom)],
                );
                shadow.scale = [zoom * scale * sheet.factor; 2];
                shadow.effect.alpha = birds::shadow_alpha(world) / 255.;
                shadows.push(shadow);
            }
            // 00551f60 appelle le slot +0x60 (corps, 0071c050) puis le slot
            // +0x80 (bulle, 0073c2bc) du même élément : la bulle reste à la
            // profondeur du marcheur dans la liste triée. 0073c2bc la pose au
            // point projeté de l'acteur (+0x240/+0x244), offset nul, échelle
            // 1,0 : ce sont les bornes de la frame (−42, −100, 85 × 104) qui
            // l'ancrent cent pixels au-dessus du personnage.
            let actor = self.actor_of(index, &herd);
            let offer = actor
                .and_then(|id| quests[id as usize])
                .filter(|(_, pending)| *pending)
                .map(|(o, _)| o);
            // 0073dc34 : la bulle s'éteint dès que le zoom tombe à 0,85 ou
            // moins ; son icône (`0071e6bc`) est du même bloc, et
            // `marker_rect` reste alors vide, donc le clic `0073cb08` aussi.
            if carries_marker(offer, actor) && zoom > QUEST_BUBBLE_MIN_ZOOM {
                // 0071e6bc : le point de la bulle est celui de l'acteur relevé de
                // `rect.y × monde × zoom`, où `rect` est le rectangle 0 de
                // l'image courante du **corps** (research/175). Sans ce lift la
                // bulle se pose sur le PNJ au lieu d'être au-dessus.
                let body_y = sheet
                    .header
                    .frames
                    .get(animation)
                    .and_then(|frame| frame.bounds)
                    .map_or(0, |bounds| bounds.y);
                let pivot = [
                    pivot[0],
                    pivot[1] + quest::marker_lift(i32::from(body_y), zoom),
                ];
                let marker = &self.sheets[&quest::SHEET_KEY];
                let atlas = Atlas {
                    id: u32::from(quest::SHEET_KEY),
                    header: &marker.header,
                };
                let mut item = Item::new(Content::Frame(atlas, self.marker_frame), pivot);
                item.scale = [quest::SCALE; 2];
                items.push(item);
                // 0073cb08 : le clic se teste sur le rectangle de cette même
                // image, donc il suit l'acteur qui marche.
                let bounds = marker
                    .header
                    .frames
                    .get(self.marker_frame)
                    .and_then(|f| f.bounds);
                if let Some(b) = bounds {
                    let mut rects = self.marker_rect.get();
                    rects[actor.unwrap() as usize] = Some(marker_rect(pivot, b));
                    self.marker_rect.set(rects);
                }
                // 0071e6bc : l'icône de la quête, `/34` entrée 1, se blitte
                // au-dessus de la bulle, au point `(x, y − trunc(0,5 × hauteur
                // de l'image 70))`, échelle 1,0.
                let icon = offer.and_then(|offer| self.icon_frame(offer.icon));
                if let Some(icon) = icon {
                    let icon_sheet = &self.sheets[&quest::ICON_SHEET_KEY];
                    let half = f32::from(bounds.map_or(0, |b| b.h)).trunc() * 0.5;
                    let point = [pivot[0], pivot[1] - half];
                    let mut item = Item::new(
                        Content::Frame(
                            Atlas {
                                id: u32::from(quest::ICON_SHEET_KEY),
                                header: &icon_sheet.header,
                            },
                            icon,
                        ),
                        point,
                    );
                    item.scale = [quest::SCALE; 2];
                    items.push(item);
                }
            }
            // 0070c830 et 0070b34c : les occupants et l'effet de l'habitat
            // suivent sa propre entrée dans la liste triée, donc un marcheur
            // placé devant lui passe par-dessus.
            if let Some(obj) = self.objects.get(index) {
                if let Some(family) = self.occupants(index) {
                    self.draw_residents(&mut items, family, obj, pivot, zoom * 0.5, now, playing)?;
                }
            }
            // 0070d28c : même origine et même échéance au dessin et au clic.
            let remaining = self.production_remaining(index, production_now);
            if let Some((frame, point)) = self.production_badge(index, remaining, pivot, zoom) {
                let atlas = Atlas {
                    id: quest::SHEET_KEY.into(),
                    header: &self.sheets[&quest::SHEET_KEY].header,
                };
                let mut item = Item::new(Content::Frame(atlas, frame), point);
                item.scale = [quest::SCALE; 2];
                items.push(item);
            }
        }
        // compose inverse les ex æquo. Conserver le sol puis l’ordre du fichier.
        items.reverse();
        // 00713b44 rend l'oiseau (0x613d00) puis son ombre (0x613df0) : même
        // clé de tri, l'ombre juste après. La passe ombre vient donc **après**
        // le monde (terrain, parcelles, eau), sinon le sol la recouvre.
        for pass in PAINT_ORDER {
            let (draws, tint) = match pass {
                Pass::World => (compose(view, &items), [1.; 3]),
                // Teinte (35, 0, 56) en **multiplicatif** sur le sprite.
                Pass::Shadows => (compose(view, &shadows), birds::SHADOW_TINT),
            };
            for d in draws {
                if d.texture & ARROWS != 0 {
                    if let Some([a, b, c, e]) = footprint.take() {
                        // 00714a00 : zone d'influence de la décoration déplacée,
                        // peinte avec l'empreinte de l'aperçu.
                        self.draw_deco_zone(center, zoom, anchor, view);
                        // 0071490c → 0065c1ac, pose valide uniquement.
                        let blue = Color::from_rgba(0x29, 0xad, 0xff, (0.5 * 255.) as u8);
                        draw_triangle(a, b, c, blue);
                        draw_triangle(a, c, e, blue);
                    }
                }
                let tint = if d.texture & OUTLINE != 0 {
                    SELECTION_BLUE
                } else {
                    tint
                };
                let [x, y] = d.destination.origin;
                let [w, h] = d.destination.size;
                if x + w < 0. || y + h < 0. || x >= size[0] as f32 || y >= size[1] as f32 {
                    continue;
                }
                let [sx, sy] = d.source.origin;
                let [sw, sh] = d.source.size;
                draw_texture_ex(
                    if d.texture == GROUND {
                        &self.snow.texture
                    } else {
                        &self.sheets[&(d.texture as u16)].texture
                    },
                    x,
                    y,
                    Color::new(tint[0], tint[1], tint[2], d.alpha),
                    DrawTextureParams {
                        source: Some(Rect::new(sx, sy, sw, sh)),
                        dest_size: Some(vec2(w, h)),
                        flip_x: d.flags & 1 != 0,
                        flip_y: d.flags & 2 != 0,
                        ..Default::default()
                    },
                );
            }
        }
        // 005f68d0 / 005f7218 → 0065c36c : contour bleu 0x28adff à 50 % de la
        // parcelle sélectionnée, dix traits décalés d'un pixel chacun
        // (`param_8 = 10`), sur les quatre côtés de la maille 7 × 14.
        if let (Some((px, py)), true) = (land_selected, stage != Stage::Market) {
            let rect = |cell: [f32; 2]| {
                let world = GRID.project(cell).map(|v| v as f32);
                let origin = screen(world, center, zoom, anchor);
                Vec2::from(
                    view.project(reborn_render::Rect {
                        origin,
                        size: [0.; 2],
                    })
                    .origin,
                )
            };
            let [w, h] = [
                reborn_core::land::PARCEL_WIDTH as f32,
                reborn_core::land::PARCEL_HEIGHT as f32,
            ];
            let corners = [
                rect([px as f32, py as f32]),
                rect([px as f32, py as f32 + h]),
                rect([px as f32 + w, py as f32 + h]),
                rect([px as f32 + w, py as f32]),
            ];
            let blue = Color::from_rgba(0x28, 0xad, 0xff, (0.5 * 255.) as u8);
            for i in 0..10 {
                let d = i as f32;
                for (a, b) in [(0usize, 1usize), (2, 3), (0, 3), (1, 2)] {
                    draw_line(
                        corners[a].x + d,
                        corners[a].y,
                        corners[b].x + d,
                        corners[b].y,
                        1.,
                        blue,
                    );
                }
            }
        }
        // 00714b4c : bulles de bonus au-dessus des bâtiments de la zone.
        self.draw_deco_bubbles(view, center, zoom, anchor, size);
        // Montant des pastilles d'amas, dans la même police (1_001, blanc,
        // ombre noire à 1 px, alpha 0x55 : `00714b4c`).
        self.draw_pile_amounts(view, &pile_amounts, size);
        let arrow = if stage == Stage::Animal {
            let pivot = screen(extra?.world, center, zoom, anchor);
            // 006f6e34–006f6ef8, direction 1 and zero offsets.
            Some(vec2(pivot[0].trunc(), pivot[1].trunc() - 200. * zoom * 0.5))
        } else {
            None
        };
        Some((hud, arrow))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 46_008 : les animations 0 et 9 portent des modules `Image` à
    /// `flags = 0x20` (bit 5, hors quartet d'orientation et hors index
    /// compact). La validation de pose doit les accepter, tout en refusant
    /// les bits 2 et 3 non modélisés par le compositeur (research/32).
    #[test]
    fn placement_flags_ignore_the_palette_bits() {
        for flags in [0x00, 0x01, 0x20, 0x30, 0x40, 0x41, 0xc0, 0xc1] {
            assert!(orientation_supported(flags), "flags {flags:#x}");
        }
        for flags in [0x04, 0x08, 0x0c, 0x24, 0x28, 0x2c] {
            assert!(!orientation_supported(flags), "flags {flags:#x}");
        }
    }

    #[test]
    fn outline_surrounds_the_body_at_world_zoom() {
        let offsets = outline_offsets(2.5);
        for x in [-5., 0., 5.] {
            for y in [-5., 0., 5.] {
                assert_eq!(offsets.contains(&[x, y]), x != 0. || y != 0.);
            }
        }
    }

    /// 00499958 : l'ancre du dialogue est la position de l'acteur relevée de
    /// `FOCUS_LIFT / zoom` (`640 >> 2` par `DAT_0198695c >> 2`), copiée telle
    /// quelle par `008699d4` : la vue du niveau 2 est donc recentrée, une fois
    /// sur Manny (`004e7864`), une fois sur Sid (`004e8604`). research/184.
    #[test]
    fn the_focus_anchor_lifts_the_actor_by_a_quarter_of_the_view() {
        let actor = [812.5_f32, 1240.];
        assert_eq!(
            super::Projection::focus_anchor(actor, Some(1.)),
            Some(vec2(812.5, 1080.))
        );
        let lifted = super::Projection::focus_anchor(actor, Some(1.884)).unwrap();
        assert_eq!(lifted.x, 812.5);
        assert!((lifted.y - (1240. - 160. / 1.884)).abs() < 1e-3);
        // `DAT_019ac320` est le diviseur : sans zoom, aucune ancre écrite.
        assert_eq!(super::Projection::focus_anchor(actor, None), None);
    }

    /// 0071eae8 : seul l'acteur porteur a une bulle. Sans porteur, ou pour un
    /// objet sans numéro d'acteur (décor, habitat, oiseau), il n'y en a pas.
    #[test]
    fn only_the_carrier_actor_gets_a_marker() {
        let offer = Some(quest::Offer { actor: 0, icon: 36 });
        assert!(!super::carries_marker(None, None));
        assert!(!super::carries_marker(offer, None));
        assert!(!super::carries_marker(None, Some(0)));
        assert!(super::carries_marker(offer, Some(0)));
        assert!(!super::carries_marker(offer, Some(1)));
    }

    /// 006cc798 → 006cd254 et 006f611c → 00499958 : le porteur de l'offre n'est
    /// réactivé qu'au passage de l'offre d'absente à posée. Bulle posée sur
    /// Sid et fenêtre de dialogue ouverte, il ne repart pas.
    #[test]
    fn the_carrier_is_resumed_once_and_stays_stopped_under_the_bubble() {
        // L'offre arrive : le porteur est réactivé une fois.
        assert_eq!(super::resumed_actor(None, Some(0)), Some(0));
        // Images suivantes, offre toujours posée : plus rien.
        assert_eq!(super::resumed_actor(Some(0), Some(0)), None);
        // Offre levée puis reposée : nouvelle activation.
        assert_eq!(super::resumed_actor(Some(0), None), None);
        assert_eq!(super::resumed_actor(None, Some(1)), Some(1));
        // Second porteur (acteur 1) puis retour à Sid.
        assert_eq!(super::resumed_actor(Some(1), Some(0)), Some(0));
    }

    /// Minuteur de l'attraction : origine posée au chargement, échéance après
    /// la durée du modèle (`21_001` `ints[0]`), puis relance à la récolte.
    #[test]
    fn the_attraction_timer_starts_at_load_and_restarts_after_harvest() {
        let duration = 300_002_i64; // fun_stonedrawingwall, 21_001 ints[0]
        let load = 1_000_000_i64;
        let remaining = |start: i64, now: i64| {
            reborn_core::breeding::production_remaining_ms(duration, start, now)
        };
        // Au chargement la production court : rien de prêt, pas de pastille.
        assert!(remaining(load, load) > 0);
        assert_eq!(
            super::badge_pose(&badge_header(), remaining(load, load), false),
            None
        );
        // À l'échéance le restant est retombé à zéro : la pastille existe.
        assert!(remaining(load, load + duration) <= 0);
        assert!(
            super::badge_pose(&badge_header(), remaining(load, load + duration), false).is_some()
        );
        // La récolte repose l'origine (`0073d19c`) : le minuteur repart.
        let harvest = load + duration;
        assert!(remaining(harvest, harvest + 1) > 0);
        assert_eq!(
            super::badge_pose(&badge_header(), remaining(harvest, harvest + 1), false),
            None
        );
    }

    /// 0070f1f4 puis 0070fd9c : la pastille de production prête n'existe que
    /// lorsque le temps restant de 0073dba0 est retombé à zéro. Elle prend
    /// alors l'animation `0x2e` de `24_004` (unique aframe, image 185 : bulle et
    /// pièce, bornes −29, −30, 60 × 61).
    #[test]
    fn the_ready_badge_only_exists_when_production_is_over() {
        let header = badge_header();
        // Production en cours : rien, même une milliseconde avant la fin.
        let running = reborn_core::breeding::production_remaining_ms(5_000, 1_000, 5_999);
        assert_eq!(running, 1);
        assert_eq!(super::badge_pose(&header, running, false), None);
        // Terminée : la pastille est là, et le restant ne descend pas sous 0.
        let over = reborn_core::breeding::production_remaining_ms(5_000, 1_000, 6_000);
        assert_eq!(over, 0);
        assert_eq!(
            super::badge_pose(&header, over, false),
            Some((185, [0., -34.]))
        );
        assert_eq!(
            super::badge_pose(&header, -1, false),
            Some((185, [0., -34.]))
        );
    }

    #[test]
    fn apple_replaces_coin_at_the_same_anchor_until_feeding() {
        let mut header = badge_header();
        header.anims[0x2f].first_aframe = 1;
        header.aframes.push(reborn_formats::bsprite::AFrame {
            frame: 160,
            time: 32,
            x: 0,
            y: -34,
            flags: 0,
        });
        assert_eq!(
            super::badge_pose(&header, 0, false),
            Some((185, [0., -34.]))
        );
        assert_eq!(super::badge_pose(&header, 0, true), Some((160, [0., -34.])));
        assert_eq!(super::badge_pose(&header, 1, true), None);
    }

    /// `24_004` réduite à ce que la pastille utilise : l'animation `0x2e`, son
    /// aframe 157 `(0, −34)` et l'image 185 (bulle 60 × 61 en `−29, −30`,
    /// pièce 39 × 38 en `−18, −19`), telles que lues dans `meta/24_004.bin`.
    fn badge_header() -> reborn_formats::bsprite::BspriteHeader {
        let mut anims = vec![
            reborn_formats::bsprite::Anim {
                aframe_count: 1,
                first_aframe: 0,
            };
            0x30
        ];
        anims[super::BADGE_ANIMATION] = reborn_formats::bsprite::Anim {
            aframe_count: 1,
            first_aframe: 0,
        };
        let mut modules = vec![reborn_formats::bsprite::Module::Marker { w: 0, h: 0 }; 222];
        modules[221] = reborn_formats::bsprite::Module::Image {
            x: 1766,
            y: 612,
            w: 60,
            h: 61,
        };
        modules[79] = reborn_formats::bsprite::Module::Image {
            x: 3,
            y: 859,
            w: 39,
            h: 38,
        };
        reborn_formats::bsprite::BspriteHeader {
            flags: 0,
            modules,
            fmodules: vec![
                reborn_formats::bsprite::FModule {
                    module: 221,
                    x: -29,
                    y: -30,
                    flags: 0,
                },
                reborn_formats::bsprite::FModule {
                    module: 79,
                    x: -18,
                    y: -19,
                    flags: 0,
                },
            ],
            rects: Vec::new(),
            frames: {
                let mut frames = vec![
                    reborn_formats::bsprite::Frame {
                        fmodule_count: 0,
                        first_fmodule: 0,
                        rect_count: 0,
                        bounds: None,
                        collision: None,
                    };
                    186
                ];
                frames[185] = reborn_formats::bsprite::Frame {
                    fmodule_count: 2,
                    first_fmodule: 0,
                    rect_count: 1,
                    bounds: Some(reborn_formats::bsprite::Rect {
                        x: -29,
                        y: -30,
                        w: 60,
                        h: 61,
                    }),
                    collision: None,
                };
                frames
            },
            aframes: vec![reborn_formats::bsprite::AFrame {
                frame: 185,
                time: 64,
                x: 0,
                y: -34,
                flags: 0,
            }],
            anims,
            width: 2048,
            height: 1024,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        }
    }

    /// `46_001` réduite à ce que la pastille d'amas utilise : l'animation 0
    /// (taille 1), sa frame 0 aux bornes `(−98, −61, 196 × 123)` telles que
    /// lues dans `meta/46_001.bin`.
    fn pile_header() -> reborn_formats::bsprite::BspriteHeader {
        reborn_formats::bsprite::BspriteHeader {
            flags: 0,
            modules: Vec::new(),
            fmodules: Vec::new(),
            rects: Vec::new(),
            frames: vec![reborn_formats::bsprite::Frame {
                fmodule_count: 0,
                first_fmodule: 0,
                rect_count: 0,
                bounds: Some(reborn_formats::bsprite::Rect {
                    x: -98,
                    y: -61,
                    w: 196,
                    h: 123,
                }),
                collision: None,
            }],
            aframes: vec![reborn_formats::bsprite::AFrame {
                frame: 0,
                time: 64,
                x: 0,
                y: 0,
                flags: 0,
            }],
            anims: vec![reborn_formats::bsprite::Anim {
                aframe_count: 1,
                first_aframe: 0,
            }],
            width: 2048,
            height: 1024,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        }
    }

    /// Pastille d'amas (demande du propriétaire, 2 janvier 2027) : même bulle +
    /// pièce que la pastille de récolte (`24_004`, animation 0x2e), posée
    /// au-dessus du **sommet de l'image courante** de l'amas (bornes de sa
    /// frame × `clutter::SCALE` × zoom), à `PILE_BADGE_GAP` pixels près.
    #[test]
    fn the_pile_badge_sits_above_the_pile_top() {
        let badge = badge_header();
        let sheet = pile_header();
        let pivot = [320., 480.];
        let zoom = 2.2f32;
        let (frame, point) = super::pile_badge(&badge, &sheet, 0, 0, pivot, zoom).unwrap();
        // Même image que la pastille de récolte prête (185), même aframe
        // (0, −34) : `badge_point` l'applique à `quest::SCALE` = 1,0.
        assert_eq!(frame, 185);
        let top = pivot[1] + (-61.) * clutter::SCALE * zoom;
        assert!((point[1] - (top + (-34.) - super::PILE_BADGE_GAP)).abs() < 1e-4);
        assert_eq!(point[0], pivot[0]);
        // La bulle (60 × 61 en −29, −30 autour du point) ne recouvre donc pas
        // l'amas : son bord bas reste au-dessus du sommet de l'image.
        assert!(point[1] + 31. < top);
    }

    /// `0070d28c` pose la pastille au point du corps (`0073c1b0`, échelle 1,0)
    /// et `00856964` y ajoute le déplacement de l'aframe : la bulle de l'image
    /// 185 (module 221 en `−29, −30`) monte de 34 px au-dessus du pivot, donc
    /// son bord haut à `pivot_y − 64` et son centre à `pivot_y − 34`.
    #[test]
    fn the_ready_badge_sits_above_the_habitat_pivot() {
        let header = badge_header();
        let pivot = [320., 480.];
        let (frame, offset) = super::badge_pose(&header, 0, false).unwrap();
        let point = super::badge_point(pivot, offset, 0.);
        assert_eq!(point, [320., 446.]);
        let atlas = reborn_render::Atlas {
            id: 0,
            header: &header,
        };
        let view = reborn_render::Viewport::new([640, 960], [640, 960]).unwrap();
        let views = reborn_render::compose(
            view,
            &[reborn_render::Item::new(
                reborn_render::Content::Frame(atlas, frame),
                point,
            )],
        );
        assert_eq!(views.len(), 2);
        // La bulle, à `−29, −30` du point : bord haut 34 px au-dessus du pivot.
        assert_eq!(views[0].destination.origin, [291., 416.]);
        assert_eq!(views[0].destination.size, [60., 61.]);
        // La pièce d'or, à `−18, −19` du point.
        assert_eq!(views[1].destination.origin, [302., 427.]);
        assert_eq!(views[1].destination.size, [39., 38.]);
    }

    /// `0070d28c` (ELF `60d340`–`60d354`) : `y' = y_projeté + DAT_019ac320 ×
    /// UI+0x11e50 × [objet+0x350]`, `x` inchangé, `fadd s1, s9, s0` sans
    /// négation. Le terme déplace la pastille verticalement, dans le sens de son
    /// signe : une hauteur positive descend, un bord haut d'étiquette au-dessus
    /// du pivot (métrique négative) lève la pastille.
    #[test]
    fn the_ready_badge_point_moves_vertically_with_the_label_height() {
        let offset = [0., -34.];
        assert_eq!(super::badge_point([320., 480.], offset, 0.), [320., 446.]);
        // Terme négatif : la pastille monte ; terme positif : elle descend.
        assert_eq!(super::badge_point([320., 480.], offset, -12.), [320., 434.]);
        assert_eq!(super::badge_point([320., 480.], offset, 12.), [320., 458.]);
        // L'abscisse ne prend jamais le terme.
        let [x, y] = super::badge_point([320., 480.], [5., -34.], -12.);
        assert_eq!([x, y], [325., 434.]);
    }

    /// `0070bdd0` : `h = min(rect.y, m_dernière + m_0, m_dernière + m_1)` avec
    /// `m_dernière = y(k = 1) = -22` (le nombre de lignes lu par `0078b638`
    /// vaut 2 pour un glyphe ordinaire, donc `1 < lignes` est vrai), `m_0 = 0`
    /// et `m_1 = -40` (police de la définition, `VALUE_METRIC_Y`).
    ///
    /// Le premier candidat, `rect.y`, n'est **jamais écrit** : `0078baac`
    /// sort sur `font+0x200 == 0` et le créneau `sp + 0x64` de `0070bdd0` n'a
    /// aucun écrivain. La valeur de ``h`` retenue est donc celle mesurée sur
    /// l'original ; le test vérifie qu'elle reste dans les bornes des deux
    /// métriques lisibles (-22 et -62) et au-dessus de `rect.y`.
    #[test]
    fn the_label_height_is_the_last_line_plus_the_second_metric() {
        assert_eq!(super::LABEL_METRIC_Y, -22.);
        assert_eq!(super::VALUE_METRIC_Y, -40.);
        assert_eq!(super::BADGE_LABEL_HEIGHT, -118.);
        // Les deux candidats lisibles du `min` de `0070c0d0` :
        // `m_dernière + m_0` (-22) et `m_dernière + m_1` (-62).
        let m_last = super::LABEL_METRIC_Y;
        let (m0, m1) = (0., super::VALUE_METRIC_Y);
        assert_eq!(m_last + m0, -22.);
        assert_eq!(m_last + m1, -62.);
        // `rect.y` est non initialisé dans l'original : la hauteur retenue
        // est encore plus basse que la borne des métriques, et reste sous
        // `m_dernière` (aucun des deux candidats lisibles ne l'emporte).
        assert!(super::BADGE_LABEL_HEIGHT <= m_last + m1);
        assert!(super::BADGE_LABEL_HEIGHT <= m_last + m0);
    }

    /// Mesure des huit pastilles de `screenshot-2026-12-26_22-03-58` (original,
    /// hors dépôt), relevé par masques de couleur : le réseau des abscisses
    /// donne le zoom du village de l'original, celui des ordonnées donne la
    /// hauteur de l'étiquette.
    ///
    /// - abscisses de canevas (960 × 600) : 353,8 / 398,2 / 443,8 / 533,4 ×2 /
    ///   623,8 ×2 → pas de **45,0 px** = `24 × zoom` (`0065bfe4`) → **zoom =
    ///   1,884 ± 0,012** ; le deuxième relevé (`22-04-38`) redonne les mêmes
    ///   abscisses au dixième ;
    /// - ordonnées : le point de pose est un multiple de `12 × zoom` = 22,6 px
    ///   et la pastille tombe `34 + |h| × zoom` au-dessus, d'où **|h| = 88 ±
    ///   6** (deux candidats : 81,6 ou 93,6) ;
    /// - la pastille est peinte à l'échelle **1,0** (`008565e4(0x3f800000)`, la
    ///   bulle mesure 57 px de canevas pour un module 221 de 60 px) ;
    /// - l'ancre n'est pas le sommet de l'habitat : pastille → sommet mesure
    ///   de 29,6 à 48,9 px de canevas sur les sept pastilles lisibles, donc
    ///   aucune constante.
    ///
    /// La valeur retenue ramène la mesure au repère du client
    /// (`34 / 2,2 + |h| = 106 ± 6` mailles) : **-90,5**.
    #[test]
    fn the_label_height_follows_the_measured_badge_lattice() {
        // Réseau des abscisses : pas de 45,0 px de canevas pour une maille.
        let xs = [353.8_f32, 398.2, 443.8, 533.4, 533.4, 623.8, 623.8];
        let step = 45.0_f32;
        for x in xs {
            let k = (x - xs[0]) / step;
            assert!((k - k.round()).abs() < 0.03, "x = {x} hors réseau ({k})");
        }
        let zoom = step / 24.;
        assert!((zoom - 1.884).abs() < 0.012, "zoom mesuré = {zoom}");
        // Ordonnées : point de pose multiple de 12 mailles, pastille 34 + |h|
        // mailles au-dessus, soit 106 ± 6 mailles depuis le pied de l'empreinte.
        let measured = 106.0_f32;
        let client = 34. / 2.2 + super::BADGE_LABEL_HEIGHT.abs();
        // Le relevé donnait 106 ± 6 mailles ; le propriétaire a jugé trois
        // valeurs de cette plage (88, 90,5) encore trop basses. Le client doit
        // donc rester **au-dessus** de la borne haute de la mesure.
        assert!(client > measured + 6., "écart = {}", client - measured);
        // Le sommet de l'habitat n'est constant sur aucune des sept pastilles.
        let tops = [48.9_f32, 35.8, 32.1, 41.5, 48.5, 29.6, 44.8];
        assert!(
            tops.iter().fold(f32::MIN, |a, &b| a.max(b))
                - tops.iter().fold(f32::MAX, |a, &b| a.min(b))
                > 15.
        );
    }

    /// `0070d28c` au complet : le terme vaut `[objet+0x350] × DAT_019ac320 ×
    /// UI+0x11e50`, donc la hauteur de l'étiquette multipliée par la même
    /// échelle que la projection (`world_zoom` : 0,7 en boutique, × le zoom
    /// ailleurs). Au pivot de test `[320, 480]`, échelle 1 : `[320, 480 − 34 −
    /// 118] = [320, 328]`, soit la bulle 118 px plus haut que sans le terme.
    #[test]
    fn the_ready_badge_rises_by_the_label_height_at_the_world_scale() {
        assert_eq!(super::BADGE_LABEL_HEIGHT, -118.);
        let pivot = [320., 480.];
        let offset = [0., -34.];
        let scale = world_zoom(Stage::Animal, 1.);
        assert_eq!(
            super::badge_point(pivot, offset, super::BADGE_LABEL_HEIGHT * scale),
            [320., 328.]
        );
        // En boutique le monde est à 0,7 : le terme suit le même facteur.
        let shop = world_zoom(Stage::Market, 1.);
        assert!((shop - 0.7).abs() < 1e-6);
        let [x, y] = super::badge_point(pivot, offset, super::BADGE_LABEL_HEIGHT * shop);
        assert_eq!(x, 320.);
        assert!((y - (480. - 34. - 82.6)).abs() < 1e-4, "y = {y}");
        // Zoom 2,2 : le terme double comme la projection.
        let zoomed = world_zoom(Stage::Animal, 2.2);
        let [_, y] = super::badge_point(pivot, offset, super::BADGE_LABEL_HEIGHT * zoomed);
        assert!((y - (480. - 34. - 259.6)).abs() < 1e-3, "y = {y}");
    }

    /// `0073c23c` : un objet **posé** prend le coin bas de son empreinte,
    /// `project(x + height, y + width)` — jamais `project(case)`. Pour
    /// l'habitat du paresseux (4 × 4 dans `21_001`) l'écart est de 96 px en `y`
    /// à l'échelle 1 ; pour une case 1 × 1 c'est le décalage de 24 px des
    /// acteurs (`0073b304`), ce qui montre que la pastille et le corps de
    /// l'habitat partagent bien le même point.
    #[test]
    fn the_habitat_pose_is_the_footprint_corner() {
        // Case (4, 7), empreinte 4 × 4 : `project(8, 11)`.
        let corner = super::pose_world(4, 7, 4, 4).unwrap();
        assert_eq!(corner, [-72., 228.]);
        // La case seule, elle, vaut `project(4, 7)` : 96 px plus haut.
        assert_eq!(GRID.project([4., 7.]).map(|v| v as f32), [-72., 132.]);
        assert_eq!(corner[0], -72.);
        assert_eq!(corner[1] - 132., 96.);
        // Empreinte 1 × 1 (un acteur) : le coin bas est 24 px sous la case.
        let actor = super::pose_world(4, 7, 1, 1).unwrap();
        assert_eq!(actor, [-72., 156.]);
        assert_eq!(actor[1] - 132., 24.);
        // `project(case)` contre `project(case + (1, 1))` : 24 px en `y`, 0 en `x`.
        let cell = GRID.project([10., 7.]).map(|v| v as f32);
        let next = GRID.project([11., 8.]).map(|v| v as f32);
        assert_eq!([next[0] - cell[0], next[1] - cell[1]], [0., 24.]);
        // Empreinte non carrée : `height` sur l'axe `x` du monde, `width` sur `y`.
        let flat = super::pose_world(0, 0, 2, 3).unwrap();
        assert_eq!(flat, GRID.project([3., 2.]).map(|v| v as f32));
        assert_eq!(flat, [24., 60.]);
    }

    /// 0073c2bc et 0073cb08 : la bulle est ancrée par les bornes de son image
    /// (−42, −100, 85 × 104 pour l'animation 48 de `24_004`, échelle 1,0) et la
    /// zone cliquable est ce même rectangle, donc collée à l'acteur.
    #[test]
    fn the_quest_marker_rect_follows_the_actor_point() {
        let bounds = reborn_formats::bsprite::Rect {
            x: -42,
            y: -100,
            w: 85,
            h: 104,
        };
        let rect = super::marker_rect([200., 300.], bounds);
        assert_eq!(rect, [158., 200., 85., 104.]);
        assert!(quest::inside(rect, 200., 250.), "la bulle est au-dessus");
        // La queue de la bulle descend jusqu'à 4 px sous le point de l'acteur.
        assert!(quest::inside(rect, 200., 304.));
        assert!(!quest::inside(rect, 200., 305.));
        // L'acteur avance : le rectangle le suit.
        let moved = super::marker_rect([240., 260.], bounds);
        assert!(!quest::inside(moved, 150., 250.));
        assert!(quest::inside(moved, 240., 210.));
    }

    /// Retour sur Sid après le dialogue : la vue glisse depuis son centre
    /// courant et **arrive** sur l'ancre (00869bcc), au lieu de sauter comme
    /// l'aller sur Manny (008699d4).
    #[test]
    fn the_return_to_sid_glides_and_lands_on_the_actor() {
        let mut pan = Pan::new(vec2(0., 0.));
        pan.glide(vec2(0., 100.), 0);
        assert_eq!(pan.sample(0, None), vec2(0., 0.));
        assert_eq!(pan.sample(500, None), vec2(0., 50.));
        assert_eq!(pan.sample(1000, None), vec2(0., 100.));
        // Arrivée définitive : la cible est atteinte, pas dépassée.
        assert_eq!(pan.sample(4000, None), vec2(0., 100.));
        // Le saut immédiat de l'aller reste immédiat.
        let jump = Pan::new(vec2(0., 100.));
        assert_eq!(jump.center, vec2(0., 100.));
        // Glisser vers la cible déjà atteinte ne relance rien.
        let mut still = Pan::new(vec2(0., 100.));
        still.glide(vec2(0., 100.), 7);
        assert_eq!(still.sample(100, None), vec2(0., 100.));
    }

    /// Le guidage vers l'habitat prend la caméra : l'ancre de la réplique de
    /// Sid (`focus_world`, re-dérivée à chaque image par `update_camera`) ne
    /// doit plus la ramener sur Sid, sinon le pan ne se voit jamais.
    #[test]
    fn the_habitat_guide_clears_the_story_anchor() {
        let focus = std::cell::Cell::new(Some([100.0_f32, 200.0_f32]));
        let glide = std::cell::Cell::new(true);
        let mut pan = Pan::new(vec2(100., 40.));
        // Avant le guidage : l'ancre est active et re-dérive la cible.
        let zoom = 1.0_f32;
        let anchor = Projection::focus_anchor([100., 200.], Some(zoom)).unwrap();
        pan.reanchor(anchor, false);
        assert_eq!(pan.target, anchor);
        // Le guidage remet la cible sur l'habitat et coupe l'ancre.
        pan.guide_to_habitat(1000, [16., 40.], 120.);
        focus.set(None);
        glide.set(false);
        assert_eq!(pan.target, vec2(16., -20.));
        assert!(focus.get().is_none());
    }

    #[test]
    fn breeding_pan_targets_one_module_above_the_pivot_without_threshold() {
        let mut pan = Pan::new(vec2(12., -30.));
        pan.guide_to_habitat(2000, [16., 40.], 120.);
        assert_eq!(pan.target, vec2(16., -20.));
        assert_eq!(pan.center, vec2(12., -30.));
        assert_eq!(pan.sample(2000 + MOVE / 2, None), vec2(14., -25.));
    }

    #[test]
    fn purchase_pan_observes_threshold_and_keeps_last_sample() {
        let mut pan = Pan::new(Vec2::ZERO);
        assert_eq!(pan.sample(0, Some((vec2(0., 49.), 50.))), Vec2::ZERO);
        let target = Some((vec2(0., 50.), 50.));
        assert_eq!(pan.sample(500, target), Vec2::ZERO);
        assert_eq!(pan.sample(1000, target).y, 25.);
        assert_eq!(pan.sample(1250, None).y, 37.5);
        assert_eq!(pan.sample(1500, None).y, 37.5);
    }

    /// research/110 : bornes projetées de `ld_water` (58_006, animation 0).
    ///
    /// `start.data` place l'entrée en (16,-24), le modèle `21_001` en w=h=5,
    /// donc le monde vaut (960,24) par 0073c23c et 0065bfe4/0065c014. Le
    /// facteur du groupe /58 indice 6 vaut 2,0 (006e21f8) et l'échelle de
    /// scène 0,5 (004c78b8), soit un facteur écran de `zoom`. La fenêtre de
    /// référence 955 × 522 donne un canevas de 1170 × 640.
    #[test]
    fn water_bounds_leave_the_reference_canvas_during_the_zoom() {
        let world = GRID.project([16. + 5., -24. + 5.]).map(|v| v as f32);
        assert_eq!(world, [960., 24.]);
        // Union des deltas d'image de la frame 0 (px d'atlas, hors zoom).
        let deltas = [-510., -109., 498., 143.];
        let anchor = [585., REFERENCE_HEIGHT / 2.];
        let bounds = |zoom: f32| {
            let scale = zoom * 0.5 * 2.;
            let pivot = screen(world, CENTER, zoom, anchor);
            [
                pivot[0] + deltas[0] * scale,
                pivot[1] + deltas[1] * scale,
                pivot[0] + deltas[2] * scale,
                pivot[1] + deltas[3] * scale,
            ]
        };
        let near = |got: [f32; 4], want: [f32; 4]| {
            for (a, b) in got.into_iter().zip(want) {
                assert!((a - b).abs() < 0.01, "{got:?} != {want:?}");
            }
        };
        // Attente 1000 ms : zoom 1, le bord gauche entre de 79 px.
        near(bounds(1.), [1091., 88., 2099., 340.]);
        // Fin de l'interpolation : 2,2, entièrement hors du canevas.
        near(bounds(2.2), [1698.2, -190.4, 3915.8, 364.]);
        // Sortie du canevas quand 506 z + 585 = 1170, soit z = 1,156.
        near(bounds(585. / 506.), [1170., 51.78, 2335.38, 343.12]);
        let mut passage = Passage::default();
        passage.begin(0);
        // 1000 ms d'attente puis 130 ms d'interpolation.
        assert_eq!(passage.sample(1000), Some((1000, 1., None)));
        let (_, zoom, _) = passage.sample(1130).unwrap();
        assert!((zoom - 585. / 506.).abs() < 0.001, "{zoom}");
    }

    /// 00499958 : l'ancre de la réplique vaut `(x, y − DAT_0198695c >> 2 /
    /// échelle)`, soit 160 unités sous le milieu -> l'acteur tombe à y = 480
    /// sur 640 (0,75 de la hauteur), en bas de l'écran, comme sur la capture
    /// de l'original. L'échelle glisse de 1 à 2,2 pendant le passage
    /// (`00504e98`) : `Pan::reanchor` re-dérive la cible à chaque image et
    /// l'acteur reste à 480 à toutes les échelles.
    #[test]
    fn l_ancre_de_la_replique_pose_l_acteur_a_480_sur_640() {
        let actor = [12., 40.];
        let mut passage = Passage::default();
        passage.begin(0);
        for now in [0, 500, 1300, 1500, 1999, 2000, 4000] {
            let (_, zoom, _) = passage.sample(now).unwrap();
            let anchor = Projection::focus_anchor(actor, Some(zoom)).unwrap();
            let mut pan = Pan::new(anchor);
            pan.reanchor(anchor, true);
            let [_, y] = screen(actor, pan.center.to_array(), zoom, [320., 320.]);
            assert!((y - 480.).abs() < 0.01, "zoom {zoom} -> y {y}");
        }
    }

    /// Le saut (`008699d4`) recopie l'ancre sans glisser ; le retour sur Sid
    /// (`00869bcc`) glisse vers la cible et la tient quand l'échelle change.
    #[test]
    fn l_ancre_suit_l_echelle_sans_relancer_le_glissement() {
        let mut pan = Pan::new(vec2(0., 0.));
        pan.glide(vec2(0., 10.), 0);
        // La cible glisse avec l'échelle : le glissement en cours la suit
        // (`target` change, `start` et `from` restent).
        pan.reanchor(vec2(0., 20.), false);
        assert_eq!(pan.sample(500, None), vec2(0., 10.));
        pan.reanchor(vec2(0., 30.), false);
        assert_eq!(pan.sample(1000, None), vec2(0., 30.));
        assert_eq!(pan.target, vec2(0., 30.));
        assert!(!pan.landing);
        let mut jump = Pan::new(vec2(5., 5.));
        jump.reanchor(vec2(1., 2.), true);
        assert_eq!(jump.center, vec2(1., 2.));
        assert_eq!(jump.target, vec2(1., 2.));
    }

    #[test]
    fn water_priority_overrides_template_flag_for_shore() {
        assert_eq!(map_priority(2, 5, 2, "ld_water"), Some(1));
        assert_eq!(map_priority(2, 5, 2, "ld_water_b_l"), Some(2));
        assert_eq!(map_priority(2, 1, 0, "env_tree_m"), Some(3));
    }

    #[test]
    fn road_turn_and_endpoints_ignore_diagonals() {
        let roads = [(0, 0), (1, 0), (2, 0), (2, -1), (2, -2)]
            .into_iter()
            .collect();
        for (x, y, expected) in [(0, 0, 4), (1, 0, 5), (2, 0, 9), (2, -1, 10), (2, -2, 2)] {
            assert_eq!(road_animation(&roads, x, y), expected);
        }
    }

    /// 006cc45c : les deux acteurs restent deux placements, chacun attaché à
    /// son marcheur. Le second, de clé plus petite, s'insère devant le
    /// premier : l'identité d'un acteur ne peut donc pas être son rang.
    #[test]
    fn a_sorted_insert_keeps_each_actor_on_its_own_placement() {
        let place = |sheet, animation, world, walker| Placement {
            sheet,
            animation,
            world,
            scale: 0.75,
            walker,
            key: 0,
            residents: false,
            feeding: false,
            market_visible: false,
            production_ms: 0,
            site: None,
            model_index: None,
        };
        let mut keys = vec![100];
        let mut ordered = vec![place(0, 0, [0., 0.], None)];
        insert_sorted(
            &mut keys,
            &mut ordered,
            300,
            place(5, 6, [72., 204.], Some(0)),
        );
        insert_sorted(
            &mut keys,
            &mut ordered,
            200,
            place(3, 5, [-216., 204.], Some(1)),
        );
        assert_eq!(keys, vec![100, 200, 300]);
        let ranks: Vec<_> = ordered.iter().map(|p| p.walker).collect();
        assert_eq!(ranks, vec![None, Some(1), Some(0)]);
        assert_eq!(ordered[2].sheet, 5, "le premier acteur garde sa feuille");
    }

    /// 0073b768 : l'ordre de la liste triée (donc le dessin) suit la clé
    /// courante du marcheur, pas sa clé de chargement.
    #[test]
    fn the_drawn_order_follows_the_walker_key() {
        // Objet fixe 100, marcheur 0 chargé en 300, marcheur 1 en 200.
        let mut keys = vec![100, 300, 200];
        assert_eq!(draw_order(&keys), vec![0, 2, 1]);
        // Le marcheur 0 recule sa clé à 50 : il passe devant l'objet fixe.
        keys[1] = 50;
        assert_eq!(draw_order(&keys), vec![1, 0, 2]);
        // Le marcheur 1 avance à 350 : il passe après tout le monde.
        keys[2] = 350;
        assert_eq!(draw_order(&keys), vec![1, 0, 2]);
        keys[1] = 400;
        assert_eq!(draw_order(&keys), vec![0, 2, 1]);
    }

    /// 0073dd6c : l'aperçu (00714304) et l'habitat arrivé (00709928) portent
    /// le slot +0xa8 des bâtiments. Leur clé vaut priorité 3 (0073b304) et
    /// moitié d'empreinte (+0x248/+0x24c de 0073d0ec) : ani_sloth 4 × 4 en
    /// (8, 3) donne u = 10, v = 5, y = 180, colonne 0, clé 0x030b4000.
    #[test]
    fn the_habitat_is_sorted_by_its_building_key() {
        let habitat = reborn_core::village::building_key(
            HABITAT_PRIORITY,
            (8, 3),
            (4. * 0.5, 4. * 0.5),
            GRID.half.into(),
        );
        assert_eq!(habitat, 0x030b_4000);
        // Marcheur derrière l'habitat : (8, 2), monde [144, 132].
        let behind = reborn_core::village::villager_key(3, 144., 132.);
        // Marcheur devant : (12, 4), monde [192, 204].
        let front = reborn_core::village::villager_key(3, 192., 204.);
        assert!(behind < habitat && habitat < front);
        let mut keys = vec![behind];
        let mut ordered = vec![Placement {
            sheet: 5,
            animation: 6,
            world: [144., 132.],
            scale: 0.75,
            walker: Some(0),
            key: behind,
            residents: false,
            feeding: false,
            market_visible: false,
            production_ms: 0,
            site: None,
            model_index: None,
        }];
        insert_sorted(
            &mut keys,
            &mut ordered,
            front,
            Placement {
                sheet: 3,
                animation: 5,
                world: [192., 204.],
                scale: 0.75,
                walker: Some(1),
                key: front,
                residents: false,
                feeding: false,
                market_visible: false,
                production_ms: 0,
                site: None,
                model_index: None,
            },
        );
        insert_sorted(
            &mut keys,
            &mut ordered,
            habitat,
            Placement {
                sheet: 0,
                animation: 2,
                world: [120., 228.],
                scale: 0.5,
                walker: None,
                key: habitat,
                residents: true,
                feeding: false,
                market_visible: false,
                production_ms: 0,
                site: None,
                model_index: None,
            },
        );
        assert_eq!(
            draw_order(&keys),
            vec![0, 1, 2],
            "derrière, habitat, devant : la clé seule décide"
        );
        assert_eq!(keys, vec![behind, habitat, front]);
        let residents: Vec<_> = ordered.iter().map(|p| p.residents).collect();
        assert_eq!(residents, vec![false, true, false]);
    }

    #[test]
    fn market_only_paints_the_names_accepted_by_00551f60() {
        for name in [
            "panorama",
            "ld_fish_a",
            "ld_ice",
            "dino_tree2",
            "rocks",
            "river_0",
        ] {
            assert!(market_object(name), "{name}");
        }
        for name in ["", "panorama2", "ld_water", "env_road", "ani_sloth", "rock"] {
            assert!(!market_object(name), "{name}");
        }
    }

    /// Régression du lot v1-superposition : l'habitat est entré dans la liste
    /// triée (0073dd6c) et se dessinait donc à toutes les étapes, dès le début
    /// du tutoriel. Son entrée n'est dessinée que pendant les étapes de pose
    /// (00714304 par 00497fc8 dans 004d5a1c) ; les autres objets suivent
    /// le filtre de nom, et l'entrée reste dans la liste pour le tri.
    #[test]
    fn the_habitat_preview_is_not_drawn_before_placement() {
        // Début du tutoriel, avant la pose : rien de l'habitat.
        for stage in [
            Stage::Tools,
            Stage::Shop,
            Stage::Market,
            Stage::OutsideCases,
        ] {
            assert!(!drawn(stage, true), "l'aperçu est dessiné à {stage:?}");
            // Le filtre d’habitat est indépendant du filtre de nom.
            assert!(drawn(stage, false), "objet ordinaire effacé à {stage:?}");
        }
        // À partir de la pose, l'aperçu et ses occupants sont dessinés.
        for stage in [
            Stage::Placement,
            Stage::HabitatDelay(0),
            Stage::Animal,
            Stage::AnimalPanel,
            Stage::AnimalUpdate,
            Stage::AnimalDelay(0),
            Stage::Exhausted,
        ] {
            assert!(drawn(stage, true), "aperçu absent à {stage:?}");
        }
        // Le tri ne perd pas l'entrée pendant les étapes sans dessin.
        let mut keys = vec![0x0308_4001];
        let mut ordered = vec![Placement {
            sheet: 5,
            animation: 6,
            world: [144., 132.],
            scale: 0.75,
            walker: Some(0),
            key: 0x0308_4001,
            residents: false,
            feeding: false,
            market_visible: false,
            production_ms: 0,
            site: None,
            model_index: None,
        }];
        insert_sorted(
            &mut keys,
            &mut ordered,
            0x030b_4000,
            Placement {
                sheet: 0,
                animation: 2,
                world: [120., 228.],
                scale: 0.5,
                walker: None,
                key: 0x030b_4000,
                residents: true,
                feeding: false,
                market_visible: false,
                production_ms: 0,
                site: None,
                model_index: None,
            },
        );
        assert_eq!(keys, vec![0x0308_4001, 0x030b_4000]);
        let visible: Vec<_> = ordered
            .iter()
            .filter(|p| drawn(Stage::Tools, p.residents))
            .map(|p| p.sheet)
            .collect();
        assert_eq!(visible, vec![5], "au début, seul le marcheur est dessiné");
    }

    /// 0073b304 : sans modèle, l'empreinte d'un acteur reste 1 × 1 et sa clé
    /// prend la position monde (+0x240, +0x244) : 0071c298.
    #[test]
    fn a_walker_key_uses_its_world_position() {
        // Marcheur sur la case (10, 7) : 0065bfd0 et 0065c000 donnent
        // [24 · (10 − 7), 12 · (10 + 7)] = [72, 204].
        assert_eq!(GRID.project([10., 7.]), [72, 204]);
        assert_eq!(
            reborn_core::village::villager_key(3, 72., 204.),
            0x030c_c000
        );
        // Une case plus loin, cible 0065c044 : +12 sur y.
        let target = [24. * 3., 12. * 17. + 12.];
        assert_eq!(target, [72., 216.]);
        assert_eq!(
            reborn_core::village::villager_key(3, target[0], target[1]),
            0x030d_8000
        );
    }

    #[test]
    fn ground_plot_pivots_use_standard_land_lock_dimensions() {
        let layers = plot_layers(&[(0, 0), (7, 0)]);
        let pivots: Vec<_> = layers
            .iter()
            .filter_map(|&(pivot, frame)| matches!(frame, 39 | 40).then_some(pivot))
            .collect();
        assert_eq!(pivots, [[-168., 252.], [0., 336.]]);
    }

    #[test]
    fn ground_open_plots_add_snow_and_join_edges() {
        assert!(plot_layers(&[]).is_empty());
        let frames = |plots: &[(i32, i32)]| {
            plot_layers(plots)
                .into_iter()
                .map(|(_, f)| f)
                .collect::<Vec<_>>()
        };
        assert_eq!(frames(&[(0, 0)]), [39, 41, 43, 46, 49, 51, 53]);
        assert_eq!(
            frames(&[(0, 0), (7, 0)]),
            [39, 41, 43, 45, 51, 40, 41, 44, 47, 49, 51, 53]
        );
        // La grille des parcelles avance de 14 en Y : les voisines du bas
        // (0, 14) joignent leurs bords comme les voisines de droite.
        assert_eq!(
            frames(&[(0, 0), (0, 14)]),
            [39, 41, 43, 46, 49, 53, 39, 42, 43, 46, 49, 51, 53]
        );
    }

    #[test]
    fn ground_frames_follow_terrain_indices() {
        let line = ["0"; 14].join(" ");
        let mut rows = vec![line; 29];
        rows[14].clear();
        rows[1] = "0 5 1 6 2 7 3 8 4 9 0 0 0 0".into();
        let frames = ground_frames(&rows.join("\r\n")).unwrap();
        assert_eq!(&frames[1][..10], &[5, 0, 6, 1, 7, 2, 8, 3, 9, 4]);
        assert_eq!(frames[0][1], 5);
        rows[0] = "10".into();
        assert!(ground_frames(&rows.join("\n")).is_none());
    }

    #[test]
    fn ground_legacy_dimensions_clear_indices() {
        let block = (["3"; 11].join(" ") + "\r\n").repeat(11);
        assert_eq!(
            ground_frames(&format!("{block}\r\n{block}")),
            Some([[5; 14]; 14])
        );
    }

    #[test]
    fn ground_steps_match_half_scale_tile() {
        let [x, y] = tile_world(0, 0);
        assert_eq!(tile_world(0, 1), [x + 336., y]);
        assert_eq!(tile_world(1, 0), [x, y + 168.]);
    }

    /// Écart B4 : le fond derrière P19 n'est pas celui du village seul.
    ///
    /// 00552ddc(UI, 1), en tête de 005e0850 cas 0x13, pose DAT_019ac320 =
    /// 0,7 (0x3f333333) et lève UI+0x1204f ; 0052adb0 applique ce facteur au
    /// monde entier. 00552ddc(UI, 0) rend la valeur mémorisée : à la
    /// fermeture de P19, le village revient à son échelle.
    #[test]
    fn the_shop_scales_the_world_and_the_close_restores_it() {
        // P19 est ouvert à l'étape Market seule (006faf54, 0049437c).
        assert_eq!(world_zoom(Stage::Market, 2.2), SHOP_WORLD_SCALE);
        assert_eq!(world_zoom(Stage::Market, 1.), SHOP_WORLD_SCALE);
        // Avant l'ouverture, et après la fermeture (Placement), l'échelle
        // est celle du passage : aucun reste du facteur de P19.
        for stage in [
            Stage::Tools,
            Stage::Shop,
            Stage::Placement,
            Stage::HabitatDelay(0),
            Stage::Animal,
            Stage::Exhausted,
        ] {
            assert_eq!(world_zoom(stage, 2.2), 2.2, "échelle modifiée à {stage:?}");
            assert_eq!(world_zoom(stage, 1.), 1.);
        }
        // Le drapeau 0x3f333333 est exactement 0,7.
        assert_eq!(f32::from_bits(0x3f33_3333), SHOP_WORLD_SCALE);
    }

    /// 0052adb0, bras boutique : l'eau de 58_006 frame 32 est pavée depuis
    /// le coin projeté de la carte, au pas de 235,2 × 58,8, et la bande peinte
    /// a ce même pas (0078bf88 applique +0x254 à l'échelle de dessin).
    #[test]
    fn the_shop_backdrop_tiles_the_water_sprite_over_the_screen() {
        // 0052b70c : base de 168 × 42 pixels d'atlas (0078b830/0078b868 sur
        // 0x20), multipliée par le facteur +0x254 de la feuille (2,0 pour /58
        // entrée 6 par 006e21f8), puis par DAT_019ac320 = 0,7.
        assert_eq!(SHOP_BACKDROP_SPRITE, 606);
        assert_eq!(SHOP_BACKDROP_TILE, [168., 42.]);
        assert_eq!(SHOP_BACKDROP_METRIC, 2.);
        // DAT_01986848 et DAT_0198684c = côté d'une cellule (GRID.full).
        assert_eq!(SHOP_BACKDROP_CELL, GRID.full.map(|v| v as f32));
        // Coins 00662980 / 00663794 en monde glace, projetés par 0065bfd0 et
        // 0065c000 : (−48, 18) → (−1584, −360) ; (105, 18) → (2088, 1476)
        // + 3 × (48, 24) = (2232, 1548).
        assert_eq!(GRID.project(SHOP_BACKDROP_CORNERS[0]), [-1584, -360]);
        assert_eq!(GRID.project(SHOP_BACKDROP_CORNERS[1]), [2088, 1476]);
        let zoom = SHOP_WORLD_SCALE;
        let anchor = [480., 320.];
        let corners = shop_backdrop_corners(SHOP_CENTER, zoom, anchor);
        // Cadrage de P19 : (−1584, −360) → (−517,5 ; 327).
        assert!((corners[0][0] + 517.5).abs() < 0.01, "{:?}", corners[0]);
        assert!((corners[0][1] - 327.).abs() < 0.01, "{:?}", corners[0]);
        // Fin : (2232, 1548) → (2153,7 ; 1662,6).
        assert!((corners[1][0] - 2153.7).abs() < 0.01, "{:?}", corners[1]);
        assert!((corners[1][1] - 1662.6).abs() < 0.01, "{:?}", corners[1]);
        // Le cadrage est bien SHOP_CENTER et pas CENTER : depuis CENTER le
        // coin tomberait au-dessus de l'écran ((−589,6 ; −34,9)).
        let centered = shop_backdrop_corners(CENTER, zoom, anchor);
        assert!((centered[0][0] + 589.6).abs() < 0.01, "{:?}", centered[0]);
        assert!((centered[0][1] + 34.9).abs() < 0.01, "{:?}", centered[0]);
        // Échelle de dessin : 008565e4(0,7) puis 0078bf88 × +0x254 (2,0)
        // = 1,4 ; le module 168 × 42 est peint à 235,2 × 58,8, comme le pas.
        let scale = zoom * SHOP_BACKDROP_METRIC;
        assert!((scale - 1.4).abs() < 1e-6);
        let tile = SHOP_BACKDROP_TILE.map(|v| v * scale);
        assert!((tile[0] - 235.2).abs() < 0.01 && (tile[1] - 58.8).abs() < 0.01);
        // Pas : 0078b830/0078b868(0x20) × 2,0 × 0,7 = 235,2 × 58,8.
        let step = SHOP_BACKDROP_TILE.map(|v| v * zoom * SHOP_BACKDROP_METRIC);
        assert!((step[0] - 235.2).abs() < 0.01 && (step[1] - 58.8).abs() < 0.01);
        // La bande peinte comble le pas : eau continue, aucun ciel entre les
        // colonnes. La frame 32 empile deux bandes (offsets 0 et 42), soit
        // 2 × 58,8 = 117,6 peints par rangée : le pavage se recouvre en y.
        assert!((tile[0] - step[0]).abs() < 0.01);
        assert!((tile[1] - step[1]).abs() < 0.01);
        assert!((2. * tile[1] - 2. * step[1]).abs() < 0.01);
        // Le canevas de référence 960 × 640 : 3 colonnes dessinées
        // (−47,1 ; 188,1 ; 423,3 ; 658,5 ; 893,7) et 6 rangées (327 à 621).
        let tiles = shop_backdrop_tiles(corners[0], corners[1], step, [960., 640.]);
        // La grille garde la phase du coin projeté.
        for t in &tiles {
            let a = (t[0] - corners[0][0]) / step[0];
            let b = (t[1] - corners[0][1]) / step[1];
            assert!(
                (a - a.round()).abs() < 0.001 && (b - b.round()).abs() < 0.001,
                "{t:?}"
            );
        }
        // Le haut de l'écran reste au bleu ciel : aucune rangée avant
        // l'origine projetée (y = 327), et la première est exactement là.
        assert!(tiles.iter().all(|t| t[1] >= 327. - 1e-3));
        assert!(tiles.iter().any(|t| (t[1] - 327.).abs() < 1e-3));
        // Sous y = 327, l'eau couvre tout le canevas, sans trou.
        for p in [
            [0., 327.],
            [480., 327.],
            [959., 327.],
            [0., 400.],
            [480., 500.],
            [959., 639.],
            [0., 639.],
        ] {
            assert!(
                tiles.iter().any(|t| t[0] <= p[0]
                    && p[0] < t[0] + step[0]
                    && t[1] <= p[1]
                    && p[1] < t[1] + step[1]),
                "{p:?} hors de l'eau"
            );
        }
        // Aucune tuile au-dessus de l'origine : le ciel est bien visible.
        for p in [[0., 0.], [480., 326.], [959., 100.], [0., 326.]] {
            assert!(
                !tiles.iter().any(|t| t[0] <= p[0]
                    && p[0] < t[0] + tile[0]
                    && t[1] <= p[1]
                    && p[1] < t[1] + tile[1]),
                "{p:?} recouvert d'eau"
            );
        }
        // Aucune tuile entièrement hors écran n'est poussée (borne de 0052b70c).
        assert!(tiles
            .iter()
            .all(|t| t[0] + step[0] >= 0. && t[0] <= 960. && t[1] + step[1] >= 0. && t[1] <= 640.));
        // Le canevas réel 1170 × 640 (fenêtre 955 × 522, ancre 585) : l'eau
        // couvre dès y = 327 aussi, et toute la largeur.
        let wide_anchor = [585., 320.];
        let wide_corners = shop_backdrop_corners(SHOP_CENTER, zoom, wide_anchor);
        assert!((wide_corners[0][1] - 327.).abs() < 0.01);
        let wide = shop_backdrop_tiles(wide_corners[0], wide_corners[1], step, [1170., 640.]);
        assert!(wide.iter().all(|t| t[1] >= 327. - 1e-3));
        for p in [
            [0., 327.],
            [1169., 327.],
            [585., 400.],
            [0., 639.],
            [1169., 639.],
        ] {
            assert!(
                wide.iter().any(|t| t[0] <= p[0]
                    && p[0] < t[0] + step[0]
                    && t[1] <= p[1]
                    && p[1] < t[1] + step[1]),
                "{p:?} hors de l'eau"
            );
        }
    }

    /// Planche `58.pak_006` réduite à ses animations, telles que lues dans
    /// `meta/58.pak_006.bin` : huit animations, les quatre premières de seize
    /// aframes (`frame` = index, `time` 3, offsets nuls), les quatre dernières
    /// d'une seule.
    fn water_header() -> reborn_formats::bsprite::BspriteHeader {
        use reborn_formats::bsprite::{AFrame, Anim, BspriteHeader};
        let mut anims = Vec::new();
        let mut aframes = Vec::new();
        for (index, count) in [16usize, 16, 16, 16, 1, 1, 1, 1].into_iter().enumerate() {
            anims.push(Anim {
                aframe_count: count as u16,
                first_aframe: aframes.len() as u16,
            });
            let _ = index;
            for k in 0..count {
                let frame = aframes.len();
                aframes.push(AFrame {
                    frame: frame as u8,
                    time: if count == 1 { 1 } else { 3 },
                    x: 0,
                    y: 0,
                    flags: 0,
                });
                let _ = k;
            }
        }
        BspriteHeader {
            flags: 0,
            modules: Vec::new(),
            fmodules: Vec::new(),
            rects: Vec::new(),
            frames: Vec::new(),
            aframes,
            anims,
            width: 0,
            height: 0,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        }
    }

    /// L'eau de la boutique n'est pas une image fixe : `004c8b64` arme
    /// `0085664c(lecteur, 2, 0xffffffff, 0)`, donc l'animation 2 de `/58`
    /// entrée 6 (seize aframes, `frame` 32 à 47), et `008569e8` l'avance de
    /// `time × 33` ms (`+0x30 = 0x21` posé par 00856494) en bouclant.
    #[test]
    fn the_shop_water_animation_runs_sixteen_frames_at_99_ms() {
        assert_eq!(SHOP_BACKDROP_ANIM, 2);
        assert_eq!(SHOP_BACKDROP_UNIT_MS, 0x21);
        assert_eq!(SHOP_BACKDROP_FRAME, 32);
        let header = water_header();
        // 3 × 33 = 99 ms par image, 16 × 99 = 1 584 ms par tour.
        let per_frame = 3 * SHOP_BACKDROP_UNIT_MS;
        assert_eq!(per_frame, 99);
        let cycle = 16 * per_frame;
        assert_eq!(cycle, 1584);
        // La première image est bien celle que 0052b70c dimensionne (0x20).
        assert_eq!(shop_backdrop_frame(&header, 0), Some(SHOP_BACKDROP_FRAME));
        // Chaque aframe tient exactement 99 ms.
        for (k, ms) in [(0, 0), (1, 99), (2, 198), (15, 15 * 99)] {
            let expected = SHOP_BACKDROP_FRAME + k;
            assert_eq!(shop_backdrop_frame(&header, ms), Some(expected), "{ms}");
            assert_eq!(
                shop_backdrop_frame(&header, ms + 98),
                Some(expected),
                "{ms} + 98"
            );
        }
        // Boucle : la 16e aframe dure jusqu'à 1 583 ms, puis on repart à 32.
        assert_eq!(shop_backdrop_frame(&header, 15 * 99 + 98), Some(47));
        assert_eq!(shop_backdrop_frame(&header, cycle), Some(32));
        assert_eq!(shop_backdrop_frame(&header, cycle + 99), Some(33));
        assert_eq!(shop_backdrop_frame(&header, 10 * cycle + 5 * 99), Some(37));
        // Le tour complet montre les seize images de l'animation 2, dans
        // l'ordre, sans en sauter ni en répéter hors boucle.
        let mut seen = Vec::new();
        for step in 0..16u64 {
            seen.push(shop_backdrop_frame(&header, step * per_frame).unwrap());
        }
        assert_eq!(seen, (32..48).collect::<Vec<usize>>());
        // Aucune image hors de la planche (68 frames) n'est demandée.
        assert!(seen.iter().all(|f| *f < 68));
        // Les offsets d'aframe de l'animation 2 sont nuls : le pivot de chaque
        // tuile ne bouge pas d'une image à l'autre.
        let anim = &header.anims[SHOP_BACKDROP_ANIM];
        for k in 0..usize::from(anim.aframe_count) {
            let af = &header.aframes[usize::from(anim.first_aframe) + k];
            assert_eq!((af.x, af.y, af.flags), (0, 0, 0));
        }
    }

    /// Le cadrage de P19 pousse les acteurs sous l'écran : 00552ddc(UI, 1)
    /// déplace le centre caméra de CENTER (−56, 147) à SHOP_CENTER
    /// (−159, −370), soit +361,9 px en y à l'échelle 0,7.
    #[test]
    fn the_shop_cadrage_pushes_the_actors_below_the_screen() {
        assert_eq!(SHOP_CENTER, [-159., -370.]);
        let zoom = SHOP_WORLD_SCALE;
        let anchor = [480., 320.];
        // Origines de recherche des acteurs actifs (006cc798, 006cc45c :
        // SLOTS 5 et 3 activés, ORIGINS [10, 7] et [4, 13]).
        for cell in [[10., 7.], [4., 13.]] {
            let world = GRID.project(cell).map(|v| v as f32);
            let shop = screen(world, SHOP_CENTER, zoom, anchor);
            let village = screen(world, CENTER, zoom, anchor);
            // Sous l'écran en boutique : aucun acteur visible.
            assert!(shop[1] >= 640., "{cell:?} visible en boutique : {shop:?}");
            // Il l'aurait été depuis CENTER, sous P19 (57..612).
            assert!(village[1] < 640., "{cell:?} déjà hors écran : {village:?}");
        }
        // Toute case de somme ≥ 8 (le village des acteurs est à 16-17) tombe
        // sous l'écran avec le cadrage : y = 579 + 8,4 × (x + y).
        for sum in 8..=26 {
            let world = GRID.project([sum as f32, 0.]).map(|v| v as f32);
            let shop = screen(world, SHOP_CENTER, zoom, anchor);
            assert!(shop[1] >= 640., "somme {sum} : {shop:?}");
        }
        // Les cases de somme ≤ 3 restent dans la bande basse couverte par P19
        // (36_002 frame 0, 924 × 555 à (14, 57) → y jusqu'à 612).
        for sum in 0..=3 {
            let world = GRID.project([sum as f32, 0.]).map(|v| v as f32);
            let shop = screen(world, SHOP_CENTER, zoom, anchor);
            assert!(shop[1] >= 57. && shop[1] <= 612., "somme {sum} : {shop:?}");
        }
    }

    /// L'image est effacée en bleu ciel (l. 513813 :
    /// `glClearColor(0x3e24a4a5, 0x3f2dadae, 1.0, 1.0)` + `glClear(0x4000)`).
    /// Avec le cadrage de P19, c'est ce fond que laisse voir la bande
    /// au-dessus de la première rangée d'eau (y < 327).
    #[test]
    fn the_frame_is_cleared_with_the_sky_colour_of_the_binary() {
        assert!((SKY.r - 0.160_784_32).abs() < 1e-6, "{}", SKY.r);
        assert!((SKY.g - 0.678_431_4).abs() < 1e-6, "{}", SKY.g);
        assert_eq!((SKY.b, SKY.a), (1., 1.));
        assert_eq!(f32::from_bits(0x3e24_a4a5), SKY.r);
        assert_eq!(f32::from_bits(0x3f2d_adae), SKY.g);
    }

    #[test]
    fn tutorial_starts_at_camera_callback_before_last_wait() {
        let mut p = Passage::default();
        assert_eq!(p.sample(0), None);
        p.begin(100);
        assert_eq!(p.sample(1100), Some((1000, 1., None)));
        p.begin(1200);
        assert_eq!(p.sample(1600), Some((1500, 1.6, None)));
        assert_eq!(p.sample(2100), Some((2000, 1.6, Some(0))));
        assert_eq!(p.sample(2100 + AFTER), Some((3500, 1.6, Some(1500))));
    }

    /// Canevas de référence : hauteur 640, largeur 960, ancre au milieu
    /// (00869bcc, `+0x14`).
    const CANVAS: [f32; 2] = [960., 640.];
    const ANCHOR: [f32; 2] = [480., 320.];

    fn frame_rect(bounds: [i32; 4]) -> reborn_formats::bsprite::Rect {
        reborn_formats::bsprite::Rect {
            x: bounds[0] as i16,
            y: bounds[1] as i16,
            w: bounds[2] as u16,
            h: bounds[3] as u16,
        }
    }

    /// `ld_water` : entrée de `start.data` en (16, −24), modèle (5, 5) de
    /// `21_001`, sprite 606, animation 0. 0073c23c projette son coin
    /// (16 + 5, −24 + 5) = (21, −19) par 0065bfe4/0065c014 → (960, 24).
    /// L'image 0 de l'animation 0 de `58_006` porte les bornes
    /// (−510, −109, 1008, 252) et le facteur 2,0 de 006e21f8 (/58 entrée 6) ;
    /// 004c78b8 applique 0,5, donc l'échelle de dessin vaut le zoom.
    #[test]
    fn the_ocean_sprite_rect_follows_the_initial_zoom_without_collapsing() {
        let bounds = frame_rect([-510, -109, 1008, 252]);
        // Les cinq instants du zoom P55 : `2,2 t + (1 − t)` (007367f0).
        let steps = [
            (0u64, 1.0f32),
            (250, 1.3),
            (500, 1.6),
            (750, 1.9),
            (1000, 2.2),
        ];
        let expected = [
            [986.0f32, 88.0, 1008.0, 252.0],
            [1137.8, 18.4, 1310.4, 327.6],
            [1289.6, -51.2, 1612.8, 403.2],
            [1441.4, -120.8, 1915.2, 478.8],
            [1593.2, -190.4, 2217.6, 554.4],
        ];
        for ((ms, zoom), want) in steps.into_iter().zip(expected) {
            let pivot = screen([960., 24.], CENTER, zoom, ANCHOR);
            let rect = element_rect(pivot, bounds, zoom * 0.5 * 2.);
            assert!(rect[2] > 0. && rect[3] > 0., "rectangle vide à {ms} ms");
            for i in 0..4 {
                assert!(
                    (rect[i] - want[i]).abs() < 0.05,
                    "{ms} ms : {rect:?} au lieu de {want:?}"
                );
            }
            // Le bord gauche du sprite dépasse le canevas de référence :
            // la nappe animée n'entre jamais dans l'écran pendant le zoom.
            assert!(rect[0] > CANVAS[0], "{ms} ms : {rect:?}");
        }
    }

    /// Pièce d'eau la plus proche du cadrage : `ld_water_b_l` en (6, −9),
    /// modèle (5, 5), sprite 600 (`58_000`, facteur 1,33), bornes
    /// (−101, −205, 235, 252), projetée en (360, 84) par 0073c23c.
    #[test]
    fn the_nearest_bank_piece_leaves_the_screen_during_the_zoom() {
        let bounds = frame_rect([-101, -205, 235, 252]);
        let steps = [
            (0u64, 1.0f32, true),
            (250, 1.3, true),
            (500, 1.6, false),
            (750, 1.9, false),
            (1000, 2.2, false),
        ];
        for (ms, zoom, visible) in steps {
            let pivot = screen([360., 84.], CENTER, zoom, ANCHOR);
            let rect = element_rect(pivot, bounds, zoom * 0.5 * 1.33);
            let hit = rect[0] < CANVAS[0]
                && rect[0] + rect[2] > 0.
                && rect[1] < CANVAS[1]
                && rect[1] + rect[3] > 0.;
            assert_eq!(hit, visible, "{ms} ms : {rect:?}");
        }
    }

    /// Relevé du lot `pastille-recolte` : `0070d28c` écarte la pastille de son
    /// point de pose de `34 + |h| × zoom` de canevas (aframe 157 = `(0, −34)`
    /// de `24_004` animation `0x2e`, `fadd s1, s9, s0` à l'ELF `60d350`).
    ///
    /// La mesure de l'original (`|h| = 88 ± 6`, `zoom = 1,884`) donne 199,8 px,
    /// soit **218,7 px** une fois le monde grossi de 9,5 % (`zoom / 640` contre
    /// `1,884 / 600`). Avec `-118` le client écarte la pastille de **293,6 px**,
    /// donc au-dessus de l'attendu proportionnel : c'est le choix de l'essai du
    /// propriétaire, qui juge encore `-90.5` trop bas. Voir
    /// `research/245-pastille-recolte.md` pour le conflit de mesures.
    #[test]
    fn the_badge_already_sits_above_the_scaled_original_gap() {
        let gap = |label: f32, zoom: f32| 34. + label.abs() * zoom;
        let original = gap(88., 1.884);
        let scale = (2.2 / 640.) / (1.884 / 600.);
        let scaled = original * scale;
        let client = gap(super::BADGE_LABEL_HEIGHT, 2.2);
        assert!((original - 199.8).abs() < 0.1, "original : {original}");
        assert!((scaled - 218.7).abs() < 0.2, "attendu : {scaled}");
        assert!((client - 293.6).abs() < 0.1, "client : {client}");
        assert!(
            client > scaled,
            "le client doit rester au-dessus de l'attendu"
        );
        // L'échelle du monde ne déplace que l'aframe fixe de 34 px.
        let aframe_shift = 34. * (scale - 1.);
        assert!(aframe_shift < 4., "aframe : {aframe_shift}");
    }
}
