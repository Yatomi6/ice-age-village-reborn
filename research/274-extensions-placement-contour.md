# 274 — Placement de P14 (`19_020`) et contour bleu de la parcelle visée

Lot `extensions-territoire-2` (retours du propriétaire après essai du lot
`extensions-territoire`, [269](269-extensions-territoire.md)).
Sources : dump local `~/tmp/reborn-exports/all.txt` (hors dépôt), table
`19_020` du cache local, et **une capture de l'original** prise dans Waydroid
(`tools/orig_capture.py shot`), 1920 × 1080, hors dépôt (`/tmp`).

## 1. Ce qui était faux

| Défaut | Ce que faisait le client | Ce que fait l'original |
|---|---|---|
| Abscisse des deux cartes | `x` de la table : 382 et 595, soit 213 unités d'écart pour des cartes de 214 de large : **elles se touchaient** | `00516210` les déplace : 447 et 738 (291 d'écart), laissant un jour entre elles |
| Libellés et prix | centrés sur les zones 7/9 et 13/15 de la table (285 et 498) | centrés sur les cartes (`00516210` lit les fiches 24 et 25, zones de 213 × 250 centrées sur les cartes) |
| Échelle du décor | facteur « HD » 4/3 inventé au lot précédent sur les fiches 0 et 3 | `0054313c` : échelle 1, sauf bit 0/1 des drapeaux (`word[28]`) → `largeur logique / 960`, `hauteur logique / 640` |
| Étalement en X | `x × écran / 960` sur toutes les fiches | `005536bc` : décalage seulement sous drapeau (`word[28]` ou mot d'alignement `word[26]`), bord droit sous bit 1 (`largeur − 960`) |
| Montants | `price.to_string()` (« 10000 ») | `00730534` : séparateur de milliers localisé (`MainNumberSeperator10000` → « 10 000 », « 50,000 » en anglais, visible sur la capture) |
| Troisième carte | toujours peinte | variante 3 (première extension offerte) : une seule carte, à l'abscisse de la fiche 12 (595), fiches 12..17 retirées |

## 2. Mesure de l'original (1920 × 1080)

L'original tourne en Waydroid ; la fenêtre est capturée en 1920 × 1080.
`00743f98` fixe pour cet écran `DAT_0198695c = 640` et
`DAT_01986960 = 1137` (largeur logique), soit **1,688 px par unité logique**
dans les deux axes (vérifié : carte de 214 → 346 px visibles, barre verte de
55 → 79 px, haut de carte à 524 px = 311 unités).

| Élément | Fiche | Attendu par la table | Mesuré sur l'original | Fraction de largeur |
|---|---|---|---|---|
| Cadre blanc `30_003` f0 | 0 | (484, 356), 768 × 577 | x 602..1753, y 171..1018 (682 × 502 unités), centre (697, 352) | 0,313..0,913 |
| Panneau bleu `28_002` f16 | 3 | (580, 328), 564 × 422 | x 618..1737, y 231..974 (663 × 440 unités), centre (697, 357) | 0,322..0,905 |
| Croix `28_000` f12 | 1 | (909, 92) | centre (1712, 156) → (1014, 92) | 0,892 |
| Sabre-tooth `36_000` f2 | 2 | (470, 332) | bord orange droit à 352 unités (le client : 246) | 0,309 |
| Carte glands `28_001` f0 | 6 | 447 (après `00516210`) | centre 927 px → 549 unités, 346 px de large | 0,483 |
| Carte pièces | 12 | 738 | centre 1419 px → 840 unités | 0,739 |
| Barres vertes `28_000` f53/f54 | 8/14 | y 542 | y 906 px = 537 unités (haut à 867 px = 514, attendu 514) | 0,839 |
| Libellé « Acorns » | 7 | zone 285..473 | centre 933 px → 553 unités, **centré sur la carte** | 0,486 |
| Titre / message | 5/4 | zones 266..916 / 268..918 | centrés à 1176 px → 0,612 de la largeur | 0,612 |

Deux constats :

1. **L'ordonnée est exacte** au pixel près pour toutes les fiches (haut de
   carte 311, haut de barre 514, croix 92) : `y` de la table = unité logique.
2. **L'abscisse est uniformément décalée de +103 unités** (+174 px) par
   rapport à la table, **sans aucun étalement** : l'écart entre les deux cartes
   mesuré (291 unités) est exactement celui de `00516210` (738 − 447). Le même
   décalage se retrouve sur la croix (909 → 1014, +105) et sur le personnage
   (+106). Le cadre (682 unités au lieu de 768) et le panneau bleu (663 au lieu
   de 564) ne suivent en revanche ni l'un ni l'autre : leurs deux centres
   tombent sur la même abscisse (697) et le panneau bleu remplit le cadre.

