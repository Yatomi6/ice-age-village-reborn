# Relais · lot `levelup-etoiles-7` — la mesure convertie en pixels écran

## Fait

- Écart trouvé : le chemin mesuré peignait en **pixels logiques** ; `draw` reçoit
  `width = w` et `height = REFERENCE_HEIGHT` (640) et le dessin attend des pixels
  écran (`pos * unit`, `unit * stretch` dans le chemin modèle). Corrigé dans
  `level_up.rs` : sprites mesurés, intérieur bleu et cartes multipliés par `unit`.
- 2 tests de conversion ajoutés (`tests_conversion_unite`), 29 tests `level_up`
  verts ; instrumentation temporaire retirée.

## Ouvert (à faire en jeu, par le propriétaire)

1. **Comparer la capture** : le panneau doit occuper `0.110 04..0.890 50` ×
   `0.347 33..0.969 47` de l'écran, ancré en bas, intérieur bleu `(41,172,255)` à
   1424 × 605 sur une capture 1863 × 1048.
2. **Lever l'hypothèse `fit_frame`** : si `bounds` manque sur la frame du sprite
   `30_001` (fond), `measured_box(...).and_then(fit_frame)` rend `None` et la
   fiche retombe **silencieusement** sur le modèle — l'écran ne change pas.
   `Sprite::load` exige un contexte graphique : impossible à sonder en test.
   Vérification : une ligne de journal dans la branche mesurée, exécutée en jeu.
3. **`REBORN_HUD_PREVIEW=market` n'ouvre pas la montée de niveau** : 55 s de
   journal, aucun « Sortie du tutoriel » ; `TutorialExit::LevelUpPanel` exige des
   clics du joueur. Il faut cliquer jusqu'à la sortie du tutoriel pour capturer.
4. Toujours non peintes : les deux étoiles bleues (`MEASURED_STARS`, U038,
   `research/214`).

## Fichier à modifier ensuite

`crates/reborn-app/src/loading/level_up.rs` (branche mesurée de `draw`).
