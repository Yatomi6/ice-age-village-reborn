//! Panneau `0xb`, montée de niveau : `P=11`, table `19_011` (research/114).
//!
//! Sources :
//! - ouverture `00497640(UI, 0xb, 0, 1)` → `005e0850` cas `0xb` : planche 9
//!   frame `0xb7` (`0xb8` en monde dino), fiche 8 éteinte (`word[10] = 0`),
//!   fiches 10, 12, 15, 19, 21 éteintes par `004cbf70`, zones 11 et 16 éteintes
//!   (`word[7] = 0`), zone 18 (CONTINUE) activée, fiche 17 rallumée par
//!   `004e3c54(UI, 0xb, 0x11)` ;
//! - dessin : bras `563060` (fiches 47 à 61, voir recherche 138) et
//!   `565c88` (fiches 0xb à 0x19, textes) ; les sprites de type 1 sont
//!   dessinés par la boucle par fiche à la position `word[2..4]`, frame
//!   `word[6]`, sprite `word[5]` ;
//! - chiffres du niveau : `005e0850` cas `0xb` pose la frame des fiches 5,
//!   6 et 7 (centaines, dizaines, unités de `player+0x280`) et éteint par
//!   `word[10] = 0` les places inutilisées (moins de trois chiffres) :
//!   niveau < 10 → fiche 6 seule ; < 100 → fiches 5 et 6 ; au-delà → les
//!   trois. La fiche 4 porte le mot `LEVEL` (table `0x165b840` par langue,
//!   frame 0xb par défaut) ;
//! - textes du bras `565c88` : fiche 18 → `MainContinue`, fiche 23 →
//!   `MessageLevel_%i` (niveau < 0x6f) ou `MessageLevel_Generic_%i`, centrés
//!   sur la fiche (`x + w/2`, `y + h/2`) par `0053f500` à l'échelle `1.0`
//!   avec la largeur de la fiche pour boîte ; fiche 61 →
//!   `MessageLevelUpUnlock`, sous condition que la liste des déblocages
//!   `UI+0x1d40` soit non vide ; fiche 25 →
//!   `MessageLevel_Number`, ancrée hors écran à `(-722, -410)` ;
//! - couverture : `0054313c` étire un sprite dont `word[28]` porte le bit 0
//!   (`UI+0x824 = DAT_01986960 / 960`) ou le bit 1 (`UI+0x828 = DAT_0198695c
//!   / 640`) ; dans `19_011`, seule la fiche 0 (fond `30_001`, `word[28] = 3`)
//!   les porte (research/151) ;
//! - fermeture : `005e0850` enregistre `004d1858` par `006563b4` uniquement
//!   sur le bouton `17` (zone `18`, `168 × 71`). `00553e64` est la boucle de
//!   mise à jour par fiche (`word[7] != 0` appelle `005540c4`), pas un
//!   répartiteur de clic. `004d1858` → `004bcc38(UI, 0xb)` puis `004e7784`
//!   (second dialogue) avec `sfx_ui_confirm`.
//! - le canevas projeté sur l'écran (research/167) : `00743f98` fixe la
//!   hauteur logique (`0x280 = 640`, `0x300 = 768` ou `0x2d0 = 720` pour six
//!   résolutions) et en déduit la largeur, `w × H_log / h`. Le canevas couvre
//!   tout l'écran : `fit` par la hauteur, ni bande ni rognage (`0073f004`
//!   projette un rectangle logique par `DAT_01986954 / DAT_01986960` et
//!   `DAT_01986958 / DAT_0198695c`). Sur un écran 960 × 600 le canevas est
//!   donc 1024 × 640, et le fond du panneau y occupe `y 24 → 615` : la marge
//!   verticale est de 24 px en haut et 25 px en bas, pas les 4,5 px que
//!   donnerait un rognage. Le client applique la même formule
//!   (`w = screen[0] × 640 / screen[1]`, `Viewport::new([w, 640], screen)`).
//! - ce qui couvre le reste de l'écran (research/162) : rien de plus que
//!   `19_011` fiche 0. `005f68d0` (rendu de la pile des panneaux) range `0xb`
//!   dans le groupe `case 2, 5, …, 0xb, …` qui sort sans rectangle : aucun
//!   voile. Aucune autre fiche de `19_011` ne porte `word[28]` ; la fiche 14
//!   pointe `28_002` frame 85, de bornes nulles. Le fond `30_001` n'a qu'une
//!   frame (`783 × 591`, opaque) : la marge de 18 % en largeur et 7,7 % en
//!   hauteur est celle de l'image, et c'est la scène du village et la couche
//!   P0 (`19_000`) qui s'y voient — la pile les peint encore, `005f68d0`
//!   appelant `0055e500` pour le panneau `0` puis pour `0xb`.
//! - étoiles bleues (research/162) : les animations `24_001` 7 à 19 ne sont
//!   portées que par `19_094` fiche 2, `19_101` fiches 1 à 8 et `19_106`
//!   fiche 93 (panneaux `0x5e`, `0x65`, `0x6a`) ; `36_004` porte trois
//!   animations d'étoile bleue (9 : frames 23–41, 10 : 42–60, 11 : 61–79)
//!   qu'aucune fiche de `19_*.bin` ne cite. Les onze fiches 62 à 72 de
//!   `19_011` jouent `24_001` anims 2 à 6, frames 22/23/24, d'un blanc crème
//!   (`187, 187, 173`), et c'est tout ce que le panneau anime.
//!
//! - **mesure de la capture du propriétaire** (30 décembre, hors dépôt :
//!   `/tmp/pi-clipboard-7a5d70b3-2ebe-4644-8e81-99b7a28f09a2.png`,
//!   1914 × 1048, zone utile `x 25..1888` = 1863 × 1048, 16:9 ; `research/208`)
//!   — elle **prime sur la lecture du code**, et elle contredit le modèle :
//!   - le panneau, bordure blanche extérieure comprise, occupe `x 230..1684`,
//!     `y 364..1016`, soit **78,05 % × 62,21 %** de la zone utile, ancré en
//!     bas (haut à 34,73 %) — et non les 81,56 % × 92,34 % centrés que donne
//!     le facteur d'étirement de la fiche 0 (`783 / 960`, `591 / 640`) ; la
//!     scène du village et les étoiles ne sont donc pas sous un fond opaque
//!     de 92 % de la hauteur ;
//!   - son **intérieur est bleu `(41,172,255)`** sur `1424 × 605`
//!     (`x 245..1668`, `y 398..1002`) ; le (65,162,223) des notes
//!     précédentes était un artefact de masque trop large ;
//!   - **émetteur du bleu trouvé** : `FUN_0073de04` pose
//!     `FUN_00856608(0x3e23d70a, 0x3f2d9168, 0x3f800000)` = `(0,1598,
//!     0,6781, 1,0)` = **`(41, 172, 255)`** quand `UI+0x11fe8 == 0`, sinon
//!     `(0,8159, 0,8863, 0,2549)` = `(208, 226, 65)`. Elle trace une étoile à
//!     **huit** quads (quatre diagonales + quatre cardinales) de **côté égal au
//!     décalage** `f = 2 × DAT_019ac320 × f32[UI+0x11e50]`, `UI+0x11e50`
//!     valant `1,0` (deux écrivains, tous deux `0x3f800000`). La cible est un
//!     **widget** (`*obj = PTR_FUN_01935ae8` ; constructeur ligne 510990 du
//!     dump : teinte `+0x250/+0x254/+0x258`, centre `+0x264/+0x268`, pavé
//!     `+0x110` pour le halo, pavé `+0x128` pour le corps) : `FUN_00721d20`
//!     l'appelle soit quand deux mesures de position diffèrent de moins de
//!     `0x23` (35 px) **et** que la méthode virtuelle `+200` vaut `2`, soit
//!     quand le widget est `*(UI+0x710)` et que le bit 0 de
//!     `FUN_004954a4(UI, 7)` est posé.
//!     La couleur du pixel ne prouve pas l’origine du halo. Les étincelles
//!     de 24_001 restent blanches (captures à 400 et 760 ms, recherche 231).
//!   - au-dessus, le mot `LEVEL` (orange `(235,178,89)` à contour blanc) tient
//!     `x 565..1127`, `y 217..335` et le chiffre `x 1248..1349` : le bloc de
//!     titre est centré (`(28,99 + 71,07) / 2 = 50,03 %`) ;
//!   - cinq cartes blanches de `178 × 166` (`x 466..636`, pas de 202 px) sous
//!     le texte `Unlocked`, deux lignes de texte blanc, et le bouton vert
//!     `CONTINUE` (`x 757..1152`, `y 879..983`, 396 × 105, centré à 49,89 %) ;
//!   - **deux** étincelles blanches à quatre branches (`80 × 108` en haut à
//!     gauche du panneau, `58 × 94` entre les cartes) et non onze : les onze
//!     fiches 62 à 72 alternent entre animation et repos.
//!
//! - **lot `niveau-montee-etoiles` (`research/228`)** : `FUN_0073de04` trace
//!   **huit** quads (4 diagonales + 4 cardinales), la **taille du quad valant
//!   `f`** elle-même (même grandeur que le décalage, cf. ligne 276107 du dump),
//!   avec la texture globale `*(DAT_019ac2d8 + 0xb60)` ; `f32[UI+0x11e50]`
//!   vaut **1,0** (deux seuls écrivains, tous deux `0x3f800000`). Le seuil
//!   `0x23` de `FUN_00721d20` est un **seuil de distance en pixels** entre
//!   deux mesures de position, pas un renvoi de fiche `19_011` ni d'anim
//!   `36_004`. Restent ouverts `DAT_019ac320` et le fichier de `UI+0xb60` :
//!   rien n'est dessiné avant de les sourcer.
//!
//! U038 hors profil neuf du niveau 2, autres combinaisons de déblocages,
//! `MessageLevel_Generic_%i`, les drapeaux `UI+0xb34` et `UI+0xb18` (jamais
//! posés dans le dump), `UI+0x17f2`, `UI+0x11ff7`, `UI+0x11fff` et le
//! battement `UI+0xcd1` bit 1.
use super::*;

// Indices de fiches dans `19_011.bin`.
const BACKGROUND: usize = 0; // id 24, sprite 30_001 frame 0
const PLATE: usize = 9; // id 43, sprite 28_002 frame 183
const DECOR: usize = 14; // id 14, sprite 28_002 frame 85
const BUTTON: usize = 17; // id 57, sprite 28_000 frame 27
const ZONE: usize = 18; // zone 168 × 71 du bouton CONTINUE
const MESSAGE: usize = 23; // bandeau 795 × 103 du message de niveau
const ZONES: usize = 74; // nombre de fiches de la table

// 005e0850 cas 0xb : places des chiffres du niveau (sprite 36_004, frames 0
// à 9 = les chiffres 0..9 ; la fiche 4 porte le titre localisé).
const TITLE: usize = 4;
const DIGIT_SLOTS: [usize; 3] = [5, 6, 7];