Ce que le client applique : `005536bc` (décalage d'alignement) et `0054313c`
(échelle) tels quels, plus les déplacements de `00516210`. Ce modèle est celui
de la barre du HUD, validée par le propriétaire : la position du montant de
glands (`word 60` de `19_000`, `x = 745` → 0,779 de la largeur) tombe à 0,7786
sur la même capture de l'original : l'étalement en X est donc bien la règle de
l'interface. **L'écart résiduel de P14** (décalage de +103 unités, cadre et
panneau interne redimensionnés) vient d'une passe propre aux panneaux
(`005e0850`, 66 Ko, non décodée) et reste ouvert : voir U089.

## 3. Règle des fiches de `19_020`

- Mot 28 (image) / mot 12 (texte) = drapeaux : bit 0 → `(largeur × x) / 960 − x`
  et échelle `largeur / 960` ; bit 1 → idem en Y sur 640 (`005536bc`,
  `0054313c` ; `DAT_019860d0` vaut 1 pour un écran ni minuscule ni géant).
- Mot 26 (image) / mot 10 (texte) = alignement : bit 0 et bit 2 → même
  étirement ; bit 1 → bord droit `largeur − 960` ; bit 3 → bord bas
  `hauteur − 640`.
- `19_020` : fiche 0 `word[28] = 3` (étirée en X), fiches 1, 3, 6, 8, 12, 14
  `align = 5` (étirées en X), fiche 2 (personnage) sans drapeau, textes 4/5
  sans drapeau.

## 4. `00516210` — variantes et déplacement des cartes

| Variante | Déclencheur (`005f7218`) | Fiches | Abscisse | Retirées |
|---|---|---|---|---|
| 3 | `0051713c(1, 1) == 0` (première extension offerte) | 6, 8, 10 | `word[2]` de la fiche 12 = 595 | 12 (et 18) |
| 0 | sinon (glands + pièces) | 6, 8, 10 / 12, 14, 16 | `fiche 24 x + w/2` = 447 / `fiche 25 x + w/2` = 738 | 18 |

`00516210` remplace aussi la trame des montants (`word[6] = 0x69` = 105,
`24_004` f105 dans les fiches 10 et 16) et pose `word[7] = 1` sur la fiche 15.

## 5. Contour bleu de la parcelle visée (`0065c36c`)

`005f68d0` (gestion du doigt) parcourt la liste des sélections
(`UI + 0x238..0x240`) ; au cas `0x4e` (un `land_lock`), il lit l'objet
sélectionné `UI + 0x1e08`, prend ses dimensions (`+0x13c` = 7, `+0x13a` = 14)
et la couleur `0x28adff` en monde glace (`0xd0e241` en monde dino), puis
appelle `0065c36c(0.5, grille, x, y, 7, 14, couleur, 10)` : **dix traits par
côté, décalés d'un pixel, alpha 0,5**. `005f7218` fait de même pendant le
décompte qui précède P14.

Chronologie d'un tap :

1. `00621598` sélectionne la parcelle (`UI + 0x1e08`) et arme
   `UI + 0x1778 = 300` (ms).
2. Chaque image pendant ces 300 ms, `005f7218` décrémente le compteur de
   `*(int *)(UI + 0xcc0)` et **peint le contour** ; le panneau n'est pas
   encore ouvert.
3. Le compteur tombe à 0 → `00516210(UI, variante)` ouvre P14. La parcelle
   reste l'objet sélectionné, donc le contour reste peint (cas `0x4e` de
   `005f68d0`) tant que P14 ou la confirmation `006f36cc` sont ouverts.
4. Fermeture sans achat, ou `00517218` (acceptation, `land_paid`) : la
   sélection est relâchée, le contour disparaît.

Le client suit cette chronologie : `begin_land_select` (sélection + 300 ms),
`step_land_select` (décompte appelé chaque image par `finish_land_reveal`),
`land_selected()` qui renvoie la parcelle sélectionnée dès le tap, et
libération à la fermeture (`land_panel_click` / `land_click` → `Close`,
`land_paid`).

## 6. Confirmation (`MainLand_Expansion_Confirmation`)

La clé `MainLand_Expansion_Confirmation` existe en `.LANG`
(« Acheter cet agrandissement pour %d \[29] ? ») mais **n'est citée par aucune
fonction du dump** (`cases.py --str` : 0 fonction). `00517a30` cite
`MessageLandExpansionConfirm` (« Acheter cet agrandissement ? »), que le client
garde donc. Voir U088.

## 7. Implémentation

- `crates/reborn-app/src/loading/land_dialog.rs` : `layout()` (`005536bc` +
  `0054313c`), `card_x()` (`00516210`), suppression du facteur HD 4/3 et de
  l'étalement généralisé, libellés et prix centrés sur les cartes, montants
  formatés par `coin_price::amount` (`00730534`), carte unique de la variante 3.
- `crates/reborn-app/src/loading/hud.rs` : `land_pick` / `land_wait`
  (`UI + 0x1e08`, `UI + 0x1778`), `begin_land_select`, `step_land_select`,
  `land_selection`, `land_wait_step`, `LAND_TAP_DELAY_MS = 300`, libération
  du contour à la fermeture et à l'achat.
- `crates/reborn-app/src/loading.rs` : clic libre → `begin_land_select`,
  décompte dans `finish_land_reveal`.
- Tests : `land_dialog::tests` (3 : positions des fiches, cartes des deux
  variantes, alignement des textes), `hud::tests_land` (2 : sélection du
  contour, décompte de 300 ms).

## 8. Captures (hors dépôt)

```bash
REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp/land-v4 \
  cargo test --locked -p reborn-app land_expansion_capture -- --ignored --nocapture
```

- `/tmp/land-v4-contour.png` : parcelle (14, 0) encadrée en bleu au moment du
  tap, P14 pas encore ouvert.
- `/tmp/land-v4-panel.png` : P14 variante 3 (première extension offerte).
- `/tmp/land-v4-panel-2.png` : P14 variante 0, deux cartes à 447 et 738, prix
  « 10 » et « 10 000 ».
- `/tmp/land-v4-confirmation.png`, `-confirmation-2.png` : confirmation P3,
  contour encore peint.
- `-animation.png`, `-achetee.png` : animation `58_004` puis parcelle achetée.

## 9. Limites

- Le décalage horizontal de +103 unités et le redimensionnement du cadre et du
  panneau interne de l'original ne sont pas reproduits (U089).
- Le son `sfx_scrat_expand` n'est pas joué (aucune sortie audio du client) et
  la remise VIP reste à 0 % (U088).
- La largeur de carte forcée à 212 par `00516210` (`213 & ~1`) n'est pas
  appliquée : 2 unités d'écart (1 %).
