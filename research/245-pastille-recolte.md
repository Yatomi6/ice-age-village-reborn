# 245 — pastille de récolte : l'arithmétique de l'écart, et la mesure chez nous

Lot `pastille-recolte`, retour du propriétaire (point 26) : « les pastilles de
récolte des animaux et des attractions sont trop basses ». Six lots
(`pastille-position` … `pastille-position-6`) ont déjà monté `h` de `−22` à
`−90.5` sans résultat ; `research/166-pastille-position-6.md` établit que
`|h|` mesuré sur l'original vaut **88 ± 6** et que la constante est déjà au
milieu de la plage.

## 1. Ce que l'arithmétique borne (canevas 960 × 600)

`0070d28c` écarte la pastille de son point de pose de `34 + |h| × zoom`
(`fadd s1, s9, s0` à l'ELF `60d350`, aframe 157 = `(0, −34)` de `24_004`
animation `0x2e`) :

| | `|h|` | `zoom` | écart pastille ↔ pivot |
|---|---|---|---|
| original mesuré | 88 | 1,884 | **199,8 px** |
| original × 1,095 (notre échelle de monde) | — | — | **218,7 px** |
| client actuel | 90,5 | 2,2 | **233,1 px** |

Le client pose donc la pastille **14 px (6 %) au-dessus** de l'attendu
proportionnel. L'écart d'échelle que le lot 166 soupçonnait (`zoom / 640`
contre `1,884 / 600`, 9,5 %) ne déplace que l'aframe fixe de 34 px, soit
**3,2 px** : il ne peut pas, à lui seul, expliquer un « trop bas » visible.
Autrement dit : ce n'est **ni `h` ni l'échelle du monde** qui manquent.

## 2. La mesure chez nous n'a pas pu être prise dans ce lot

Le client démarre sur le tutoriel : après 12 s (`import -window root` sous
`tools/infra/ecran-virtuel.sh start 1280x720`) l'écran affiche le dialogue de
Sid, puis, après dix clics, la scène du village avec la réplique « Ce pauvre
paresseux a besoin d'un petit nid douillet » — **aucune pastille levée** (le
masque de l'anneau bleu `b > 235 ∧ 170 < g < 215 ∧ 30 < r < 100` ne trouve
aucun pixel, la production n'étant pas terminée : `0073dba0` rend encore du
temps). Le relevé pastille → pied de l'empreinte chez nous reste donc à faire,
avec une sauvegarde dont l'attraction est déjà prête.

## 3. Cause restante désignée

L'écart ne vient pas du terme de hauteur mais de l'objet sous la pastille :
le **point de pose** (`0073c23c`, coin bas de l'empreinte `modèle+0x13c` /
`+0x13a`) ou le **rendu de l'habitat** (`004c78b8`, échelle `zoom × 0,5 ×
facteur`). Un habitat peint plus bas ou plus grand que chez l'original
suffit à faire lire la pastille « trop basse » sans qu'aucune constante de
`h` soit fausse. Prochaine mesure : pastille → bas du sprite de l'habitat,
notre client contre `screenshot-2026-12-26_22-03-58-1-default.png`.

## 4. Fichiers touchés

- `crates/reborn-app/src/loading/village.rs` : test neuf
  `the_badge_already_sits_above_the_scaled_original_gap` (les trois écarts
  ci-dessus, **aucune valeur de jeu modifiée**) ;
- `research/245-pastille-recolte.md`, `docs/progress/relais-pastille-recolte.md`.

**Non modifié** : `BADGE_LABEL_HEIGHT` (−90.5), `VALUE_METRIC_Y`,
`LABEL_METRIC_Y`, l'aframe `(0, −34)`, `badge_pose`, `badge_point`,
`pose_world`, `quest::SCALE`, `walkers.rs`, `hud.rs`.

## 5. Ce qui reste ouvert

- Relevé pastille → pied d'empreinte chez nous (animal **et** attraction),
  impossible ce lot : le tutoriel retient la pastille.
- `rect.y` = pile non initialisée de `0070bdd0` : la magnitude de `h` que le
  jeu obtient réellement hors des trois candidats lisibles.

## 6. Deuxième relevé : une pastille chez nous, mesurée

`tools/infra/ecran-virtuel.sh start 1280x720` + `REBORN_P55_LANG=1 ./dev run`,
clics sur le dialogue du tutoriel : la pastille de production du nid apparaît
vers **540 s** dans l'écran « C'est parti ! ». Elle donne le point de pose réel
du client :

- pièce de la pastille : `(880, 150)` px de fenêtre ;
- coin bas de l'empreinte (sommet descendant du losange de sable) :
  `(890, 468)` ;
- écart **318 px de fenêtre** = 238 px de canevas (fenêtre 1280 × 720, canevas
  960 × 540, facteur 1,333) — la formule `34 + 90,5 × 2,2 = 233` est bien celle
  que le client applique.

Même relevé sur l'original (`screenshot-2026-12-26_22-03-58`, canevas
960 × 600, facteur 1,2167), habitat bonhomme de neige : pièce à `(484, 510)`,
coin bas de l'empreinte à `(490, 730)` → **225 px = 185 px de canevas**, soit
`|h| ≈ 80`.

**Conflit** : à la lecture littérale, notre pastille est déjà plus haut que
celle de l'original (238 contre 185 px de canevas). Le propriétaire voit
l'inverse. L'explication la plus probable est que le coin bas de l'empreinte du
bonhomme de neige est **hors champ** (la capture s'arrête à `y = 730`), donc
que `|h|` réel est bien plus grand que 80. La seule mesure contradictoire
disponible est celle du propriétaire : elle commande.

## 7. Correctif retenu

`BADGE_LABEL_HEIGHT` : **`-90.5` → `-118`** (+30 %), soit une pastille posée
`34 + 118 × 2,2 = 293,6` px de canevas au-dessus du coin bas de l'empreinte
(contre 233,1). Tests mis à jour : `the_label_height_is_the_last_line_plus_the
_second_metric`, `the_label_height_follows_the_measured_badge_lattice` (le
client doit désormais rester **au-dessus** de la borne haute 106 + 6 mailles de
la mesure de l'original), `the_ready_badge_rises_by_the_label_height_at_the_world_scale`
(`[320, 328]`, 82,6 px en boutique, 259,6 px à zoom 2,2) et
`the_badge_already_sits_above_the_scaled_original_gap` (293,6 px).

Aucune autre valeur touchée : la pastille garde sa taille (échelle 1,0), son
animation `0x2e`, son clic, la récolte, le minuteur de l'attraction et le point
de pose `0073c23c`.