/// Géométrie **mesurée** sur la capture du propriétaire du 30 décembre 2026
/// (`research/208`), hors dépôt : fractions de la zone utile 1863 × 1048
/// (`x 25..1888` de l'image 1914 × 1048), `[x0, y0, x1, y1]`, ± 0,3 % (± 5 px).
/// La mesure **prime** sur le modèle déduit du code (`stretch`, fiche 0).
#[cfg_attr(not(test), allow(dead_code))]
const MEASURED_PANEL: [f32; 4] = [0.110_04, 0.347_33, 0.890_50, 0.969_47];
/// Intérieur bleu `(41,172,255)` du panneau : `1424 × 605` aux pixels. Sa
/// teinte coïncide avec celle que pose `FUN_0073de04` (`0x3e23d70a`,
/// `0x3f2d9168`, `0x3f800000`), mais cet émetteur trace un **halo de widget**
/// (`research/228`) : la frame — et même l'émetteur — du fond restent inconnus.
#[cfg_attr(not(test), allow(dead_code))]
const MEASURED_BLUE_FILL: [f32; 4] = [0.118_09, 0.379_77, 0.881_91, 0.956_11];
/// Bloc du titre : mot `LEVEL` puis chiffre, même bande verticale `y 217..335`.
#[cfg_attr(not(test), allow(dead_code))]
const MEASURED_TITLE: [f32; 4] = [0.289_86, 0.207_06, 0.710_68, 0.319_66];
/// Zone verte visible et frame complète avec ombre (mesures 231).
const MEASURED_CONTINUE: [f32; 4] = [733. / 1863., 879. / 1048., 1128. / 1863., 983. / 1048.];
const BUTTON_FRAME: [f32; 4] = [731. / 1863., 879. / 1048., 1140. / 1863., 997. / 1048.];
/// Décor 30_001 extrapolé depuis les repères du cliché (231).
const SCENERY: [f32; 4] = [-128. / 1863., -101. / 1048., 1991. / 1863., 1163. / 1048.];
/// Cinq cartes blanches de `178 × 166`, première à `x 466..636`, `y 643..809`,
/// pas horizontal de 202 px (0,108 43) : `[x0, y0, x1, y1, pas]`.
#[cfg_attr(not(test), allow(dead_code))]
const MEASURED_CARDS: [f32; 5] = [0.236_72, 0.613_55, 0.327_96, 0.771_95, 0.108_43];
/// Étincelles blanches à quatre branches visibles : **deux**, pas onze.
#[cfg_attr(not(test), allow(dead_code))]
const MEASURED_SPARKLES: usize = 2;
/// Frames avec contour blanc recalées sur les glyphes du cliché (231).
const MEASURED_TITLE_WORD: [f32; 4] = [529. / 1863., 175. / 1048., 1116. / 1863., 347. / 1048.];
/// Chiffre du niveau (le 2 mesuré).
const MEASURED_TITLE_DIGIT: [f32; 4] = [1206. / 1863., 175. / 1048., 1343. / 1863., 347. / 1048.];

// 006ab62c lit les rectangles des fiches 2 et 3. 006ac30c rend x ET y
// dans s0 et s1 (recherche 231). Aucun placement tiré d'une image fixe.
struct Rising {
    pos: Vec2,
    velocity: Vec2,
    drift: f32,
    anim: usize,
    clock: u64,
}

struct Emitter {
    seed: u32,
    last: u64,
    remaining: i64,
    particles: Vec<Rising>,
}

impl Emitter {
    fn new(seed: u32) -> Self {
        Self {
            seed,
            last: 0,
            remaining: 500,
            particles: Vec::new(),
        } // 005f082c
    }

    // 007297f4 et 0072ac14, comme les marcheurs.
    fn draw_random(&mut self, n: u32) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed % 0x7fff_ffff) % n
    }

    fn emit(&mut self, row: &[i16], origin: Vec2, sign: f32) {
        // 006abe00, dans l'ordre des trois boucles du binaire.
        for (count, first, variants) in [(20, 19, 2), (20, 9, 3), (25, 12, 7)] {
            for _ in 0..count {
                let x = origin.x + self.draw_random(row[5] as u32) as f32;
                let y = origin.y + self.draw_random(row[6] as u32) as f32;
                let anim = first + self.draw_random(variants) as usize;
                let vx = sign * (5 + self.draw_random(5)) as f32;
                let vy = -((100 + self.draw_random(120)) as f32);
                self.particles.push(Rising {
                    pos: vec2(x, y),
                    velocity: vec2(vx, vy),
                    drift: sign,
                    anim,
                    clock: 0,
                });
            }
        }
    }

    fn update(&mut self, rows: &[Vec<i16>], width: i32, height: i32, elapsed: u64) {
        if elapsed < self.last {
            *self = Self::new(self.seed);
        }
        let dt = elapsed - self.last;
        if dt == 0 {
            return;
        }
        self.last = elapsed;
        // 006abda8 teste le signe avant de décrémenter.
        if self.remaining < 0 {
            // 005536bc et 00553938 ajustent les coordonnées avant 004db290.
            self.emit(&rows[2], anchor(rows, 2, width, height), 1.);
            self.emit(&rows[3], anchor(rows, 3, width, height), -1.);
            self.remaining = 4000;
        } else {
            self.remaining -= dt as i64;
        }
        // 006abbd0, la dérive est mise à jour avant la position.
        let seconds = dt as f32 / 1000.;
        self.particles.retain_mut(|p| {
            if p.pos.y < -50. {
                return false;
            }
            p.clock += (dt as f32 * (p.velocity.y / 160.).abs()) as u64;
            p.drift += p.drift.signum() * 5. * seconds;
            p.pos.x += seconds * (p.velocity.x + p.drift);
            p.pos.y += seconds * p.velocity.y;
            true
        });
    }
}

/// Étoiles bleues à quatre branches relevées sur la capture : les deux boîtes
/// des étincelles (`80 × 108` et `58 × 94`).
#[cfg_attr(not(test), allow(dead_code))]
const MEASURED_STARS: [[f32; 4]; MEASURED_SPARKLES] = [
    [0.136_88, 0.381_68, 0.179_82, 0.484_73],
    [0.333_33, 0.689_89, 0.364_46, 0.779_58],
];

/// Rectangle mesuré ramené en pixels de l'écran.
fn measured_px(band: [f32; 4], width: i32, height: i32) -> [f32; 4] {
    [
        band[0] * width as f32,
        band[1] * height as f32,
        band[2] * width as f32,
        band[3] * height as f32,
    ]
}

/// Boîte mesurée d'une fiche de `19_011.bin`, quand la capture la donne. La
/// mesure **remplace** le modèle déduit du code (`anchor`, `stretch`).
fn measured_box(row: usize, width: i32, height: i32) -> Option<[f32; 4]> {
    let band = match row {
        PLATE => MEASURED_PANEL,
        TITLE => MEASURED_TITLE_WORD,
        5 | 6 | 7 => MEASURED_TITLE_DIGIT,
        BACKGROUND => SCENERY,
        BUTTON => BUTTON_FRAME,
        ZONE => MEASURED_CONTINUE,
        _ => return None,
    };
    Some(measured_px(band, width, height))
}

/// Place et échelle qui amènent la frame `frame` du sprite dans `rect`.
fn fit_frame(header: &BspriteHeader, frame: usize, rect: [f32; 4]) -> Option<(Vec2, Vec2)> {
    let bounds = header.frames.get(frame)?.bounds?;
    let w = f32::from(bounds.w).max(1.);
    let h = f32::from(bounds.h).max(1.);
    let scale = vec2((rect[2] - rect[0]) / w, (rect[3] - rect[1]) / h);
    let offset = vec2(f32::from(bounds.x), f32::from(bounds.y));
    Some((vec2(rect[0], rect[1]) - offset * scale, scale))
}

/// Bleu mesuré (208). Les cadres des cartes viennent de Rewards.
fn paint_measured_backdrop(width: i32, height: i32, alpha: f32, unit: Vec2) {
    let bleu = measured_px(MEASURED_BLUE_FILL, width, height);
    draw_rectangle(
        bleu[0] * unit.x,
        bleu[1] * unit.y,
        (bleu[2] - bleu[0]) * unit.x,
        (bleu[3] - bleu[1]) * unit.y,
        Color::new(41. / 255., 172. / 255., 1., alpha),
    );
}

// 005e0850 cas 0xb : fiches éteintes à l'ouverture — 8 par `word[10] = 0`,
// 10, 12, 15, 19, 21 par `004cbf70(UI, 0xb, i)`, 11 et 16 par `word[7] = 0`.
const DISABLED: [usize; 8] = [8, 10, 11, 12, 15, 16, 19, 21];
// 005e0850 cas 0xb : la planche 9 reçoit la frame 0xb7 (0xb8 en monde dino).
const PLATE_FRAME: usize = 0xb7;
// Bras 565c88, cas 0x17 : `MessageLevel_%i` si le niveau est sous 0x6f, sinon
// `MessageLevel_Generic_%i` (index non établi, U038).
const LAST_NUMBERED_LEVEL: u32 = 0x6e;
// 00497640 cas 0xb pose UI+0x8f4 = 2, UI+0x8f8 = 0 ; 0055e500 calcule
// UI+0x81c = t / 350.0 (alpha appliqué au rendu jusqu'à t >= 351 ms).
const OPEN_FADE_MS: u64 = 350;
// 00553e64 : iVar7 < iVar4 * 0x28 (40 ms par unité de `aframe.time`).
const ANIM_TICK_MS: u64 = 40;

fn open_alpha(elapsed_ms: u64) -> f32 {
    (elapsed_ms as f32 / OPEN_FADE_MS as f32).clamp(0., 1.)
}

/// `00743f98` : le canevas logique du jeu. La hauteur logique est fixée
/// (`0x280 = 640`), sauf six résolutions où elle vaut `0x300 = 768`
/// (320 × …, 1024 × 768, 2048 × 1536, 2560 × 1800) ou `0x2d0 = 720`
/// (1024 × 720, 1280 × 960) ; la largeur logique est déduite du rapport de
/// l'écran, `w × H_log / h`. Le canevas couvre donc **tout** l'écran : c'est
/// un `fit` par la hauteur, sans bande et **sans rognage** — `0073f004`
/// (`glScissor`) projette un rectangle logique par `DAT_01986954 /
/// DAT_01986960` en X et `DAT_01986958 / DAT_0198695c` en Y, l'inverse exact.
/// Le client applique la même formule (`w = screen[0] × 640 / screen[1]`,
/// `Viewport::new([w, 640], screen)`), au cas `H_log = 640` près ; aux six
/// résolutions spéciales la part couverte par une fiche étirée est la même
/// (`research/155` §1.2, `research/167` §1.3).
#[cfg_attr(not(test), allow(dead_code))]
fn logical_canvas(width: i32, height: i32) -> (i32, i32) {
    let logical_height = match (width, height) {
        (0x140, _) | (0x400, 0x300) | (0x800, 0x600) | (0xa00, 0x708) => 0x300,
        (0x400, 0x2d0) | (0x500, 0x3c0) => 0x2d0,
        _ => 0x280,
    };
    if height == 0 {
        return (0, logical_height);
    }
    let logical_width = (width as f32 * (logical_height as f32 / height as f32)) as i32;
    (logical_width, logical_height)
}

/// `DAT_019860d0`, posé une fois à l'initialisation (004a62…, ligne 240879) :
/// `0,5` si le plus petit côté du canevas logique (`DAT_01986960` /
/// `DAT_0198695c`) est sous `0x141`, `2,0` si le plus grand dépasse `0x7ff`,
/// `1,0` sinon. `0054313c` divise chaque facteur d'étirement par cette valeur.
fn stretch_divisor(width: i32, height: i32) -> f32 {
    if width.min(height) < 0x141 {
        0.5
    } else if width.max(height) > 0x7ff {
        2.
    } else {
        1.
    }
}

/// `0054313c` : `word[28]` bit 0 étire le sprite sur la largeur logique
/// (`UI+0x824 = DAT_01986960 / 960`), bit 1 sur la hauteur logique
/// (`UI+0x828 = DAT_0198695c / 640`). Les deux quotients sont divisés par
/// `DAT_019860d0`. Dans `19_011`, seule la fiche 0 (fond `30_001`,
/// `word[28] = 3`) porte ces bits : l'image fait toujours `783 / 960` de la
/// largeur logique et `591 / 640` de la hauteur (81,56 % × 92,34 %), quelle
/// que soit la résolution, hors profils compact et très large.
fn stretch(rows: &[Vec<i16>], i: usize, width: i32, height: i32) -> Vec2 {
    let flags = rows[i][28];
    let divisor = stretch_divisor(width, height);
    vec2(
        if flags & 1 != 0 {
            width as f32 / 960. / divisor
        } else {
            1.
        },
        if flags & 2 != 0 {
            height as f32 / 640. / divisor
        } else {
            1.
        },
    )
}

/// 00553e64 : avance dans `header.anims[anim]` en boucle (40 ms / unité).
fn anim_frame(header: &BspriteHeader, anim: usize, elapsed_ms: u64) -> Option<usize> {
    frame_at_tick(header, anim, elapsed_ms, ANIM_TICK_MS)
}

fn frame_at_tick(header: &BspriteHeader, anim: usize, elapsed_ms: u64, tick: u64) -> Option<usize> {
    let a = header.anims.get(anim)?;
    let count = usize::from(a.aframe_count);
    let start = usize::from(a.first_aframe);
    let aframes = header.aframes.get(start..start + count)?;
    if aframes.is_empty() {
        return None;
    }
    let total: u64 = aframes.iter().map(|af| u64::from(af.time) * tick).sum();
    if total == 0 {
        return Some(reborn_formats::bsprite::aframe_index(&aframes[0]));
    }
    let mut cursor = elapsed_ms % total;
    for af in aframes {
        let dur = u64::from(af.time) * tick;
        if cursor < dur {
            return Some(reborn_formats::bsprite::aframe_index(af));
        }
        cursor -= dur;
    }
    Some(reborn_formats::bsprite::aframe_index(&aframes[0]))
}

