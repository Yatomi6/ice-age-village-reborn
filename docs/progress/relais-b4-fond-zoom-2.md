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
| Alors pourquoi ne les voit-on pas dans l'original ? | Deux raisons cumulées : le **cadrage** de `00552ddc(UI, 1)` = `DAT_019860d0 × (−159, −370)` = **(−159, −370)** (valeur initiale 1,0 de `DAT_019860d0`, `0000803f` dans la bibliothèque), qui n'était pas appliqué — le client gardait `CENTER` (−56, 147) — et qui pousse les acteurs de +156 px vers le bas, **sous l'écran** ; puis **P19** (`19_019` fiche 83, `36_002` frame 0, 924 × 555 à `(14, 57)`), dessiné après eux. |

## Correctif livré

`crates/reborn-app/src/loading/village.rs`, étape `Market` :

```rust
let scale = zoom;                                                       // 0,7
let step = SHOP_BACKDROP_TILE.map(|v| v * zoom * SHOP_BACKDROP_METRIC);  // 235,2 × 58,8
clear_background(SKY);                                                  // l. 513813
```

- nouvelle constante `SKY` = fond d'effacement du binaire (voir plus bas) ;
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

### Le fond d'effacement : bleu ciel, pas noir

Le binaire efface l'image en bleu ciel à chaque tour :
`glClearColor(0x3e24a4a5, 0x3f2dadae, 1.0, 1.0)` + `glClear(0x4000)`
(l. 513813) = RVB (41, 173, 255). Le client effaçait en (18, 22, 28).
`Projection::draw` appelle maintenant `clear_background(SKY)` ; test
`the_frame_is_cleared_with_the_sky_colour_of_the_binary`.

### Le cadrage de P19 : essayé, retiré

`00552ddc(UI, 1)` pose bien `DAT_019860d0 × (−159, −370)` = (−159, −370)
(`DAT_019860d0` vaut 1,0 : `0000803f` dans la bibliothèque) dans l'ancre
(`008699d4`, copie des deux premiers flottants). Mais avec ce cadrage le coin
projeté de la carte tombe à `y = 327` et `0052b70c` ne remonte jamais avant
son origine : la moitié haute de l'écran restait au fond d'effacement. Le
propriétaire l'a vu d'abord noir, puis, le fond rétabli, **bleu** : « ce n'est
pas mieux ». Dans le jeu, l'eau couvre le haut : le monde **garde `CENTER`**
(coin à `(−589,6 ; −34,9)`), et la constante a été retirée.

## Ce qui n'est pas corrigé, et pourquoi

- **Les acteurs ne sont pas retirés du dessin.** C'est le comportement de
  l'APK, prouvé instruction par instruction (`0052adb0` → `0052bde0` →
  `00551f60` sans filtre). Écrire une garde serait une invention interdite par
  `AGENTS.md`.
- **Le haut de l'écran n'est plus une bande** : avec `CENTER`, la première
  rangée d'eau tombe à `y = −34,9` et le pavage couvre tout le canevas.
- **Le remplissage `00740224`** n'est appelé que
  si `DAT_019ac29a` est levé, ce qui n'arrive pas dans une installation
  normale (entrée `UNKNOWNS` ci-dessous).

## Contrôles

```bash
cargo test --locked -p reborn-app the_shop      # 2 tests, ok
cargo test --locked -p reborn-app               # 98 tests, ok
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Vérifié : la donnée se charge (`58_006`, frame 32, fmodule `0x20` 168 × 42,
facteur 2,0 de la feuille), le pas 235,2 × 58,8 et la bande peinte 117,6 × 29,4
sont testés séparément, le coin projeté tombe à `(−589,6 ; −34,9)` et le
canevas 960 × 640 comme 1170 × 640 sont couverts de haut en bas, le fond
d'effacement vaut (41, 173, 255), le village revient à son échelle hors de
`Market`.
Non vérifié : le rendu à l'écran — le propriétaire juge l'écran.

## Entrée proposée pour `UNKNOWNS.md` (fichier de l'intégrateur)

> **U-B4-4 — cadrage de la boutique.** `00552ddc(UI, 1)` pose
> `DAT_019860d0 × (−159, −370)` = (−159, −370) dans l'ancre, mais avec ce
> cadrage `0052b70c` ne peint l'eau qu'à partir de `y = 327` et laisse le
> haut de l'écran au fond d'effacement (bleu ciel) : le propriétaire a écarté
> les deux états. Il manque l'écrivain qui remet l'ancre au centre du village
> avant le dessin, ou la preuve que l'eau doit couvrir autrement.

## Commande de lancement et ce que le propriétaire doit voir

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Boutique ouverte : plus de bande en haut — le fond couvre tout l'écran depuis
`y = −34,9`, avec les bandes d'eau de 117,6 × 29,4 au pas de 235,2 × 58,8 et,
entre elles, le **bleu ciel** du fond d'effacement (41, 173, 255) au lieu du
noir du client. Le village revient au centre `CENTER` (−56, 147) et garde son
échelle 0,7 ; le panneau P19, ses textes et ses onglets sont inchangés.
