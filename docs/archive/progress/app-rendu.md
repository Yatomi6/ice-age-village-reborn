# D2 — Rendu app : polices, glyphes et écrans 1:1

Branche : `agent/app-rendu`. Base : `13a1dc0`. Date : 26 décembre 2026.

## Résultat

- `crates/reborn-app/src/main.rs` (seul fichier de code modifié) :
  - **F1/F2 — mapping glyphes** : `parse_glyph_map` lit
    `<cache>/fonts/glyph-map.json` (schéma 1, atlas `1_000`) et l'inverse en
    point de code → frame. Frames 0/1 ignorées, doublons au frame le plus
    bas. Repli sur la règle ASCII (`frame = cp - 30`) si absent.
    `load_ui_font(extracted, cache)` compose chaque frame via
    `compose_frame` + `magenta_key_to_alpha`, découpe la boîte d'encre et
    journalise la source (`fonts/glyph-map.json` → 161 points mappés, 214
    glyphes avec les alias pliés).
  - **I1 — repères d'écran (research/30 §5)** : `HudLayout` projette les
    boîtes mesurées sur la capture 938×522 vers la fenêtre (`sx = w/938`,
    `sy = h/522`) : hauteur de barre supérieure 44 px, badge de niveau
    `65,439–96,469`, GOALS `14,442–83,511`, STUFF `854,458–923,508`.
    Plaque de nom et pastilles pièces/glands placées dans la barre.
  - **I1 — transitions** : `Fade` (fondu + glissement 40 px, durée
    `UI_TRANSITION_SECS = 0.22 s` provisoire) sur les panneaux collections
    (`O`) et succès (`K`) ; sons `sfx_ui_open` / `sfx_ui_close` à
    l'ouverture/fermeture ; fondu au départ du menu titre (IDs
    `MAIN_MENU_PANELS` `0x0c`/`0x12`).
  - Tests unitaires `ui_tests` dans `main.rs` : inversion du mapping
    (schéma, frames ignorées, doublons), `Fade`, `HudLayout`. Aucun cache
    utilisateur requis.
- Notes ajoutées : `research/25-glyph-mapping.md` (section D2) et
  `research/30-interface-1to1.md` (§11).

## Provenance et confiance des valeurs

- Mapping glyphe → codepoint : `~/iav-cache/fonts/glyph-map.json` (F1/F2,
  `research/25`), confiance élevée sur la table exportée.
- Boîtes HUD : `research/30` §5 (mesures de capture `iav_screen.png`
  938×522), confiance moyenne.
- Sons `sfx_ui_open`/`sfx_ui_close` : `research/30` §7, xréfs élevées,
  contexte moyen.
- Durée de transition 0.22 s : aucune durée dans le binaire
  (`research/30` §9.4), confiance basse, valeur provisoire.

## Commandes exécutées

- `bash tools/agent.sh env cargo test -p reborn-app --locked` : 10 tests OK.
- `bash tools/agent.sh env cargo test --workspace --locked` : voir ci-dessous.
- `./dev agent check` : voir ci-dessous.
- Vérification visuelle : `target/debug/reborn-app ~/iav-cache` avec
  `REBORN_SAVE=/tmp/d2-save/map`, profil temporaire. Captures hors Git :
  `/tmp/d2-title.png`, `/tmp/d2-hud.png` (fenêtre en tuile 385×522,
  recadrée/agrandie en `/tmp/d2-title-2x.png`, `/tmp/d2-hud-2x.png`).

## Vérification visuelle

- Menu titre : « L'Age de Glace : Le Village » et « CONTINUER » rendus avec
  la police bitmap `1_000` d'origine.
- Village : barre supérieure (JOUEUR, pastilles pièces/glands), panneau
  boutique avec glyphes, badge de niveau, boutons GOALS/STUFF placés aux
  boîtes mesurées, texte HUD rendu avec la police d'origine. Journal :
  `ui font 1_000: 214 glyphs (161 mapped, source fonts/glyph-map.json)`.

## Limites

- Les accents français précomposés (`é`, `ç`, …) restent non mappés dans
  `1_000` (frames composites, `research/25`) : repli `fold_char` conservé.
- Un seul atlas (`1_000`) chargé ; les autres tailles/languages ne sont pas
  utilisés.
- Positions : mesures de capture à confiance moyenne, pas les constantes
  natives du jeu ; barre supérieure appliquée pleine largeur. En fenêtre de
  ratio éloigné de 938×522, les boîtes sont étirées (`sx` ≠ `sy`).
- Transitions : pas de fondu sur boutique/quêtes ; durée provisoire non
  mesurée ; correspondance ID de panneau ↔ écran non établie.
- Fenêtre de capture tuilée en 385×522 sur le bureau local (pas de plein
  écran), capture recadrée et agrandie.

## Prochaine vérification

- Capture à la résolution de référence 1280×720 ou 938×522, en plein écran.