/// Frames qu'une animation fait réellement dessiner, dans l'ordre de ses
/// aframes (`00553e64`). Les frames sans aire (bornes nulles, aucun fmodule —
/// le repos de `24_001` anims 2 à 6, frame 5) sont dessinées par le client
/// comme un vide : elles ne sont pas chargées, car `Sprite::load` refuse une
/// frame sans bornes, ce qui rendait tout le panneau 0xb indisponible.
fn anim_frames(header: &BspriteHeader, anim: usize) -> Vec<usize> {
    let Some(a) = header.anims.get(anim) else {
        return Vec::new();
    };
    let start = usize::from(a.first_aframe);
    let end = start + usize::from(a.aframe_count);
    let Some(aframes) = header.aframes.get(start..end) else {
        return Vec::new();
    };
    aframes
        .iter()
        .map(reborn_formats::bsprite::aframe_index)
        .filter(|idx| {
            header
                .frames
                .get(*idx)
                .and_then(|f| f.bounds)
                .is_some_and(|b| b.w != 0 && b.h != 0)
        })
        .collect()
}

/// Dessin d'une frame de `Sprite` avec l'alpha d'ouverture (`UI+0x81c`).
fn draw_sprite_alpha(sprite: &Sprite, index: usize, pos: Vec2, scale: Vec2, alpha: f32) {
    draw_sprite_tinted(sprite, index, pos, scale, alpha, [1.; 3]);
}

/// Dessin d'une frame de `Sprite` teintée : les étincelles du panneau `0xb`
/// sont bleues `(41, 172, 255)`, le reste blanc.
fn draw_sprite_tinted(
    sprite: &Sprite,
    index: usize,
    pos: Vec2,
    scale: Vec2,
    alpha: f32,
    rgb: [f32; 3],
) {
    let Some(frame) = sprite.header.frames.get(index) else {
        return;
    };
    let start = frame.first_fmodule as usize;
    let tint = Color::new(rgb[0], rgb[1], rgb[2], alpha);
    for fm in &sprite.header.fmodules[start..start + frame.fmodule_count as usize] {
        match sprite.header.modules[fmodule_index(fm)] {
            Module::Image { x, y, w, h } => {
                let p = pos + scale * vec2(f32::from(fm.x), f32::from(fm.y));
                draw_texture_ex(
                    &sprite.texture,
                    p.x,
                    p.y,
                    tint,
                    DrawTextureParams {
                        source: Some(Rect::new(x as f32, y as f32, w as f32, h as f32)),
                        dest_size: Some(scale * vec2(w as f32, h as f32)),
                        flip_x: fm.flags & 1 != 0,
                        flip_y: fm.flags & 2 != 0,
                        ..Default::default()
                    },
                );
            }
            Module::FillRect { color, w, h } => {
                let [a, r, g, b] = color.to_be_bytes();
                let p = pos + scale * vec2(f32::from(fm.x), f32::from(fm.y));
                draw_rectangle(
                    p.x,
                    p.y,
                    scale.x * w as f32,
                    scale.y * h as f32,
                    Color::from_rgba(r, g, b, (f32::from(a) * alpha) as u8),
                );
            }
            Module::Marker { .. } => {}
            _ => {}
        }
    }
}

/// Texte dessiné par le bras `565c88` sur une fiche de type 7.
enum Text {
    /// Fiche 18 : `MainContinue`, le libellé du bouton.
    Continue,
    /// Fiche 23 : `MessageLevel_<niveau>`.
    Level,
}

/// Un élément de la composition, dans l'ordre de la table.
enum Piece {
    /// Sprite d'une fiche de type 1 : `slot` dans `sprites`, `frame` de la
    /// fiche (`word[6]`), `anim` optionnel (`word[7] >= 0`, joué par 00553e64).
    Image {
        row: usize,
        slot: usize,
        frame: usize,
        anim: Option<usize>,
    },
    /// Chiffre du niveau : `place` dans `DIGIT_SLOTS` (0 centaines, 1
    /// dizaines, 2 unités). La frame n'est pas dans la table : `005e0850`
    /// cas 0xb la pose à l'ouverture, donc elle se recalcule à chaque dessin.
    Digit {
        row: usize,
        slot: usize,
        place: usize,
    },
    /// Texte centré d'une fiche de type 7.
    Label { row: usize, text: Text },
}

/// `005e0850` cas 0xb : frame de chaque place de chiffre pour un niveau.
/// `None` = place éteinte par `word[10] = 0`. Le niveau 2 ne pose qu'un
/// chiffre (place 1) ; la valeur `level / 100` d'un niveau à quatre chiffres
/// n'est plus une frame de chiffre (36_004 n'en a que 0 à 9) : la place
/// reste alors éteinte plutôt que de sortir de l'atlas.
fn digit_frames(level: u32) -> [Option<usize>; 3] {
    let frame = |value: u32| usize::try_from(value).ok().filter(|f| *f < 10);
    if level < 10 {
        [None, frame(level % 10), None]
    } else if level < 100 {
        [frame(level / 10), frame(level % 10), None]
    } else {
        [
            frame(level / 100),
            frame((level / 10) % 10),
            frame(level % 10),
        ]
    }
}

// 005eff4c, langues acceptées par Hud::load (research/132).
fn title_frame(language: u8) -> Option<i16> {
    [11, 80, 81, 83, 82].get(usize::from(language)).copied()
}

// 005e0850, branche commune EN à ES. 0078b830 mesure aussi la frame 1
// pour l'espace entre le titre et le premier chiffre visible.
fn title_positions(
    width: i32,
    title: usize,
    digits: [Option<usize>; 3],
    measure: impl Fn(usize) -> Option<i32>,
) -> Option<[i32; 4]> {
    let prefix = measure(title)? + measure(1)?;
    let mut advances = [0; 3];
    for (advance, frame) in advances.iter_mut().zip(digits) {
        if let Some(frame) = frame {
            *advance = measure(frame)?;
        }
    }
    let left = width / 2 - (prefix + advances.iter().sum::<i32>()) / 2;
    let first = left + prefix;
    Some([
        left,
        first,
        first + advances[0],
        first + advances[0] + advances[1],
    ])
}

/// 0055332c → 00553678 → 005536bc, échelle logique 1. Les fiches
/// enfants héritent du déplacement du fond (0165b7a0, recherche 138).
fn anchor(rows: &[Vec<i16>], i: usize, width: i32, height: i32) -> Vec2 {
    let row = &rows[i];
    let parent = match row[0] {
        1 => row[27],
        7 => row[11],
        _ => 0,
    };
    let base = if parent > 0 {
        rows.iter()
            .find(|r| r[1] == parent)
            .unwrap_or(&rows[BACKGROUND])
    } else {
        row
    };
    let (flags, proportional) = match base[0] {
        1 => (base[26], base[28]),
        7 => (base[10], base[12]),
        _ => (0, 0),
    };
    let delta = |value: i16, screen: i32, reference: i32, bit: i16| {
        let v = i32::from(value);
        if flags & bit != 0 {
            v * screen / reference - v
        } else if flags & (bit << 1) != 0 {
            screen - reference
        } else if proportional & (if bit == 1 { 1 } else { 2 }) != 0 {
            v * screen / reference - v
        } else {
            0
        }
    };
    vec2(
        f32::from(row[2]) + delta(base[2], width, 960, 1) as f32,
        f32::from(row[3]) + delta(base[3], height, 640, 4) as f32,
    )
}

/// `005e0850` cas 0xb : les fiches réellement affichées après l'init.
fn shown(rows: &[Vec<i16>], i: usize) -> bool {
    if DISABLED.contains(&i) {
        return false;
    }
    // 005e0850 cas 0xb active la zone CONTINUE (fiche 18, `word[7] = 1`) et
    // 004e3c54(UI, 0xb, 0x11) rallume le bouton (fiche 17, `word[10] = 1`).
    if matches!(i, ZONE | BUTTON | PLATE | DECOR) {
        return true;
    }
    match rows[i][0] {
        1 => rows[i][10] != 0,
        7 => rows[i][7] != 0,
        _ => false,
    }
}

/// `005e0850` cas `0xb` : seul le bouton CONTINUE (fiche 18, `168 × 71`)
/// reçoit le callback de fermeture `004d1858` via `006563b4`.
fn clickable(rows: &[Vec<i16>], i: usize) -> bool {
    i == ZONE && rows[i][0] == 7 && shown(rows, i)
}

/// Disposition des cases récompenses/déblocages dans `005e0850` cas `0xb`
/// (`0x5ea404..0x5eff4c`). `unlocks` = `(UI+0x1d60 - UI+0x1d58) / 8` (0..=4),
/// `has_feature` = `UI+0xb08 != 0`.
#[derive(Debug, PartialEq, Eq)]
struct SlotLayout {
    first_border: usize,
    count: usize,
    half_shift: bool,
    reward_labels: [usize; 2],
    unlock_callbacks: bool,
}

fn slot_layout(
    unlocks: usize,
    has_feature: bool,
    level: u32,
    state_954: i32,
) -> Option<SlotLayout> {
    if unlocks > 4 {
        return None;
    }
    let count = 2 + unlocks + usize::from(has_feature);
    let (first_border, half_shift, reward_labels) = match count {
        2 => (28, true, [52, 54]),
        3 => (28, false, [52, 54]),
        4 => (27, true, [50, 52]),
        5 => (27, false, [50, 52]),
        6 => (26, true, [48, 50]),
        7 => (26, false, [48, 50]),
        _ => return None,
    };
    Some(SlotLayout {
        first_border,
        count,
        half_shift,
        reward_labels,
        unlock_callbacks: level > 2 && state_954 < 1,
    })
}

/// Une frame sans aire (bornes nulles) ne dessine rien : la fiche 14 du
/// panneau 0xb pointe la frame 85 du sprite 28_002, vide.
fn frame_has_area(cache: &Path, id: i16, frame: usize) -> bool {
    let name = format!("{}_{:03}", 24 + 2 * (id / 100), id % 100);
    let Some(header) = load_header(cache, &name) else {
        return false;
    };
    header
        .frames
        .get(frame)
        .and_then(|f| f.bounds)
        .is_some_and(|b| b.h != 0)
}

/// Composition du panneau dans l'ordre de la table, et zones cliquables.
/// Fonction pure : testable sans cache.
fn compose(rows: &[Vec<i16>]) -> (Vec<Piece>, Vec<usize>) {
    let mut pieces = Vec::new();
    let mut zones = Vec::new();
    let mut ids: Vec<i16> = Vec::new();
    for i in 0..rows.len() {
        if clickable(rows, i) {
            zones.push(i);
        }
        if !shown(rows, i) {
            continue;
        }
        match rows[i][0] {
            1 => {
                let id = rows[i][5];
                let slot = match ids.iter().position(|s| *s == id) {
                    Some(slot) => slot,
                    None => {
                        ids.push(id);
                        ids.len() - 1
                    }
                };
                match DIGIT_SLOTS.iter().position(|r| *r == i) {
                    Some(place) => pieces.push(Piece::Digit {
                        row: i,
                        slot,
                        place,
                    }),
                    None => pieces.push(Piece::Image {
                        row: i,
                        slot,
                        frame: rows[i][6].max(0) as usize,
                        anim: usize::try_from(rows[i][7]).ok(),
                    }),
                }
            }
            7 => {
                let text = match i {
                    ZONE => Text::Continue,
                    MESSAGE => Text::Level,
                    _ => continue,
                };
                pieces.push(Piece::Label { row: i, text });
            }
            _ => {}
        }
    }
    (pieces, zones)
}

