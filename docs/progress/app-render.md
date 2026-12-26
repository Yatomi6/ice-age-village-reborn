# R3 — Brancher `reborn-render` dans l'application

Branche : `agent/app-render`. Date : 26 décembre 2026.

## Résultat

- `crates/reborn-app/Cargo.toml` + `Cargo.lock` : ajout de la dépendance
  locale `reborn-render` (déjà membre du workspace), seule modification hors
  `main.rs`.
- `crates/reborn-app/src/main.rs` : le rendu du client passe par
  `reborn_render`.
  - **Composition et calques** : `flush_draws` consomme les `Draw` de
    `compose` (id de texture → feuille, rectangle source en pixels d'atlas,
    destination en pixels fenêtre, quart de tour, miroirs X/Y, alpha).
    Les objets du village sont composés en `Content::Animation` (poses
    BSPRITE via `Timeline`) avec calque 0 et clé de profondeur
    `(x + y) * 4096 + x` calculée avant projection (R1, `research/37`).
    L'objet sélectionné est composé dans un second lot avec la teinte de
    sélection.
  - **Texte Unicode via glyphes** : `UiFont`/`GlyphTex`/`load_ui_font`
    remplacés par `reborn_render::Font::new` sur l'atlas cache `1_000`
    (texture `textures/1_000.png`, en-tête `meta/1_000.bin`) et la table
    F1/F2 `fonts/glyph-map.json` (schéma 1, frames 0/1 ignorées, repli
    `fold_char` géré par la crate). Les avances par frame viennent du
    FModule marqueur d'avance (`module == 0`, champ `x`) ; l'avance de
    repli est la moyenne des avances connues.
  - **Poses BSPRITE** : le mode sprite utilise `Content::Animation`
    (`tick_ms = 33`, 30 i/s, choix client) ou `Content::Frame` ; le viewer
    atlas (texture brute) garde un affichage direct, hors composition.
    Le village garde `tick_ms = 1` (comportement du lecteur précédent qui
    traitait `AFrame.time` en ms).
  - **Repère HUD** : `HudLayout`/`HUD_CAPTURE_*` supprimés ;
    `Viewport::hud([w, h])` et `Hud::{TopBar, Badge, Goals, Stuff}`
    projettent les boîtes mesurées 938×522 (`research/30` §5, confiance
    moyenne). Les textes HUD sont composés dans ce viewport de référence ;
    les panneaux plein écran (quêtes, boutique, collections, succès,
    mini-jeux) utilisent un viewport identité.
  - **Transitions** : `Fade` encapsule `Transition::PANEL` (fondu +
    glissement 40 px, 220 ms, D2 provisoire, confiance basse). Le fondu
    des panneaux succès/collections et le fondu d'entrée après le menu
    titre échantillonnent cette transition ; `Effect` est passé aux items
    composés.
  - **Sprites du village** : `World` ne précompose plus de textures par
    frame ; il résout chaque élément `21_001` vers un atlas du cache
    (`50.pak_007.png` normalisé en `50_007.bin`) ou, à défaut, vers un
    blob décodé à la demande depuis `REBORN_EXTRACTED` (ajouté à la liste
    `extra` du registre). `WorldSprite`/`WorldFrame` supprimés.
- `tools/agent.sh env cargo test --workspace` : passe (dont 8 tests
  `reborn-render` et 15 tests `reborn-app`).
- `./dev agent check` : passe (build, tests, clippy, 36 tests Python).
- Vérification de lancement : `REBORN_MODE=2 REBORN_BENCH_FRAMES=90` sur
  `~/iav-cache` termine sans erreur (`90 frames 144.1 FPS mean 6.94 ms
  p95 7.10 ms`). Journal : `world: 759 objects, 29 resolved sprites, 0
  unresolved`, `ui font 1_000 via reborn-render: 161 mapped frames, source
  fonts/glyph-map.json`.
- Vérification visuelle locale (capture hors Git `/tmp/r3-village.png`,
  fenêtre 385×522 tuilée) : arbres, rocher et animal composés, plaque
  « JOUEUR », pastilles pièces 500 / glands 0, panneau boutique avec noms
  accentués repliés (`Orycterope`, `Rhinoceros`, `Tatou`, …),
  mini-boutons GOALS/STUFF et badge de niveau, textes HUD bas lisibles.
  Les glyphes et poses proviennent bien de `reborn-render`.

## Provenance et confiance des valeurs

- Mapping glyphe → point de code : `~/iav-cache/fonts/glyph-map.json`
  (F1/F2, `research/25`), confiance élevée.
- Avances : FModule marqueur des frames de `1_000` (même source) ;
  repli = moyenne des avances, confiance moyenne.
- Hauteur de ligne `24` : provisoire (texte mono-ligne dans l'application),
  confiance basse.
- Boîtes HUD : `research/30` §5 (capture 938×522), confiance moyenne.
- Transition panneau 220 ms / 40 px : D2, `research/30` §11, confiance
  basse (aucune durée native décodée).
- Clé de profondeur `(x + y) * 4096 + x` : R1/`research/32` avant
  projection, confiance élevée pour l'ordre interne.
- `tick_ms` 33 (viewer) et 1 (village) : choix client, confiance basse.

## Limites

- `reborn-render` ne compose que les modules `Image` valides : les
  primitives vectorielles (`FillRect`, `Rect`, `Triangle`) des BSPRITE, les
  bulles « prêt à récolter », le losange de sélection, l'aperçu de
  placement, le sol isométrique et les fonds de panneaux restent dessinés
  en vectoriel macroquad.
- Le viewer atlas (mode 0) affiche la texture brute directement (hors
  composition) ; le HUD de debug bas (modes 0/1) et les surcouches de
  panneaux gardent des rectangles macroquad.
- La barre supérieure utilise la boîte mesurée `Hud::TopBar` (83–777) et
  non plus la pleine largeur ; en fenêtre étroite, les panneaux boutique
  et quêtes se chevauchent comme avant (positions mesurées en 938×522).
- L'overlay succès/collections glisse désormais verticalement (offset
  `Transition::PANEL` [0, 40]) au lieu de l'ancien glissement horizontal.
- Les glyphes accentués non mappés dans `1_000` restent repliés via
  `fold_char` (limite F1/F2 connue).
- Aucune comparaison pixel par pixel avec une capture de référence
  n'existe encore ; la vérification visuelle locale est qualitative.

## Prochaine vérification

- Capture plein écran 938×522 ou 1280×720 et superposition au HUD de
  référence pour valider les boîtes et l'échelle du texte composé.
- Mesurer la cadence d'animation native (`tick_ms`) et la durée réelle des
  transitions sur appareil.
