# 214 — montée de niveau (`0xb`) : peindre la mesure (fond bleu, étoiles)

Suite de `research/208`. La mesure du 30 décembre **remplace** le modèle dans le
dessin : `crates/reborn-app/src/loading/level_up.rs` ne pose plus le panneau par
`anchor` / `stretch` de la table `19_011`, mais par les boîtes mesurées.

## Ce qui est peint maintenant

| Fiche | Boîte mesurée (fractions de la zone utile, `research/208`) |
|---|---|
| `0` fond, sprite `30_001` frame 0 | `MEASURED_PANEL` : `0.110 04..0.890 50` × `0.347 33..0.969 47` (78,05 % × 62,21 %, ancré en bas) |
| intérieur bleu | `MEASURED_BLUE_FILL` : `0.118 09..0.881 91` × `0.379 77..0.956 11` (1424 × 605), `draw_rectangle` **`(41,172,255)`** = `0x29ACFF` |
| `4` mot `LEVEL` | `MEASURED_TITLE_WORD` : `x 565..1127`, `y 217..335` |
| `5,6,7` chiffres | `MEASURED_TITLE_DIGIT` : `x 1248..1349`, même bande |
| `17` bouton `CONTINUE` | `MEASURED_CONTINUE` : `396 × 105`, `x 757..1152`, `y 879..983` |
| `18` zone cliquable | même boîte que le bouton (`hit`) |
| `9` planche des cartes | `MEASURED_CARDS[0..4]` + **5** cartes blanches de `178 × 166` au pas de `202 px` |

`measured_box(row, w, h)` renvoie la boîte en pixels écran ; `fit_frame` place la
frame du sprite dans cette boîte (échelle = boîte / `bounds` de la frame). Les
fiches sans mesure (`14` décor, `23` bandeau du message) gardent le modèle : rien
n'est étendu par défaut. Le fond mesuré (`paint_measured_backdrop`) est peint
**après** le panneau et **avant** tout le reste.

Couleur du bleu : `FUN_0073de04` (ligne 512738), branche
`*(char*)(lVar1 + 0x11fe8) == '\0'`, `FUN_00856608(0x3e23d70a, 0x3f2d9168,
0x3f800000, …)` = `(41,172,255)`.

## Étoiles bleues animées : émetteur établi, animation non chiffrée

`FUN_0073de04` (appelant unique `FUN_00721d20`, rendu de fiche) trace **une
étoile à quatre branches** : `FUN_0073f140(…, 4)`, puis six quads
`FUN_008565dc` autour du centre `(int[param_1+0x264], int[param_1+0x268])`
décalés de `f = (DAT_019ac320 × f32[UI+0x11e50]) × 2`.

Ce qui manque pour la peindre sans l'inventer :

- la **valeur de `f`** : `DAT_019ac320` est une globale, `UI+0x11e50` est écrite
  par 36 fonctions différentes (`cases.py --dossier 0x11e50`) — aucun écrivain
  propre à la mise à niveau, donc aucune période ni amplitude établie ;
- la **taille des quads** (donc l'épaisseur des branches) : aucun des 6 quads
  n'est décrit par une constante du dump ;
- **quelles fiches** portent l'étoile : le seuil `0x23` (35 px) de `FUN_00721d20`
  n'a pas été rattaché à une colonne de `19_011`.

Les deux boîtes relevées sur la capture (`80 × 108` à `(255,400)..(335,508)` et
`58 × 94` à `(621,723)..(679,817)`) sont donc enregistrées telles quelles
(`MEASURED_STARS`), **non peintes** : `tests_mesure_capture` fige déjà le constat
`level_up_has_no_blue_star_animation_in_its_table`. Mouvement et forme exacts
restent des inconnues chiffrées.

## Tests

`cargo test --locked -p reborn-app level_up` : **27 passés, 0 échec**, dont
`level_up_peint_le_fond_mesure` (panneau ancré en bas, intérieur 1424 × 605,
titre / chiffres / bouton mesurés, `MESSAGE` et `DECOR` restés au modèle). Les
tests du lot -5 (`tests_mesure_capture`) sont conservés tels quels : ils figent
la mesure, pas l'ancienne géométrie.