// 00526f88 et arrondi positif de 00530b04, recherche 260.
pub(super) fn prize(level: u32, get: impl Fn(u32) -> Option<f32>) -> Option<[i32; 2]> {
    let every = get(844)? as u32;
    let key = if every != 0 && level.is_multiple_of(every) {
        843
    } else if level as f32 >= get(1010)? {
        1011
    } else if level as f32 >= get(1008)? {
        1009
    } else {
        1007
    };
    let raw =
        (level.min(LAST_NUMBERED_LEVEL) as f32 / get(845)?).powf(1. / (1. - get(846)?)) as f64;
    if !raw.is_finite() || raw < 0. {
        return None;
    }
    let unit = if raw <= 100. {
        10.
    } else if raw <= 1000. {
        100.
    } else if raw <= 100000. {
        1000.
    } else if raw <= 1000000. {
        10000.
    } else {
        100000.
    };
    Some([get(key)? as i32, ((raw / unit).round() * unit) as i32])
}

// 00543434, param_12 impair. Le décalage se calcule sur le rectangle
// 0078baac, qui peut différer des limites de la frame.
struct Icon {
    sprite: Sprite,
    frame: usize,
    shift: Vec2,
    size: Vec2,
}

impl Icon {
    fn new(sprite: Sprite, frame: usize, model: bool) -> Option<Self> {
        let header = &sprite.header;
        let f = header.frames.get(frame)?;
        let start = usize::from(f.first_fmodule);
        for module in header
            .fmodules
            .get(start..start + usize::from(f.fmodule_count))?
        {
            header.modules.get(fmodule_index(module))?;
        }
        let second = model && f.rect_count > 1;
        let start: usize = header.frames[..frame]
            .iter()
            .map(|f| usize::from(f.rect_count))
            .sum();
        let rect = (f.rect_count > 0)
            .then(|| header.rects.get(start + usize::from(second)))
            .flatten();
        let axis = |x: i16, w: u16| {
            let half = i32::from(w) >> 1;
            (if x < 0 {
                -i32::from(x) - half
            } else {
                i32::from(x) + half
            }) as f32
        };
        let shift = rect.map_or(Vec2::ZERO, |r| vec2(axis(r.x, r.w), axis(r.y, r.h)));
        let bounds = if second { rect? } else { &f.bounds? };
        let size = vec2(bounds.w.into(), bounds.h.into());
        if size.min_element() <= 0. {
            return None;
        }
        Some(Self {
            sprite,
            frame,
            shift,
            size,
        })
    }

    fn model(cache: &Path, m: &reborn_formats::tables::ElementDef) -> Option<Self> {
        // 005c0d24 (animal), 005c97c4 et 005cc258 (monde 0).
        let (id, anim) = if m.type_ == 0 {
            (m.v12c, m.v12e.checked_add(2)?)
        } else {
            (m.sprite_id, m.anim)
        };
        let sprite = Self::environment(cache, id)?;
        let header = &sprite.header;
        let animation = header.anims.get(usize::from(anim))?;
        if animation.aframe_count == 0 {
            return None;
        }
        let frame = reborn_formats::bsprite::aframe_index(
            header.aframes.get(usize::from(animation.first_aframe))?,
        );
        Self::new(sprite, frame, true)
    }

    fn environment(cache: &Path, id: u16) -> Option<Sprite> {
        let file = reborn_formats::tables::sprite_archive(id)?;
        let name = file.strip_suffix(".bin")?;
        let name = if cache.join("meta").join(&file).is_file() {
            name.to_owned()
        } else {
            name.replacen('_', ".pak_", 1)
        };
        let header = load_header(cache, &name)?;
        Some(Sprite {
            header,
            texture: load_texture(&cache.join(format!("textures/{name}.png")))?,
            extra_flags: reborn_formats::bsprite::parse_bsprite_extra_flags(
                &std::fs::read(cache.join(format!("meta/{name}.bin"))).ok()?,
            )?,
        })
    }
}

struct Rewards {
    borders: Sprite,
    icons: Vec<Option<Icon>>,
    layout: SlotLayout,
    frames: Vec<usize>,
    labels: [String; 3],
}

impl Rewards {
    fn load(cache: &Path, lang: &LoadedLang, rows: &[Vec<i16>], level: u32) -> Option<Self> {
        use reborn_formats::tables;
        let read = |i: u8| std::fs::read(cache.join(format!("tables/21_{i:03}.bin"))).ok();
        let values = tables::parse_indexed_floats(&read(0)?)?;
        let [nuts, coins] = prize(level, |i| {
            values.iter().find(|v| v.index == i).map(|v| v.value)
        })?;
        let models = tables::parse_elements(&read(1)?)?;
        let offers = tables::parse_shop_entries(&read(2)?)?;
        let rank = u16::try_from(level).ok()?;
        let acorn = match nuts {
            ..=1 => 0x62,
            2..=5 => 0x8a,
            _ => 0x8b,
        };
        let mut icons = vec![
            Icon::new(Sprite::load(cache, 0, &[acorn])?, acorn, false),
            Icon::new(Sprite::load(cache, 0, &[0xd])?, 0xd, false),
        ];
        let mut frames = vec![0x207; 2];
        // 00553c5c, hors pression.
        let border = |worlds: &[u16]| match (worlds.contains(&0), worlds.contains(&1)) {
            (true, true) => Some(500),
            (true, false) => Some(0x1f2),
            (false, true) => Some(499),
            _ => None,
        };
        // 006b0210 et 006b0450.
        for section in 0..=2 {
            for (model, _) in
                reborn_core::shop::market_catalog(
                    &models,
                    &offers,
                    &values,
                    rank,
                    section,
                    &|_| true,
                )?
                    .into_iter()
                    .filter(|(_, offer)| offer.category == rank)
                    .take(if section == 2 { 2 } else { 1 })
            {
                icons.push(Icon::model(cache, model));
                frames.push(border(&model.list_a)?);
            }
        }
        let feature = reborn_formats::tables_extra::parse_21_018(&read(18)?)?
            .into_iter()
            .find(|f| f.fields[3] == rank);
        let layout = slot_layout(icons.len() - 2, feature.is_some(), level, 0)?;
        if let Some(f) = feature {
            let [id, _, frame, _] = f.fields;
            let frame = usize::from(frame);
            let sprite = match f.category.as_str() {
                "UI" => Sprite::load(cache, i16::try_from(id).ok()?, &[frame]),
                "Environment" => Icon::environment(cache, id),
                _ => None,
            };
            icons.push(sprite.and_then(|s| Icon::new(s, frame, true)));
            frames.push(border(&f.values)?);
        }
        if rows[26..=32].iter().any(|r| r[0] != 1 || r[5] != 4)
            || rows[47..=61].iter().any(|r| r[0] != 7)
        {
            return None;
        }
        Some(Self {
            borders: Sprite::load(cache, rows[27][5], &frames)?,
            frames,
            layout,
            icons,
            // 005b4644, 005b25c0 (01660e6a) et 005ac3a4.
            labels: [
                format!("x{nuts}"),
                format!("x{coins}"),
                lang.get("MessageLevelUpUnlock")?.to_owned(),
            ],
        })
    }

    fn draw(
        &self,
        rows: &[Vec<i16>],
        unit: Vec2,
        alpha: f32,
        origin: impl Fn(usize) -> Vec2,
        label: impl Fn(&str, Vec2),
    ) {
        // 005e0850 cas 0xb, matrice de research/141.
        let shift = if self.layout.half_shift {
            vec2(f32::from((rows[49][2] - rows[47][2]) / 2), 0.)
        } else {
            Vec2::ZERO
        };
        let center =
            |i: usize| origin(i) + (vec2(rows[i][5].into(), rows[i][6].into()) * 0.5).trunc();
        for (i, &frame) in self.frames.iter().enumerate() {
            draw_sprite_alpha(
                &self.borders,
                frame,
                (origin(self.layout.first_border + i) + shift) * unit,
                unit,
                alpha,
            );
        }
        for (i, icon) in self.icons.iter().enumerate() {
            if let Some(icon) = icon {
                let index = self.layout.reward_labels[0] - 1 + 2 * i;
                let row = &rows[index];
                let size = vec2(row[5].into(), row[6].into());
                let scale = (size / icon.size).min_element().min(1.);
                draw_sprite_alpha(
                    &icon.sprite,
                    icon.frame,
                    (center(index) + shift + icon.shift * scale) * unit,
                    unit * scale,
                    alpha,
                );
            }
            if let Some(&index) = self.layout.reward_labels.get(i) {
                label(&self.labels[i], center(index) + shift);
            }
        }
        if self.layout.count > 2 {
            label(&self.labels[2], center(61));
        }
    }
}

pub(in crate::loading) struct LevelUp {
    emitter: std::cell::RefCell<Emitter>,
    rewards: std::cell::RefCell<Option<Rewards>>,
    number: Option<String>,
    rows: Vec<Vec<i16>>,
    sprites: Vec<Sprite>,
    pieces: Vec<Piece>,
    /// Fiches de type 7 cliquables (`word[7] != 0`).
    zones: Vec<usize>,
    /// `MessageLevel_<n>` du cache local, indexée par niveau.
    messages: Vec<Option<String>>,
    continue_label: String,
}

