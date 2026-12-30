# Relais · lot `b4-fond-zoom-2` (écart B4, second tour)

Branche `agent/b4-fond-zoom-2`. Un seul écart : **B4** — l'échelle du fond de la
boutique P19 et les acteurs pendant qu'elle est ouverte. Périmètre écrit :
`crates/reborn-app/src/loading/village.rs`, `research/147-b4-fond-zoom-2.md`,
ce fichier. Aucune capture ; tout vient de `libiceage.so` et du cache local.

## Réponse aux deux points du relais

| Question | Réponse sourcée |
|---|---|
| `0078b830/0078b868` appliquent-ils `+0x254` à la taille ou à la métrique ? | **À la métrique seulement.** Les deux rendent `taille_fmodule × *(float*)(sheet + 0x254)` (2,0 pour `/58` entrée 6). `0052b70c` s'en sert comme **pas** de boucle (235,2 × 58,8), tandis que le dessin passe par `008565e4(0,7)` → `00856964` → `0078bdb4` → `0078bf88` → `0078c64c` → `0078c814`, qui prend la taille **brute** du module (`+0x1d0/+0x1d8` = 168 × 42) × l'échelle 0,7 et **ne lit jamais `+0x254`** : la bande peinte fait 117,6 × 29,4. |
| `DAT_019ac320 = 0,7` est-il le seul facteur de dessin ? | Oui pour le dessin (008565e4). Le 2,0 n'entre que dans le pas, et `004c78b8` (0,5) n'est pas appelé dans ce bras. |
| Une garde pour les acteurs en boutique ? | **Aucune.** `0052adb0` appelle `0052b70c`, saute `0052ba68`, puis appelle **`0052bde0(UI, 0)`** → `00551f60(UI, 0, 0, 0, 0)` avec `param_5 = 0`, donc **sans filtre** : toute la couche 0 est dessinée (marcheurs, oiseaux). `0071c050` ne teste que `+0x2a0` (jamais posé par P19). |
| Alors pourquoi ne les voit-on pas dans l'original ? | Parce que **P19 les recouvre** : `19_019` fiche 83 (`36_002` frame 0) occupe 924 × 555 à `(14, 57)` sur un canevas de référence 960 × 640. Ils sont dessinés **avant** la pile de panneaux. |

## Correctif livré

`crates/reborn-app/src/loading/village.rs`, étape `Market` :

```rust
let scale = zoom;                                                       // 0,7
let step = SHOP_BACKDROP_TILE.map(|v| v * zoom * SHOP_BACKDROP_METRIC);  // 235,2 × 58,8
```

- nouvelle constante `SHOP_BACKDROP_METRIC = 2.` (provenance `006e21f8` →
  `00795324` → `+0x254`) ;
- `shop_backdrop_tiles` prend le **pas** au lieu de l'échelle, comme `0052b70c`
  qui calcule son pas avant la boucle ;
- la tuile peinte repasse à 168 × 0,7 = **117,6 × 29,4**, le pas reste
  235,2 × 58,8 : les deux bandes de la frame 32 (42 × 0,7 = 29,4 d'écart)
  ferment le pas en y, et la moitié du pas en x reste au fond uni que
  `0073f004` / `00740224` peignent avant (`0052adb0`).

C'était la même confusion que celle des marcheurs de [107](../../research/107-v1-taille.md) :
le facteur de feuille avait été appliqué deux fois (au pas **et** au dessin).

## Ce qui n'est pas corrigé, et pourquoi

- **Les acteurs restent dessinés en boutique.** C'est le comportement de
  l'APK, prouvé instruction par instruction (`0052adb0` → `0052bde0` →
  `00551f60` sans filtre). Écrire une garde serait une invention interdite par
  `AGENTS.md` ; la source manquante est le placement du HUD sur une fenêtre
  plus large que 960 × 640 (entrée `UNKNOWNS` ci-dessous).
- **La caméra reste `CENTER`** (point ouvert du lot 143, inchangé).

## Contrôles

```bash
cargo test --locked -p reborn-app the_shop      # 2 tests, ok
cargo test --locked -p reborn-app               # 97 tests, ok
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Vérifié : la donnée se charge (`58_006`, frame 32, fmodule `0x20` 168 × 42,
facteur 2,0 de la feuille), le pas et la bande peinte sont testés séparément,
le canevas 960 × 640 et 1170 × 640 restent couverts par le pas, le village
revient à son échelle hors de `Market`.
Non vérifié : le rendu à l'écran — le propriétaire juge l'écran.

## Entrée proposée pour `UNKNOWNS.md` (fichier de l'intégrateur)

> **U-B4-4 — acteurs visibles en boutique.** `0052adb0` appelle `0052bde0`
> puis `00551f60(UI, 0, 0, 0, 0)` dans le bras « boutique » : tous les objets
> de la couche 0 (marcheurs `006cc45c`, oiseaux `00676b04`) sont dessinés,
> sans filtre (`param_5 = 0`). Ce qui les cache dans l'original est le panneau
> P19 lui-même (`19_019` fiche 83, `36_002` frame 0, 924 × 555 à `(14, 57)`).
> Il manque la source du placement du HUD sur une fenêtre plus large que le
> canevas de référence 960 × 640.

## Commande de lancement et ce que le propriétaire doit voir

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Boutique ouverte : la bande d'eau peinte est **deux fois plus petite** qu'au lot
précédent (168 × 0,7 = 117,6 sur 29,4 au lieu de 235,2 sur 58,8), répétée au
pas de 235,2 × 58,8 — les bandes se suivent verticalement et laissent, entre
deux colonnes, la moitié du pas au fond uni de la boutique. Le reste de l'écran
(panneau P19, textes, onglets) est inchangé. Les marcheurs et les oiseaux
restent dessinés derrière le panneau : c'est le comportement de l'APK, pas un
oubli.
