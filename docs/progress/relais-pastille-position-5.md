# Relais `pastille-position-5` — la hauteur d'étiquette passe à −88

Consigne : [`docs/prompts/relais-pastille-position-5.md`](../prompts/relais-pastille-position-5.md).
Note de recherche : [`research/163-pastille-position-5.md`](../../research/163-pastille-position-5.md).
Lot précédent : [`relais-pastille-position-4.md`](relais-pastille-position-4.md)
(`h = −44`, fusionné).

Retour du propriétaire (essai du 30 décembre) : « **c'est toujours bien trop
bas** », après trois tours qui n'ont bougé que `h`.

## 1. Les trois pistes, chiffrées

| piste | résultat | écart |
|---|---|---|
| **A** facteur de feuille `+0x254` | la feuille de la pastille est `/24` (`0070fa8c` → `00457c9c(local_50, &DAT_0165c6d1, 3)`, entrée 4 = `24_004`) ; `007933ac` initialise `+0x254` à **1,0** et seules `/30`, `/36`, `/28` (`006e1844`) et `/46`…`/68` (`006e21f8`) l'écrasent | **0 px** |
| **B** ancrage | `0078c64c` = `origine + décalage_fmodule × échelle`, aucun `− w/2` ; `0078c814` garde le coin | **0 px** |
| **C** ce que mesure `h` | `lignes = 2` ✔ ; `m_1` vient de la **police de la définition** (`−40`), pas de celle de l'étiquette ; `rect.y` n'est **jamais écrit** | **44 px** |

Détail de la piste C :

- `y(k = 0) = 0` dans les huit polices ; `y(k = 1)` vaut −25 / −28 / **−40** /
  −11 / −21 / −23 / −8 / −22 selon la police (`1_001` … `1_009`, `1_000`) ;
- `0070bdd0` lit `m_0` / `m_1` avec `006660c8` / `00665f6c` (police de la
  **définition**) et `m_dernière` avec `def+0xb8` + `def+0x12c` (police de
  l'**étiquette**) : deux polices différentes. Le lot 160 prenait
  `m_1 = m_dernière = −22` (`h = −44`) ;
- `0078baac` sort sur `font+0x200 == 0` (ELF `68bab4`) et cette table n'est
  jamais allouée (`+0x2c1 = 0x0d > 0`) : le créneau `sp + 0x64` de `0070bdd0`
  n'a **aucun écrivain** (désassemblage brut : `add x3, sp, #0x60` à
  `60c0dc`, `ldr w8, [sp, #0x64]` à `60c39c`). `h = min(pile, −22, −62)`.

## 2. Mesure sur les captures de l'original (hors dépôt)

`screenshot-2026-12-26_22-03-58` : canevas 960 × 600 (la bulle de 60 px y
mesure 73 px sur une capture 1168 × 730), centre de la pièce à **129 px** de
capture au-dessus du coin bas de l'empreinte → **106 px de canevas** →
**113 px** dans le repère du client → `h = 113 − 34 = −79` (pivot au bord du
dessus : `−95`).

Valeur retenue : **−88**, entre les deux et double du lot 160.

## 3. Chiffré : obtenu / attendu

| | lot 160 | ce lot |
|---|---|---|
| point de la pastille, échelle 1 | `[320, 402]` | `[320, 358]` |
| bulle 60 × 61 (origine) | `[291, 372]` | `[291, 328]` |
| pièce 39 × 38 (origine) | `[302, 383]` | `[302, 339]` |
| point en boutique (`× 0,7`) | `[320, 415,2]` | `[320, 384,4]` |
| point à zoom caméra 2,2 | `[320, 349,2]` | `[320, 252,4]` |

## 4. Fichiers touchés

- `crates/reborn-app/src/loading/village.rs` : `VALUE_METRIC_Y = -40.`,
  `BADGE_LABEL_HEIGHT = -88.`, tests
  `the_label_height_is_the_last_line_plus_the_second_metric` et
  `the_ready_badge_rises_by_the_label_height_at_the_world_scale`.
- `research/163-pastille-position-5.md`, ce fichier.

**Non modifié** : l'aframe `(0, −34)`, l'ancrage des modules, le point de pose
(`0073c23c`), `quest::SCALE`, `walkers.rs`, `hud.rs`.

## 5. Commandes lancées et résultats

```bash
cargo test --locked -p reborn-app loading::village   # ok, 0 échec
./dev check                                          # sortie 0
```

`./dev check` : garde Git, liens Markdown, format des modules, build, tests,
Clippy et tests Python verts (`115 + 114 + 76 + 23 + …` tests Rust, `Ran 85
tests in 6,7 s` côté Python, aucun `FAILED`). **Aucune capture du client**
n'est prise : le rendu est jugé par le propriétaire.

Contrôle complémentaire de la mesure (§5.1 de la note) : le relevé par
masques de couleur sur la capture de l'original redonne huit pastilles dont
la pièce mesurée tombe à `209,9` px de canevas, et le pied de la plateforme
entre `312` et `337` px — soit `|h|` entre **75 et 102**. La valeur `−88`
retenue est au milieu de cette plage (114 px de canevas, à ±13 px).

## 6. Ce qui reste ouvert

- `rect.y` est une **pile non initialisée** dans l'original : les deux
  candidats lisibles bornent `h` à `−62`. Si la pastille est maintenant trop
  haute, c'est cette borne qu'il faut prendre.
- La mesure sur capture ne descend pas sous `±13 px` de canevas (`|h|` entre
  75 et 102) : le pied de l'empreinte est peint, il n'a pas de bord exact. Une
  valeur plus fine demanderait une capture de l'original cadrée sur un habitat
  isolé, ou l'exécution du jeu d'origine.
- La police exacte de `006660c8(def)` n'est pas établie (`−40` = minimum des
  huit tables) ; la table code → glyphe (`font+0x230`) des blobs de police est
  vide (compte nul à l'octet 10474).
- Le fondu `UI+0xacd` de `0070d28c`.

## 7. Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Quand le décompte de production est à zéro (« Prêt »), la bulle bleue et sa
pièce se posent **122 px au-dessus** du coin bas de l'empreinte de l'habitat à
l'échelle 1 (34 px d'aframe + 88 px de hauteur d'étiquette), soit **85,4 px**
en boutique — 44 px de plus (30,8 px en boutique) que le lot 160. Si la
pastille est maintenant trop haute, la borne des métriques est `h = −62`.