impl LevelUp {
    pub(super) fn refresh(&self, cache: &Path, lang: &LoadedLang, level: u32) {
        self.rewards
            .replace(Rewards::load(cache, lang, &self.rows, level));
        let seed = self.emitter.borrow().seed;
        self.emitter.replace(Emitter::new(seed));
    }
    pub(in crate::loading) fn load(cache: &Path, language: u8, lang: &LoadedLang) -> Option<Self> {
        let mut rows = records(&std::fs::read(cache.join("blobs/19_011.bin")).ok()?)?;
        if rows.len() != ZONES
            || rows[2..=3]
                .iter()
                .any(|r| r.len() < 7 || r[5] <= 0 || r[6] <= 0)
        {
            return None;
        }
        // Garde de forme, comme `check_panel` pour 19_000 : fond, planche,
        // décor, bouton, message et zone aux valeurs attendues.
        for i in [BACKGROUND, PLATE, DECOR, BUTTON, MESSAGE, ZONE] {
            let len = if rows[i][0] == 1 { 30 } else { 16 };
            if rows[i].len() != len {
                return None;
            }
        }
        if rows[BACKGROUND][1] != 24
            || rows[BACKGROUND][5] != 301
            || rows[PLATE][5] != 202
            || rows[PLATE][6] as usize != PLATE_FRAME
            || rows[DECOR][5] != 202
            || rows[BUTTON][5] != 200
            || rows[MESSAGE][5] != 795
            || rows[ZONE][5] != 168
            || rows[ZONE][6] != 71
        {
            return None;
        }
        if rows[TITLE..=7].iter().any(|r| r[0] != 1 || r[5] != 604) {
            return None;
        }
        rows[TITLE][6] = title_frame(language)?;
        let (mut pieces, zones) = compose(&rows);
        // Une image sans aire n'est pas dessinée (fiche 14 : frame vide).
        pieces.retain(|piece| match piece {
            Piece::Image { row: TITLE, .. } => true,
            Piece::Image { row, frame, .. } => frame_has_area(cache, rows[*row][5], *frame),
            Piece::Digit { .. } | Piece::Label { .. } => true,
        });
        // Les sprites se chargent une fois par identifiant, avec toutes les
        // frames que la composition emploie ; les places de chiffres portent
        // les dix frames 0 à 9, l'une d'elles étant choisie au dessin.
        let slots = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Image { slot, .. } | Piece::Digit { slot, .. } => Some(*slot),
                Piece::Label { .. } => None,
            })
            .max()
            .map_or(0, |m| m + 1);
        let mut ids = vec![0i16; slots];
        let mut frames: Vec<Vec<usize>> = vec![Vec::new(); slots];
        for piece in &pieces {
            match piece {
                Piece::Image {
                    row,
                    slot,
                    frame,
                    anim,
                } => {
                    ids[*slot] = rows[*row][5];
                    if !frames[*slot].contains(frame) {
                        frames[*slot].push(*frame);
                    }
                    if let Some(anim) = anim {
                        let id = rows[*row][5];
                        let name = format!("{}_{:03}", 24 + 2 * (id / 100), id % 100);
                        if let Some(header) = load_header(cache, &name) {
                            for idx in anim_frames(&header, *anim) {
                                if !frames[*slot].contains(&idx) {
                                    frames[*slot].push(idx);
                                }
                            }
                        }
                    }
                }
                Piece::Digit { row, slot, .. } => {
                    ids[*slot] = rows[*row][5];
                    for digit in 0..10 {
                        if !frames[*slot].contains(&digit) {
                            frames[*slot].push(digit);
                        }
                    }
                    // Les étoiles bleues du fond partagent la planche des
                    // chiffres (`36_004`) : trois groupes de 006abe00.
                    let id = rows[*row][5];
                    let name = format!("{}_{:03}", 24 + 2 * (id / 100), id % 100);
                    if let Some(header) = load_header(cache, &name) {
                        for anim in 9..=20 {
                            for idx in anim_frames(&header, anim) {
                                if !frames[*slot].contains(&idx) {
                                    frames[*slot].push(idx);
                                }
                            }
                        }
                    }
                }
                Piece::Label { .. } => {}
            }
        }
        let mut sprites = Vec::with_capacity(slots);
        for (id, frames) in ids.iter().zip(&frames) {
            sprites.push(Sprite::load(cache, *id, frames)?);
        }
        let mut messages = vec![None; LAST_NUMBERED_LEVEL as usize + 1];
        for (key, text) in &lang.entries {
            let Some(rest) = key.strip_prefix("MessageLevel_") else {
                continue;
            };
            let Ok(level) = rest.parse::<u32>() else {
                continue;
            };
            if (1..=LAST_NUMBERED_LEVEL).contains(&level) {
                messages[level as usize] = Some(text.clone());
            }
        }
        Some(Self {
            // 00729820, flux local comme dans walkers.rs.
            emitter: std::cell::RefCell::new(Emitter::new(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()?
                    .as_millis() as u32,
            )),
            rewards: std::cell::RefCell::new(Rewards::load(cache, lang, &rows, 2)),
            number: lang.get("MessageLevel_Number").map(str::to_owned),
            rows,
            sprites,
            pieces,
            zones,
            messages,
            continue_label: lang.get("MainContinue")?.to_owned(),
        })
    }

    /// Commande de fermeture : n'importe laquelle des zones cliquables
    /// (`00553e64` → `005540c4`), dont la zone 168 × 71 du bouton CONTINUE.
    pub(in crate::loading) fn hit(&self, point: Vec2, width: i32, height: i32) -> bool {
        self.zones.iter().any(|i| {
            let row = &self.rows[*i];
            // Zone mesurée du bouton CONTINUE quand la capture la donne.
            if let Some(rect) = measured_box(*i, width, height) {
                return point.x >= rect[0]
                    && point.y >= rect[1]
                    && point.x <= rect[2]
                    && point.y <= rect[3];
            }
            let origin = anchor(&self.rows, *i, width, height);
            let delta = point - origin;
            delta.x >= 0.
                && delta.y >= 0.
                && delta.x <= f32::from(row[5])
                && delta.y <= f32::from(row[6])
        })
    }

    /// Sprites de type 1 et textes de type 7, dans l'ordre de la table :
    /// boucle par fiche du bloc UI, bras `563060` et `565c88`.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::loading) fn draw(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        width: i32,
        height: i32,
        level: u32,
        space: f32,
        line_height: f32,
        elapsed_ms: u64,
    ) {
        let alpha = open_alpha(elapsed_ms);
        let font = Font::new(
            Atlas {
                id: 2,
                header: &screen.font_header,
            },
            screen.mapping.as_deref(),
            &screen.advances,
            space,
            line_height,
        );
        let digits = digit_frames(level);
        let mut positions = None;
        let origin = |i| anchor(&self.rows, i, width, height);
        let label = |content: &str, center: Vec2| {
            text_layer(
                screen,
                view,
                &screen.font_atlas,
                &font,
                content,
                center + vec2(0., baseline(&screen.font_header, 1.)),
                1.,
            )
        };
        let split = self.pieces.partition_point(|p| match p {
            Piece::Image { row, .. } | Piece::Digit { row, .. } | Piece::Label { row, .. } => {
                *row < 25
            }
        });
        let paint = |piece: &Piece, positions: &mut Option<[i32; 4]>| {
            match piece {
                Piece::Image {
                    row,
                    slot,
                    frame,
                    anim,
                } => {
                    let drawn_frame = anim
                        .and_then(|a| anim_frame(&self.sprites[*slot].header, a, elapsed_ms))
                        .unwrap_or(*frame);
                    let header = &self.sprites[*slot].header;
                    // La mesure prime sur le modèle (`research/208`).
                    if let Some((pos, scale)) = measured_box(*row, width, height)
                        .filter(|_| level < 10 || !matches!(*row, 4..=7))
                        .and_then(|rect| fit_frame(header, drawn_frame, rect))
                    {
                        // La mesure est en pixels logiques (`width` × `height`) ;
                        // le dessin attend des pixels écran, comme le chemin
                        // modèle qui fait `pos * unit` et `unit * stretch`.
                        draw_sprite_alpha(
                            &self.sprites[*slot],
                            drawn_frame,
                            pos * unit,
                            scale * unit,
                            alpha,
                        );
                        return;
                    }
                    let mut pos = origin(*row);
                    if *row == TITLE {
                        *positions = title_positions(width, *frame, digits, |i| {
                            Some(i32::from(header.frames.get(i)?.bounds?.w))
                        });
                        let Some(xs) = *positions else { return };
                        pos.x = xs[0] as f32;
                    }
                    let scale = unit * stretch(&self.rows, *row, width, height);
                    draw_sprite_alpha(&self.sprites[*slot], drawn_frame, pos * unit, scale, alpha);
                }
                // 005e0850 cas 0xb : la frame du chiffre vient du niveau, et
                // la place reste éteinte quand le niveau n'a pas ce chiffre.
                Piece::Digit { row, slot, place } => {
                    let Some(frame) = digits[*place] else {
                        return;
                    };
                    let header = &self.sprites[*slot].header;
                    if let Some((pos, scale)) = measured_box(*row, width, height)
                        .filter(|_| level < 10 || !matches!(*row, 4..=7))
                        .and_then(|rect| fit_frame(header, frame, rect))
                    {
                        draw_sprite_alpha(
                            &self.sprites[*slot],
                            frame,
                            pos * unit,
                            scale * unit,
                            alpha,
                        );
                        return;
                    }
                    let Some(xs) = *positions else { return };
                    let pos = vec2(xs[*place + 1] as f32, origin(*row).y);
                    let scale = unit * stretch(&self.rows, *row, width, height);
                    draw_sprite_alpha(&self.sprites[*slot], frame, pos * unit, scale, alpha);
                }
                Piece::Label { row, text } => {
                    // Le texte est centré sur la fiche : x + w/2, y + h/2.
                    let row_data = &self.rows[*row];
                    let center =
                        origin(*row) + vec2((row_data[5] / 2).into(), (row_data[6] / 2).into());
                    let content = match text {
                        Text::Continue => Some(self.continue_label.as_str()),
                        Text::Level => self
                            .messages
                            .get(level as usize)
                            .and_then(|text| text.as_deref()),
                    };
                    if let Some(content) = content {
                        if matches!(text, Text::Continue) {
                            let [x, y, r, b] = measured_px(MEASURED_CONTINUE, width, height);
                            label(content, vec2((x + r) / 2., (y + b) / 2.));
                        } else {
                            label(content, center);
                        }
                    }
                }
            }
        };
        let scenery = |piece: &Piece| {
            matches!(
                piece,
                Piece::Image {
                    row: BACKGROUND,
                    ..
                }
            )
        };
        for piece in &self.pieces[..split] {
            if scenery(piece) {
                paint(piece, &mut positions);
            }
        }
        // 005b74d8 → 006ac1d8. Le lecteur 00856494 démarre à échelle
        // unité avec 33 ms par unité de durée (+0x30, 008568e8).
        if let Some(slot) = self.pieces.iter().find_map(|piece| match piece {
            Piece::Digit { slot, .. } => Some(*slot),
            _ => None,
        }) {
            let sprite = &self.sprites[slot];
            let mut emitter = self.emitter.borrow_mut();
            emitter.update(&self.rows, width, height, elapsed_ms);
            for p in &emitter.particles {
                if let Some(frame) = frame_at_tick(&sprite.header, p.anim, p.clock, 33) {
                    draw_sprite_alpha(sprite, frame, p.pos * unit, unit, alpha);
                }
            }
        }
        paint_measured_backdrop(width, height, alpha, unit);
        for piece in &self.pieces[..split] {
            if !scenery(piece) {
                paint(piece, &mut positions);
            }
        }
        // 005871cc → 0059cb34, deux passes à 1,6 (0165878c).
        if let Some(template) = &self.number {
            let row = &self.rows[25];
            if row[0] == 7 && shown(&self.rows, 25) {
                let center = origin(25) + vec2((row[5] / 2).into(), (row[6] / 2).into());
                let content = template.replace("%d", &level.to_string());
                for (offset, tint) in [(2., [0.75; 3]), (-1., [0.984, 0.494, 0.])] {
                    let pos =
                        center + Vec2::splat(offset) + vec2(0., baseline(&screen.font_header, 1.6));
                    let mut item = loading_text(&font, &content, pos.to_array());
                    item.scale = [1.6; 2];
                    screen.paint(&super::compose(view, &[item]), tint, &screen.font_atlas);
                }
            }
        }
        if let Some(rewards) = self.rewards.borrow().as_ref() {
            rewards.draw(&self.rows, unit, alpha, origin, label);
        }
        for piece in &self.pieces[split..] {
            paint(piece, &mut positions);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fiches minimales : `word[0]` type, `word[1]` id, `word[2..4]` position,
    /// `word[5..7]` taille ou sprite/frame, `word[10]` visibilité (type 1) ou
    /// drapeaux (type 7), `word[7]` zone cliquable, `word[28]` ancrage type 1.
    fn table() -> Vec<Vec<i16>> {
        let mut rows = vec![vec![0i16; 16]; ZONES];
        for row in &mut rows[..47] {
            *row = vec![0i16; 30];
        }
        rows[BACKGROUND] = vec![
            1, 24, 480, 319, 25, 301, 0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10, 0, 0, 0, 1,
            0, 5, -1, 3, 0,
        ];
        rows[PLATE] = vec![
            1, 43, 481, 423, 25, 202, 183, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10, 0, 0, 0,
            1, 0, 0, 24, 0, 0,
        ];
        rows[DECOR] = vec![
            1, 14, 475, 474, 25, 202, 85, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 0, 0, 0, 0, 1,
            0, 5, 24, 0, 0,
        ];
        rows[BUTTON] = vec![
            1, 57, 483, 573, 25, 200, 27, -1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 100, 0, 1, 28, 0, 0, 0, 1,
            1, 10, 24, 0, 0,
        ];
        rows[ZONE] = vec![7, 58, 400, 534, 11, 168, 71, 0, 0, 0, 0, 24, 0, 0, 1, 50];
        rows[MESSAGE] = vec![7, 15, 83, 248, 11, 795, 103, 1, 0, 0, 5, 24, 0, 0, 1, 50];
        // Fiche 4 (mot LEVEL) et fiches 5, 6, 7 (chiffres) : sprite 604,
        // frames de la table à 0 pour les chiffres, 11 pour le mot.
        for (row, frame, x) in [(4, 11, 230), (5, 0, 581), (6, 0, 651), (7, 0, 721)] {
            rows[row] = vec![
                1, 40, x, 110, 25, 604, frame, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 0, 0, 0,
                0, 1, 0, 5, 24, 0, 0,
            ];
        }
        rows
    }

    #[test]
    fn level_up_amounts_require_the_known_branch() {
        let setting = |i| match i {
            844 | 1008 | 1010 => Some(12.),
            1007 => Some(1.),
            845 => Some(0.25),
            846 => Some(0.5),
            _ => None,
        };
        assert_eq!(prize(2, setting), Some([1, 60]));
        assert_eq!(prize(2, |i| if i == 845 { None } else { setting(i) }), None);
        assert_eq!(
            prize(2, |i| if i == 1008 { Some(2.) } else { setting(i) }),
            None
        );
        assert_eq!(
            prize(2, |i| if i == 845 { Some(0.24) } else { setting(i) }),
            Some([1, 70])
        );
    }

    #[test]
    fn level_up_parent_moves_button_and_hit_area_together() {
        let rows = table();
        for i in [BUTTON, ZONE, MESSAGE, PLATE] {
            assert_eq!(
                anchor(&rows, i, 1280, 640) - anchor(&rows, i, 960, 640),
                vec2(160., 0.)
            );
        }
    }

    /// 0055332c : le texte et le bouton suivent le fond.
    #[test]
    fn level_up_anchors_follow_the_960_flag() {
        let rows = table();
        assert_eq!(anchor(&rows, BACKGROUND, 960, 640).x, 480.);
        assert_eq!(anchor(&rows, MESSAGE, 960, 640).x, 83.);
        // 1137 = 1280 × 640 / 720 : tous les enfants suivent le fond.
        assert_eq!(anchor(&rows, BACKGROUND, 1137, 640).x, 568.);
        assert_eq!(anchor(&rows, MESSAGE, 1137, 640).x, 171.);
        assert_eq!(anchor(&rows, BUTTON, 1137, 640).x, 571.);
        assert_eq!(anchor(&rows, MESSAGE, 960, 640).y, 248.);
    }

    /// 005e0850 cas 0xb : le bouton 17 est rallumé, la zone 18 activée ;
    /// composition = fond, planche, décor, bouton, message, libellé.
    #[test]
    fn level_up_composition_follows_the_init() {
        let rows = table();
        let (pieces, zones) = compose(&rows);
        let images: Vec<usize> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Image { row, .. } => Some(*row),
                _ => None,
            })
            .collect();
        let labels: Vec<usize> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Label { row, .. } => Some(*row),
                _ => None,
            })
            .collect();
        // Fiche 17 (word[10] = 0 dans la table) rallumée par 004e3c54.
        assert_eq!(images, vec![BACKGROUND, 4, PLATE, DECOR, BUTTON]);
        // Fiche 18 activée par l'init, fiche 23 affichée mais non fermante.
        assert_eq!(labels, vec![ZONE, MESSAGE]);
        // Seule la zone 18 porte `004d1858` (006563b4 dans 005e0850).
        assert_eq!(zones, vec![ZONE]);
        // La zone 18 est bien la commande de fermeture, 168 × 71.
        assert!(rows[ZONE][5] == 168 && rows[ZONE][6] == 71);
    }

    /// `005e0850` cas `0xb` : seule la zone 18 (CONTINUE) porte le callback
    /// de fermeture `004d1858` ; les bandeaux 23/61 et les fiches éteintes ne
    /// ferment jamais le panneau.
    #[test]
    fn level_up_clickable_zones_cover_the_continue_button() {
        let mut rows = table();
        // Une fiche 21 raccordée mais éteinte par 004cbf70 : jamais cliquable.
        rows[21] = vec![
            1, 55, 473, 387, 25, 200, 27, -1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 28, 0, 0, 0, 1,
            1, 0, 24, 0, 0,
        ];
        assert!(!shown(&rows, 21));
        assert!(!clickable(&rows, 21));
        // Les trois places de chiffres ne sont pas des zones cliquables.
        for slot in DIGIT_SLOTS {
            assert!(!clickable(&rows, slot));
        }
        // Le bandeau message (fiche 23) a word[7] = 1 pour la boucle de mise à
        // jour 00553e64, mais ne ferme pas le panneau.
        assert!(!clickable(&rows, MESSAGE));
        // Seule la zone 18 est cliquable pour fermer.
        assert!(clickable(&rows, ZONE));
        rows[20] = vec![7, 45, 254, 349, 11, 168, 71, 1, 0, 0, 0, 24, 0, 0, 1, 50];
        assert!(!clickable(&rows, 20));
    }

    #[test]
    fn level_up_slot_layout_matches_binary_matrix() {
        assert_eq!(
            slot_layout(0, false, 2, 0),
            Some(SlotLayout {
                first_border: 28,
                count: 2,
                half_shift: true,
                reward_labels: [52, 54],
                unlock_callbacks: false,
            })
        );
        assert_eq!(
            slot_layout(1, false, 2, 0),
            Some(SlotLayout {
                first_border: 28,
                count: 3,
                half_shift: false,
                reward_labels: [52, 54],
                unlock_callbacks: false,
            })
        );
        assert_eq!(
            slot_layout(0, true, 3, 0),
            Some(SlotLayout {
                first_border: 28,
                count: 3,
                half_shift: false,
                reward_labels: [52, 54],
                unlock_callbacks: true,
            })
        );
        assert_eq!(
            slot_layout(2, false, 3, 1),
            Some(SlotLayout {
                first_border: 27,
                count: 4,
                half_shift: true,
                reward_labels: [50, 52],
                unlock_callbacks: false,
            })
        );
        assert_eq!(
            slot_layout(3, false, 2, 0),
            Some(SlotLayout {
                first_border: 27,
                count: 5,
                half_shift: false,
                reward_labels: [50, 52],
                unlock_callbacks: false,
            })
        );
        assert_eq!(
            slot_layout(4, false, 4, 0),
            Some(SlotLayout {
                first_border: 26,
                count: 6,
                half_shift: true,
                reward_labels: [48, 50],
                unlock_callbacks: true,
            })
        );
        assert_eq!(
            slot_layout(4, true, 5, 0),
            Some(SlotLayout {
                first_border: 26,
                count: 7,
                half_shift: false,
                reward_labels: [48, 50],
                unlock_callbacks: true,
            })
        );
        assert_eq!(slot_layout(5, false, 2, 0), None);
    }

    /// 005e0850 cas 0xb : les fiches 5, 6 et 7 portent les chiffres du niveau
    /// (`player+0x280`), les places sans chiffre sont éteintes (`word[10] = 0`).
    /// Le niveau 2 du tutoriel n'affiche donc plus « 000 » mais « 2 ».
    #[test]
    fn level_up_digits_follow_the_level() {
        // Un chiffre : la place 1 seulement (place 0 et 2 éteintes).
        assert_eq!(digit_frames(2), [None, Some(2), None]);
        assert_eq!(digit_frames(9), [None, Some(9), None]);
        // Deux chiffres : places 0 et 1.
        assert_eq!(digit_frames(10), [Some(1), Some(0), None]);
        assert_eq!(digit_frames(47), [Some(4), Some(7), None]);
        // Trois chiffres : les trois places.
        assert_eq!(digit_frames(100), [Some(1), Some(0), Some(0)]);
        assert_eq!(digit_frames(110), [Some(1), Some(1), Some(0)]);
        // Au-delà, `level / 100` n'est plus une frame de chiffre : la place
        // reste éteinte au lieu de sortir de l'atlas.
        assert_eq!(digit_frames(1234), [None, Some(3), Some(4)]);
    }

    /// La composition garde l'ordre de la table : le mot LEVEL (fiche 4) et
    /// ses trois places de chiffres (fiches 5, 6, 7) restent des éléments
    /// distincts, dessinés à leur rang.
    #[test]
    fn level_up_composition_keeps_the_digit_places() {
        let rows = table();
        let (pieces, _) = compose(&rows);
        let digits: Vec<(usize, usize)> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Digit { row, place, .. } => Some((*row, *place)),
                _ => None,
            })
            .collect();
        assert_eq!(digits, vec![(5, 0), (6, 1), (7, 2)]);
        let order: Vec<usize> = pieces
            .iter()
            .map(|p| match p {
                Piece::Image { row, .. } | Piece::Digit { row, .. } | Piece::Label { row, .. } => {
                    *row
                }
            })
            .collect();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(order, sorted, "ordre de la table");
        assert!(order.contains(&4), "le mot LEVEL reste une image");
    }

    #[test]
    fn level_up_localizes_title() {
        assert_eq!(
            [0, 1, 2, 3, 4, 5].map(title_frame),
            [Some(11), Some(80), Some(81), Some(83), Some(82), None]
        );
    }

    #[test]
    fn level_up_centers_visible_digits_with_frame_one_gap() {
        let measure = |i| match i {
            80 => Some(201),
            1 => Some(45),
            2 => Some(57),
            _ => None,
        };
        assert_eq!(
            title_positions(1137, 80, digit_frames(2), measure),
            Some([417, 663, 663, 720])
        );
        assert_eq!(
            title_positions(960, 80, digit_frames(12), measure),
            Some([306, 552, 597, 654])
        );
        assert_eq!(
            title_positions(960, 80, digit_frames(212), measure),
            Some([278, 524, 581, 626])
        );
        assert_eq!(title_positions(960, 80, digit_frames(3), measure), None);
    }

    #[test]
    fn level_up_init_overrides_visibility() {
        let mut rows = table();
        for i in [PLATE, DECOR] {
            rows[i][10] = 0;
            assert!(shown(&rows, i));
        }
        for i in [8, 10, 11, 12, 15, 16, 19, 21] {
            rows[i] = rows[if matches!(i, 11 | 16) { MESSAGE } else { PLATE }].clone();
            assert!(!shown(&rows, i));
        }
    }

    #[test]
    fn level_up_open_fade_in_matches_350ms() {
        assert_eq!(open_alpha(0), 0.0);
        assert!((open_alpha(175) - 0.5).abs() < 1e-6);
        assert_eq!(open_alpha(350), 1.0);
        assert_eq!(open_alpha(500), 1.0);
    }

    #[test]
    fn level_up_anim_frame_loops_at_40ms_per_unit() {
        use reborn_formats::bsprite::{AFrame, Anim, BspriteHeader};
        let header = BspriteHeader {
            flags: 0,
            modules: vec![],
            fmodules: vec![],
            frames: vec![],
            rects: vec![],
            aframes: vec![
                AFrame {
                    frame: 10,
                    time: 2,
                    x: 0,
                    y: 0,
                    flags: 0,
                },
                AFrame {
                    frame: 11,
                    time: 3,
                    x: 0,
                    y: 0,
                    flags: 0,
                },
            ],
            anims: vec![Anim {
                aframe_count: 2,
                first_aframe: 0,
            }],
            width: 0,
            height: 0,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        // Durées : frame 10 pendant 80 ms, frame 11 pendant 120 ms (total 200 ms).
        assert_eq!(anim_frame(&header, 0, 0), Some(10));
        assert_eq!(anim_frame(&header, 0, 79), Some(10));
        assert_eq!(anim_frame(&header, 0, 80), Some(11));
        assert_eq!(anim_frame(&header, 0, 199), Some(11));
        assert_eq!(anim_frame(&header, 0, 200), Some(10));
        assert_eq!(anim_frame(&header, 1, 0), None);
    }

    /// `24_001` anims 2 à 6 : le repos est la frame 5, sans aire (bornes
    /// nulles, aucun fmodule). Elle est dessinée comme un vide mais ne doit
    /// pas entrer dans la liste passée à `Sprite::load`, qui refuse une frame
    /// sans bornes — le panneau 0xb entier devenait alors indisponible.
    #[test]
    fn level_up_animation_frames_skip_the_empty_ones() {
        use reborn_formats::bsprite::{AFrame, Anim, BspriteHeader, Frame, Rect};
        let empty = Frame {
            fmodule_count: 0,
            first_fmodule: 0,
            rect_count: 0,
            bounds: Some(Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            }),
            collision: None,
        };
        let full = Frame {
            fmodule_count: 1,
            first_fmodule: 0,
            rect_count: 0,
            bounds: Some(Rect {
                x: -39,
                y: -54,
                w: 79,
                h: 109,
            }),
            collision: None,
        };
        let aframe = |frame: u8| AFrame {
            frame,
            time: 1,
            x: 0,
            y: 0,
            flags: 0,
        };
        let header = BspriteHeader {
            flags: 0,
            modules: vec![],
            fmodules: vec![],
            rects: vec![],
            frames: vec![empty, full, full, empty],
            aframes: vec![aframe(0), aframe(1), aframe(3), aframe(2)],
            anims: vec![Anim {
                aframe_count: 4,
                first_aframe: 0,
            }],
            width: 0,
            height: 0,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        assert_eq!(anim_frames(&header, 0), vec![1, 2]);
        assert!(anim_frames(&header, 1).is_empty());
        // La frame vide reste la pose de repos de la boucle : le dessin n'en
        // trace aucun fmodule.
        assert_eq!(anim_frame(&header, 0, 0), Some(0));
    }

    /// `0054313c` : le fond (fiche 0, `word[28] = 3`) est étiré sur la
    /// largeur et la hauteur logiques ; la planche (fiche 9, `word[28] = 0`)
    /// garde l'échelle 1. Au canevas de référence 960 × 640, l'étirement est
    /// neutre.
    #[test]
    fn level_up_background_stretches_to_the_logical_canvas() {
        let rows = table();
        assert_eq!(rows[BACKGROUND][28], 3);
        assert_eq!(stretch(&rows, BACKGROUND, 960, 640), vec2(1., 1.));
        assert_eq!(stretch(&rows, PLATE, 960, 640), vec2(1., 1.));
        let wide = stretch(&rows, BACKGROUND, 1137, 640);
        assert!((wide.x - 1137. / 960.).abs() < 1e-6);
        assert_eq!(wide.y, 1.);
        // Le fond reste centré : l'ancre ne bouge pas, seule l'échelle suit.
        assert_eq!(anchor(&rows, BACKGROUND, 1137, 640).x, 568.5 - 0.5);
        // Une fiche sans bit d'étirement n'est jamais étirée sur écran large.
        assert_eq!(stretch(&rows, PLATE, 1137, 640), vec2(1., 1.));
    }

    /// `0054313c` : `scale × largeur_de_frame = largeur_logique × 783 / 960`
    /// et `scale × hauteur_de_frame = hauteur_logique × 591 / 640` : la part
    /// d'écran couverte par le fond `30_001` frame 0 (`783 × 591`) est la même
    /// à toutes les résolutions 16:9 (81,56 % × 92,34 %), sur un canevas
    /// 960 × 640, 1137 × 640 (720p), 1536 × 640 (1080p) ou 2048 × 640
    /// (2560 × 1440 n'est pas un canevas 16:9). Le diviseur `DAT_019860d0`
    /// ne bascule qu'aux extrêmes : 0,5 sous 321 px, 2,0 au-delà de 2047 px.
    #[test]
    fn level_up_background_share_is_const_across_resolutions() {
        let rows = table();
        assert_eq!(stretch_divisor(960, 640), 1.);
        assert_eq!(stretch_divisor(100, 640), 0.5);
        assert_eq!(stretch_divisor(2048, 640), 2.);
        for width in [960, 1137, 1211, 1536, 1707, 2047] {
            let scale = stretch(&rows, BACKGROUND, width, 640);
            let share_x = scale.x * 783. / width as f32;
            let share_y = scale.y * 591. / 640.;
            assert!((share_x - 783. / 960.).abs() < 1e-5, "largeur {width}");
            assert!((share_y - 591. / 640.).abs() < 1e-5);
        }
        // Profil très large : le diviseur 2,0 divise les deux facteurs.
        let ultra = stretch(&rows, BACKGROUND, 2560, 640);
        assert!((ultra.x - 2560. / 960. / 2.).abs() < 1e-6);
        assert!((ultra.y - 640. / 640. / 2.).abs() < 1e-6);
    }

    #[test]
    fn level_up_rising_waves_follow_the_timer_and_zones() {
        let mut rows = table();
        for (i, x) in [(2, 0), (3, 900)] {
            rows[i] = vec![
                7,
                0,
                x,
                650,
                0,
                10,
                20,
                0,
                0,
                0,
                if i == 3 { 10 } else { 8 },
                -1,
                0,
                0,
                0,
                0,
            ];
        }
        let mut e = Emitter::new(1);
        e.update(&rows, 1137, 640, 500);
        e.update(&rows, 1137, 640, 501);
        assert!(e.particles.is_empty());
        e.update(&rows, 1137, 640, 502);
        assert_eq!(e.particles.len(), 130);
        for (i, p) in e.particles.iter().enumerate() {
            assert!((649. ..670.).contains(&p.pos.y));
            assert_eq!(p.velocity.x > 0., i < 65);
            assert_eq!(p.pos.x < 10., i < 65);
            if i >= 65 {
                assert!((1076. ..1087.).contains(&p.pos.x));
            }
            assert!((-219. ..=-100.).contains(&p.velocity.y));
            assert!(match i % 65 {
                0..=19 => (19..=20).contains(&p.anim),
                20..=39 => (9..=11).contains(&p.anim),
                _ => (12..=18).contains(&p.anim),
            });
        }
        let y = e.particles[0].pos.y;
        e.update(&rows, 1137, 640, 1502);
        let p = &e.particles[0];
        assert_eq!(p.pos.y, y + p.velocity.y);
        assert!(p.clock > 0);
        e.update(&rows, 1137, 640, 4503);
        let survivors = e.particles.iter().filter(|p| p.pos.y >= -50.).count();
        assert!(survivors < 130);
        e.update(&rows, 1137, 640, 4504);
        assert_eq!(e.particles.len(), survivors + 130);
        e.update(&rows, 1137, 640, 1);
        assert!(e.particles.is_empty());
    }

    /// Contrôle de cohérence des mesures (`research/208`, capture du
    /// propriétaire) : les deux boîtes d'étincelles relevées doivent tomber
    /// dans l'intérieur bleu mesuré du panneau. Aucune valeur nouvelle.
    #[test]
    fn level_up_measured_stars_sit_inside_the_blue_interior() {
        for (i, star) in MEASURED_STARS.iter().enumerate() {
            assert!(
                star[0] >= MEASURED_BLUE_FILL[0]
                    && star[1] >= MEASURED_BLUE_FILL[1]
                    && star[2] <= MEASURED_BLUE_FILL[2]
                    && star[3] <= MEASURED_BLUE_FILL[3],
                "étincelle {i} hors de l'intérieur bleu : {star:?}"
            );
        }
    }

    #[test]
    fn level_up_every_sparkle_fichier_gets_its_animation() {
        let mut rows = table();
        // (fiche, id, x, y, sprite, frame, anim) lus dans `blobs/19_011.bin`.
        let sparkles: [(usize, i16, i16, i16, i16, usize); 11] = [
            (62, 17, 644, 138, 22, 2),
            (63, 20, 85, 289, 23, 3),
            (64, 27, 543, 474, 24, 4),
            (65, 28, 365, 206, 24, 5),
            (66, 29, 257, 139, 23, 6),
            (67, 30, 395, 398, 23, 6),
            (68, 31, 581, 209, 24, 2),
            (69, 32, 294, 474, 24, 3),
            (70, 33, 418, 400, 24, 4),
            (71, 34, 529, 469, 22, 6),
            (72, 35, 661, 424, 23, 6),
        ];
        for (row, id, x, y, frame, anim) in sparkles {
            rows[row] = vec![
                1,
                id,
                x,
                y,
                25,
                1,
                frame,
                anim as i16,
                0,
                0,
                1,
                0,
                0,
                0,
                0,
                0,
                0,
                100,
                0,
                1,
                10,
                0,
                0,
                0,
                1,
                0,
                0,
                24,
                0,
                0,
            ];
        }
        let (pieces, _) = compose(&rows);
        for (row, _, _, _, _, anim) in sparkles {
            let got = pieces.iter().find_map(|p| match p {
                Piece::Image { row: r, anim, .. } if *r == row => Some(*anim),
                _ => None,
            });
            assert_eq!(got, Some(Some(anim)), "fiche {row}");
        }
        // Les autres sprites du panneau restent figés sur leur frame.
        for row in [BACKGROUND, 4, PLATE, DECOR, BUTTON] {
            let got = pieces.iter().find_map(|p| match p {
                Piece::Image { row: r, anim, .. } if *r == row => Some(*anim),
                _ => None,
            });
            assert_eq!(got, Some(None), "fiche {row}");
        }
    }

    /// `24_001` anim 2 (fiches 62 et 68) : repos vide de 320 ms, puis
    /// 24 / 22 / 23 / 24, puis 1600 ms de repos ; cycle 2240 ms. La frame 5
    /// n'a pas de fmodule : la boucle la traverse sans s'arrêter.
    #[test]
    fn level_up_sparkle_cycle_crosses_the_empty_rest_frame() {
        use reborn_formats::bsprite::{AFrame, Anim, BspriteHeader};
        let aframe = |frame, time| AFrame {
            frame,
            time,
            x: 0,
            y: 0,
            flags: 0,
        };
        let header = BspriteHeader {
            flags: 0,
            modules: vec![],
            fmodules: vec![],
            frames: vec![],
            rects: vec![],
            aframes: vec![
                aframe(5, 8),
                aframe(24, 1),
                aframe(22, 4),
                aframe(23, 2),
                aframe(24, 1),
                aframe(5, 40),
            ],
            anims: vec![Anim {
                aframe_count: 6,
                first_aframe: 0,
            }],
            width: 0,
            height: 0,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
        };
        let at = |t| anim_frame(&header, 0, t);
        assert_eq!((at(0), at(319)), (Some(5), Some(5)));
        assert_eq!((at(320), at(359)), (Some(24), Some(24)));
        assert_eq!((at(360), at(519)), (Some(22), Some(22)));
        assert_eq!((at(520), at(599)), (Some(23), Some(23)));
        assert_eq!((at(600), at(639)), (Some(24), Some(24)));
        assert_eq!((at(640), at(2239)), (Some(5), Some(5)));
        // 2240 ms plus tard, le cycle recommence par la frame de repos.
        assert_eq!((at(2240), at(2240 + 320)), (Some(5), Some(24)));
        assert_eq!(at(100_000), at(100_000 % 2240));
    }

    #[test]
    fn level_up_compose_keeps_sprite_animations() {
        let mut rows = table();
        rows[62] = vec![
            1, 17, 644, 138, 25, 1, 22, 2, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10, 0, 0, 0, 1, 0,
            0, 24, 0, 0,
        ];
        let (pieces, _) = compose(&rows);
        let anim_62 = pieces.iter().find_map(|p| match p {
            Piece::Image { row: 62, anim, .. } => *anim,
            _ => None,
        });
        assert_eq!(anim_62, Some(2));
        let anim_bg = pieces.iter().find_map(|p| match p {
            Piece::Image {
                row: BACKGROUND,
                anim,
                ..
            } => *anim,
            _ => None,
        });
        assert_eq!(anim_bg, None);
    }

    /// research/162 : dans `19_011`, seule la fiche 0 porte un drapeau
    /// d'étirement (`word[28] = 3`) ; toutes les autres restent à l'échelle 1
    /// sur les deux axes, à toutes les résolutions.
    #[test]
    fn level_up_only_the_background_stretches_with_the_screen() {
        let rows = table();
        for (i, row) in rows.iter().enumerate() {
            let flag = if row[0] == 1 { row[28] } else { 0 };
            if i == BACKGROUND {
                assert_eq!(flag, 3, "fiche {i}");
            } else {
                assert_eq!(flag, 0, "fiche {i}");
            }
        }
        // Profils courants : aucun diviseur, le fond suit la largeur logique.
        for (w, h) in [(960, 640), (1137, 640), (1422, 640)] {
            assert_eq!(stretch_divisor(w, h), 1.);
            assert_eq!(stretch(&rows, BACKGROUND, w, h), vec2(w as f32 / 960., 1.));
            for i in [PLATE, DECOR, BUTTON, 4, 5, 6, 7] {
                assert_eq!(stretch(&rows, i, w, h), vec2(1., 1.), "fiche {i}");
            }
        }
        // Au-delà de 2047 px de canevas logique, `DAT_019860d0` divise le fond.
        assert_eq!(stretch_divisor(2048, 640), 2.);
        assert_eq!(
            stretch(&rows, BACKGROUND, 2048, 640),
            vec2(2048. / 960. / 2., 0.5)
        );
    }

    /// research/167 §1 : `00743f98` fixe la hauteur logique (640, sauf six
    /// résolutions où elle vaut 768 ou 720) et en déduit la largeur,
    /// `w × H_log / h`. Le canevas couvre tout l'écran : `fit` par la hauteur,
    /// ni bande ni rognage. Le client suit la même formule.
    #[test]
    fn level_up_logical_canvas_matches_00743f98() {
        // Cas courant : hauteur 640, largeur déduite du rapport de l'écran.
        assert_eq!(logical_canvas(960, 640), (960, 640));
        assert_eq!(logical_canvas(1137, 640), (1137, 640));
        assert_eq!(logical_canvas(1422, 640), (1422, 640));
        assert_eq!(logical_canvas(960, 600), (1024, 640));
        // Les six résolutions spéciales relèvent la hauteur logique.
        assert_eq!(logical_canvas(320, 480), (512, 768));
        assert_eq!(logical_canvas(1024, 768), (1024, 768));
        assert_eq!(logical_canvas(1024, 720), (1024, 720));
        assert_eq!(logical_canvas(2048, 1536), (1024, 768));
        assert_eq!(logical_canvas(1280, 960), (960, 720));
        assert_eq!(logical_canvas(2560, 1800), (1092, 768));
    }

    /// research/167 §1.2 : sur un écran 960 × 600, le canevas est 1024 × 640 et
    /// le fond `30_001` (`783 × 591`, module 0 à `(-391, -295)`) occupe
    /// `x 94,9 → 930,1` et `y 24 → 615`. La marge verticale est de 24 px en
    /// haut et 25 px en bas (92,34 % de la hauteur) : la piste du rognage, qui
    /// annonçait 4,5 px et 98,5 %, est réfutée.
    #[test]
    fn level_up_background_margin_on_a_960x600_screen() {
        let rows = table();
        let (canvas_w, canvas_h) = logical_canvas(960, 600);
        assert_eq!((canvas_w, canvas_h), (1024, 640));
        let anchor = anchor(&rows, BACKGROUND, canvas_w, canvas_h);
        let scale = stretch(&rows, BACKGROUND, canvas_w, canvas_h);
        assert_eq!(anchor, vec2(512., 319.));
        assert!((scale.x - 1024. / 960.).abs() < 1e-6);
        assert_eq!(scale.y, 1.);
        // Module 0 de `30_001` frame 0 : `(-391, -295)`, `783 × 591`.
        let left = anchor.x + scale.x * -391.;
        let top = anchor.y + scale.y * -295.;
        let width = scale.x * 783.;
        let height = scale.y * 591.;
        assert!((left - 94.93).abs() < 0.05, "bord gauche {left}");
        assert!((canvas_w as f32 - (left + width) - 93.93).abs() < 0.1);
        assert_eq!(top, 24.);
        assert_eq!(canvas_h as f32 - (top + height), 25.);
        assert!((height / canvas_h as f32 - 591. / 640.).abs() < 1e-6);
        assert!((height / canvas_h as f32 - 0.9234375).abs() < 1e-6);
        // Une marge de 4,5 px (canevas 960 × 600 rogné) donnerait 98,5 %.
        assert!((top - 4.5).abs() > 1.);
    }

    /// research/162 : les étoiles bleues ne sont pas dans la table du panneau.
    /// Les onze fiches 62 à 72 jouent `24_001` anims 2 à 6 (frames 22/23/24,
    /// blanc crème) ; ni les anims 7 à 19 de `24_001` (étoiles bleues de
    /// `19_094`, `19_101`, `19_106`) ni les anims 9 à 11 de `36_004` (étoiles
    /// bleues 23–41, 42–60, 61–79) n'y figurent. La fiche 4 (mot LEVEL) reste
    /// figée sur `36_004`.
    #[test]
    fn level_up_has_no_blue_star_animation_in_its_table() {
        let mut rows = table();
        for (row, frame, anim) in [
            (62, 22, 2),
            (63, 23, 3),
            (64, 24, 4),
            (65, 24, 5),
            (66, 23, 6),
            (67, 23, 6),
            (68, 24, 2),
            (69, 24, 3),
            (70, 24, 4),
            (71, 22, 6),
            (72, 23, 6),
        ] {
            rows[row] = vec![
                1, 17, 644, 138, 25, 1, frame, anim, 0, 0, 1, 0, 0, 0, 0, 0, 0, 100, 0, 1, 10, 0,
                0, 0, 1, 0, 0, 24, 0, 0,
            ];
        }
        let (pieces, _) = compose(&rows);
        for piece in &pieces {
            if let Piece::Image { row, anim, .. } = piece {
                let Some(a) = anim else { continue };
                // 19_011 : sprite 1 (24_001) anims 2..=6, rien d'autre.
                assert_eq!((rows[*row][5], *a), (1, *a), "fiche {row}");
                assert!((2..=6).contains(a), "fiche {row} anim {a}");
            }
            // La fiche du mot LEVEL ne joue jamais d'animation.
            if let Piece::Image {
                row,
                anim: anim @ Some(_),
                ..
            } = piece
            {
                assert_ne!(rows[*row][5], 604, "fiche {row}");
                let _ = anim;
            }
        }
        // Aucune fiche de la table ne porte les animations d'étoile bleue.
        for row in &rows {
            if row[0] == 1 {
                assert!(!((7..=19).contains(&row[7]) && row[5] == 1));
                assert!(!((9..=11).contains(&row[7]) && row[5] == 604));
            }
        }
    }
}

/// Mesure de la capture du propriétaire (30 décembre 2026, hors dépôt). Ces
/// assertions figent la mesure : elle **contredit** le modèle déduit de la
/// fiche 0 (`783 / 960` × `591 / 640` = 81,56 % × 92,34 %), et tout retour du
/// code à l'ancienne géométrie casse ce test.
#[cfg(test)]
mod tests_mesure_capture {
    use super::*;

    #[test]
    fn level_up_panneau_mesure_contredit_le_modele() {
        let largeur = MEASURED_PANEL[2] - MEASURED_PANEL[0];
        let hauteur = MEASURED_PANEL[3] - MEASURED_PANEL[1];
        assert!((largeur - 0.780_5).abs() < 0.003, "largeur {largeur}");
        assert!((hauteur - 0.622_1).abs() < 0.003, "hauteur {hauteur}");
        // Le modèle annonce 81,56 % × 92,34 % : la hauteur est fausse de 30 pts.
        assert!((783. / 960. - largeur).abs() > 0.02);
        assert!((591. / 640. - hauteur).abs() > 0.25);
        // Ancré en bas de l'écran, jamais centré verticalement.
        const { assert!(MEASURED_PANEL[1] > 0.34 && MEASURED_PANEL[3] > 0.96) };
        // Ramené à 960 × 600 : 749 × 373 à (106, 208), ± 5 px.
        assert!((largeur * 960. - 749.).abs() < 5.);
        assert!((hauteur * 600. - 373.).abs() < 5.);
    }

    #[test]
    fn level_up_peint_le_fond_mesure() {
        let (w, h) = (1863., 1048.);
        let panneau = measured_box(PLATE, 1863, 1048).expect("panneau mesuré");
        assert!((panneau[0] - 0.110_04 * w).abs() < 0.01);
        assert!((panneau[1] - 0.347_33 * h).abs() < 0.01, "ancrage bas");
        assert!((panneau[2] - 0.890_50 * w).abs() < 0.01);
        assert!((panneau[3] - 0.969_47 * h).abs() < 0.01);
        // Intérieur bleu : 1424 × 605 aux pixels, dans le panneau.
        let bleu = measured_px(MEASURED_BLUE_FILL, 1863, 1048);
        assert!((bleu[2] - bleu[0] - 1424.).abs() < 6.);
        assert!((bleu[3] - bleu[1] - 605.).abs() < 6.);
        // Titre, chiffres et bouton suivent aussi la mesure.
        assert!(measured_box(TITLE, 1863, 1048).is_some());
        assert!(measured_box(BUTTON, 1863, 1048).is_some());
        for place in DIGIT_SLOTS {
            assert!(measured_box(place, 1863, 1048).is_some());
        }
        // Une fiche sans mesure garde le modèle : rien n'est étendu par défaut.
        assert!(measured_box(MESSAGE, 1863, 1048).is_none());
        assert!(measured_box(DECOR, 1863, 1048).is_none());
    }

    #[test]
    fn level_up_titre_bouton_et_cartes_mesures() {
        let centre = |b: [f32; 4]| (b[0] + b[2]) / 2.;
        assert!((centre(MEASURED_TITLE) - 0.5).abs() < 0.005);
        assert!((centre(MEASURED_CONTINUE) - 0.5).abs() < 0.005);
        assert!((MEASURED_CARDS[2] - MEASURED_CARDS[0] - 0.091_24).abs() < 0.003);
        assert!((MEASURED_CARDS[3] - MEASURED_CARDS[1] - 0.158_40).abs() < 0.003);
        // Cinquième carte : x0 + 4 × pas = 0,670 44, mesuré 0,669 89.
        assert!((MEASURED_CARDS[0] + 4. * MEASURED_CARDS[4] - 0.670_44).abs() < 0.003);
        // Le bleu mesuré est bien à l'intérieur du panneau mesuré.
        const {
            assert!(MEASURED_BLUE_FILL[0] > MEASURED_PANEL[0]);
            assert!(MEASURED_BLUE_FILL[2] < MEASURED_PANEL[2]);
            assert!(MEASURED_BLUE_FILL[1] > MEASURED_PANEL[1]);
            assert!(MEASURED_BLUE_FILL[3] < MEASURED_PANEL[3]);
            assert!(MEASURED_SPARKLES == 2);
        }
    }
}

/// Écart trouvé au lot -7 : la mesure est une fraction du canevas **logique**
/// (`width` × `height`), mais `draw_sprite_alpha` et `draw_rectangle` peignent
/// en pixels **écran** — le chemin modèle y convertit par `unit` (`pos * unit`,
/// `unit * stretch`). Sans cette conversion le panneau mesuré sortait à
/// `1 / unit` de sa taille (1280 × 720 : 1,125 ; 1920 × 1080 : 1,69) et n'était
/// donc pas ancré en bas. Ce test fige la conversion.
#[cfg(test)]
mod tests_conversion_unite {
    use super::*;

    fn boite_ecran(row: usize, width: i32, height: i32, unit: Vec2) -> [f32; 4] {
        let b = measured_box(row, width, height).expect("boîte mesurée");
        [b[0] * unit.x, b[1] * unit.y, b[2] * unit.x, b[3] * unit.y]
    }

    #[test]
    fn level_up_panneau_mesure_couvre_les_memes_fractions_a_toute_resolution() {
        // 00743f98 : canevas logique 640 en hauteur, largeur au rapport de l'écran.
        for (ecran_w, ecran_h) in [(1280., 720.), (1920., 1080.), (2560., 1440.)] {
            let w = (ecran_w * (640. / ecran_h)) as i32;
            let unit = vec2(ecran_w / w as f32, ecran_h / 640.);
            let b = boite_ecran(PLATE, w, 640, unit);
            assert!(
                (b[0] / ecran_w - MEASURED_PANEL[0]).abs() < 0.002,
                "{ecran_w}"
            );
            assert!(
                (b[1] / ecran_h - MEASURED_PANEL[1]).abs() < 0.002,
                "{ecran_w}"
            );
            assert!(
                (b[2] / ecran_w - MEASURED_PANEL[2]).abs() < 0.002,
                "{ecran_w}"
            );
            assert!(
                (b[3] / ecran_h - MEASURED_PANEL[3]).abs() < 0.002,
                "{ecran_w}"
            );
        }
    }

    #[test]
    fn level_up_interieur_bleu_mesure_1424_605_sur_la_capture() {
        // La capture de référence est en pixels écran : `unit = 1`.
        let u = vec2(1., 1.);
        let b = boite_ecran(PLATE, 1863, 1048, u);
        assert!((b[2] - b[0] - 1454.).abs() < 8.);
        assert!((b[3] - b[1] - 652.).abs() < 8.);
        let bleu = measured_px(MEASURED_BLUE_FILL, 1863, 1048);
        assert!((bleu[2] - bleu[0] - 1424.).abs() < 6.);
        assert!((bleu[3] - bleu[1] - 605.).abs() < 6.);
    }
}

#[test]
#[ignore = "cache privé et affichage requis"]
fn level_up_capture() {
    use macroquad::prelude::*;
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    let mut conf = crate::window_conf();
    conf.window_width = 1863;
    conf.window_height = 1048;
    conf.window_resizable = false;
    macroquad::Window::from_config(conf, async move {
        let screen = LoadingScreen::load(&cache).unwrap();
        let lang = LoadedLang::load(&cache.join("lang/22.pak_000.bin")).unwrap();
        let panel = LevelUp::load(&cache, 0, &lang).unwrap();
        let (line, space) = super::metrics(&screen.font_header).unwrap();
        let size = [screen_width() as u32, screen_height() as u32];
        let w = size[0] * 640 / size[1];
        let view = Viewport::new([w, 640], size).unwrap();
        let unit = vec2(screen_width() / w as f32, screen_height() / 640.);
        let time = std::env::var("REBORN_TEST_MS").map_or(400, |ms| ms.parse().unwrap());
        // Pas synthétiques de test uniquement, horloge du panneau en production.
        for t in (1..time).step_by(16) {
            panel
                .emitter
                .borrow_mut()
                .update(&panel.rows, w as i32, 640, t);
        }
        clear_background(BLACK);
        panel.draw(&screen, view, unit, w as i32, 640, 2, space, line, time);

        get_screen_data().export_png(&path);
    });
}
