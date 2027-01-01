# 269 — Extensions de territoire (`land_lock`)

Lot `extensions-territoire` (problème B des problèmes du 1er janvier 2027).
Sources : dump local `~/tmp/reborn-exports/all.txt` (hors dépôt) et tables du
cache local. Aucune valeur n'est reprise d'une capture.

## 1. Le geste du joueur

| Étape | Fonction | Ce qu'elle fait |
|---|---|---|
| tap sur une parcelle verrouillée | `005522d0` | choisit l'objet sous le doigt ; les `land_lock` (+`0x2ab` = 1, `+0xe4` = 0) sont sélectionnables |
| panneau du prix | `005f7218` → `00516210` | ouvre P14 (`00497640(0x14)`), trois variantes : 3 (prix nul), 0 (glands), 2 (autres) ; `0051713c` donne le prix |
| achat en glands | `00517a30` | `008087d0(monnaie, 1, −prix)` contrôle le solde ; solde suffisant : dialogue `006f36cc` avec `MessageLandExpansionConfirm` et les boutons `MessageCashConfirmYes` / `MessageCashConfirmCancel` ; sinon `MessageIAP_Popup_ConnectionFailedCash` avec le montant manquant (`+0x9cc`), son `sfx_ui_denied` et fermeture de P14 |
| acceptation | `00517218` | débite `008085cc(monnaie, 1, −prix)`, incrémente le compteur `profil + 0x2b4` des extensions (ou `+ 0x2b8` en monde dino), `sfx_buck_expand`, `0051744c` (effet de révélation) |
| achat en pièces | `00517870` | même chose avec la monnaie 0 (`0083b0e8` au lieu de `0083a9a8`) |
| fin de révélation | `004e590c` (`UI + 0xa41`) | `0050f44c(UI, +0x470)` ouvre la parcelle |
| ouverture de la parcelle | `0050f44c` | `0065cf68(grille, x, y, 7, 14, 0x400)` puis quatre `004c829c` |

`0050f44c` appelle `004c829c` en `(x, y ± 14)` et `(x ± 7, y)` : la parcelle
suivante est une **voisine bord à bord**, jamais une diagonale. `004c829c`
refuse ce qui est hors grille (`0065d268`).

## 2. Adjacence et limites

- `004bba68` lit les parcelles de `start.data` et crée un `land_lock` par
  parcelle ; `004c743c` rouvre chaque `land_lock` dont `+0xe4 == 1` sur
  7 × 14 (`0068455c`, `+0x13c` = 7, `+0x13a` = 14).
- `004c6dc4` pose au chargement les trois verrous voisins `(14, 0)`,
  `(7, 14)`, `(0, 14)` avec `+0xe4 = 0` (profil neuf, deux parcelles
  `(0, 0)` et `(7, 0)`).
- Grille 98 × 98 (`walkers::SIDE` ; filtre de carte `004bba68` : 0x29, 0x37,
  0x45, 0x61). Une parcelle valide vérifie `0 ≤ x ≤ 91` et `0 ≤ y ≤ 84`, soit
  au plus 14 × 7 = 98 parcelles (96 extensions).
- Le compteur `_expansions` de la sauvegarde nuage (`006e914c`,
  `+0x2b4 + +0x2b8 − 2`) et le compteur mémoire `profil + 0x2b4` (monde
  glace) partent de 1 (deux parcelles de base). `004c743c` recalcule
  `+0x2b4 = nombre de land_lock ouverts − 1` au chargement (branches de
  correction 0x14 / 0x2b4).

## 3. Prix (monde glace, glands)

`0051713c(profil, param_2 = 1, param_3 = 1)`, `UI + 0x11fe8` nul :

```
compteur = profil + 0x2b4
compteur < 0x11 (17) : clé = 2 × (compteur − 1)
compteur < 0x1f (31) : clé = 0x1b4 + 2 × (compteur − 17)
compteur < 0x31 (49) : clé = 0x2fa + 2 × (compteur − 31)
sinon                : clé = 0x35c + 2 × (compteur − 49)
```

La clé indexe `21_000` via `0067cd78` (map `int → f32`) ; le flottant est
tronqué en entier, puis `0049ae38` ajoute la remise VIP
`int(prix × pct / 100)` (`LandExpansionPrice_Discount`, table `21_023`).
Valeurs de `21_000.bin` (cache local) pour les clés paires :

| compteur | clé | prix glands |
|---|---|---|
| 1 | 0 | 0 (première extension offerte) |
| 2 | 2 | 10 |
| 3 | 4 | 20 |
| … | … | +10 jusqu'à 99 (clé 30) |
| 17 | 0x1b4 | 105 |
| 18 | 0x1b6 | 110 |
| … | … | +5 jusqu'à 170 (compteur 30) |
| 31..48 | 0x2fa..0x31c | 170 |
| 49+ | 0x35c.. | 170 |

Avec `param_2 = 0` (pièces), la clé est paire+1 : `1, 3, 5, …` (0, 10 000,
50 000, … dans `21_000`). En monde dino (`+0x11fe8` non nul), la clé vaut
`0x230` (glands, 30 puis +5) ou 500 (pièces), plus le compteur `+0x2b8`.

`008087d0` refuse sans débiter si `solde + (−prix) < 0` ; `008085cc`
applique le débit ensuite.

## 4. État et sauvegarde

- Mémoire : compteur `profil + 0x2b4` (monde glace) / `+0x2b8` (dino),
  parcelle `+0xe4 = 1`, grille `0x400` effacé sur 7 × 14.
- Disque d'origine (`IceAgeMap`, research 27 et 142) : un objet `land_lock`
  par parcelle, premier mot i16 à 1 (ouvert) ou 0 (verrouillé). La carte du
  propriétaire contient `(0,0)` et `(7,0)` à 1, `(0,14)`, `(14,0)`, `(7,14)`
  à 0. Le reste des 18 octets est constant sur ces cinq entrées (`07 00 00 00`
  puis zéros).
- Le client lit ces `land_lock` ouverts à `REBORN_SAVE_ON=1` et les réécrit
  au moment de l'achat (entrée existante mise à 1, sinon ajout d'une entrée
  recopiée du modèle `land_lock` de la carte ; aucune valeur inventée).

## 4 bis. Interface d'achat (P14) et animation d'ouverture

### Panneau P14 (`19_020`, `00516210`)

Vingt-six fiches dans `19_020` : 0 fond `30_003` f0 (768 × 577), 1 croix
`28_000` f12 (54 × 54) à (909, 92), 2 personnage `36_000` f2 (562 × 572)
derrière le panneau, 3 panneau interne `28_002` f16 (564 × 422), 5 titre
(650 × 63 à 266, 140) et 4 message (650 × 70 à 268, 205). Deux cartes
monnaie (la troisième, fiches 18..23, n'est pas peinte : le monde glace n'a
que deux monnaies) :
- carte glands : fond 6 `28_001` f0 (214 × 258) à (382, 440), titre 7
  (188 × 30), illustration 10 `24_004` f105 (177 × 108), barre verte 8
  `28_000` f53 (214 × 55), prix 9 (177 × 47) ;
- carte pièces : mêmes fiches 12, 13, 16, 14, 15 à x = 595.
`00516210` choisit une variante selon la monnaie : 0 (glands et pièces,
`00517a30` et `00517870`), 2 (pièces seules) ou 3 (prix nul, première
extension) ; il joue `sfx_ui_select`. Libellés : titre
`MessageBuyExpansionTitle`, message `MessageBuyExpansion`, cartes
`MessageBuyExpansion1` (« Glands ») et `MessageBuyExpansion2` (« Pièces »),
prix avec l'icône inline (`\[29]` gland, `\[22]` pièce).

Le prix de chaque monnaie vient de `0051713c` : `param_2 = 1` (glands) donne
les clés paires de `21_000` (0, 10, 20, …) et `param_2 = 0` (pièces) les clés
impaires (0, 10 000, 50 000, …, 2 000 000 au compteur 16).

### Sol des parcelles ouvertes (`0052ba68`, `00551b38`)

`0052ba68` balaie une grille de **14 × 7 parcelles** depuis le pivot de la
première parcelle ouverte (`DAT_019ac5d0`). Les pas de balayage sont ceux des
parcelles elles-mêmes : colonne `0x10>>1` (`(168, 84)` = 7 cases en X) et
ligne `0x10` complet (`(−336, 168)` = 14 cases en Y) dans la branche standard
(`*(char*)(param_1 + 0x11fe8) == 0`) ; la branche dino (`!= 0`) divise aussi la
ligne par deux (`iVar24 >> 1`, `iVar16 >> 1`). Chaque case marque donc **une
parcelle 7 × 14** (`land_lock`, +0x13c / +0x13a) et `00551b38` choisit ses
frames d'après ses 4 voisines orthogonales (`±1` colonne = `x ± 7`, `±1` ligne
= `y ± 14`).

Marquer des blocs 7 × 7 (deux par parcelle) faisait prendre la moitié basse
d'une parcelle pour une parcelle voisine : au démarrage la parcelle `(0, 0)`
peignait un territoire blanc de plus que le débloqué, et une parcelle achetée
en Y ne joignait pas ses bords. La grille est donc indexée sur les parcelles
(`x + 7·col`, `y + 14·row`).

### Contour bleu de la parcelle sélectionnée (`0065c36c`)

`005f68d0` (gestion du doigt) et `005f7218` (attente de la carte) appellent
`0065c36c(0.5, 019ac2d8+0x390, x=UI+0x11f70, y=UI+0x11f6c, w, h, couleur, 10)`
tant que la parcelle verrouillée est l'objet sélectionné (`uVar7 == 0x4e`) :
`w`/`h` sont les dimensions du modèle `land_lock` (+0x13c/+0x13a = 7 × 14) et
la couleur vaut `0x28adff` en monde glace (`0xd0e241` en monde dino).
`0065c36c` projette les quatre coins `(x, y)`, `(x, y+h)`, `(x+w, y+h)`,
`(x+w, y)` avec la grille iso (`DAT_01986850 * (x − y)`,
`DAT_01986854 * (x + y)` — `GRID.half = [24, 12]`) puis peint chaque côté
`param_8 = 10` fois, décalé d'un pixel en X, avec alpha `0x3f000000` (0,5).

Le client le peint dans `village.rs` après le monde (`draw_line` ×10 par
côté) pour la parcelle de P14 ou de sa confirmation (`hud.land_selected()`) ;
le contour n'est pas conservé après la fermeture du panneau.

### Échelle HD du panneau (P14)

Comme le fond de P3 (`unit * HD`), le fond `30_003` f0 et le panneau interne
`28_002` f16 sont dessinés à `unit × 4/3`. Sans ce facteur le panneau bleu
s'arrêtait 4 unités sous la zone du titre (fiche 5, y 140..203) et le titre
sortait à moitié. Le personnage `36_000` f2 (562 × 572, corps 298 × 444) est
peint **devant** le décor à l'échelle `unit` : sa boîte correspond alors à
celle de la capture de référence. Les cartes `28_001` et leurs barres gardent
`unit`.

Les abscisses de `19_020` sont en unités de 960 de large : elles sont étirées
à la largeur de l'écran (`x × w / 960`), les ordonnées restent en unités de
640. Le titre tombe à 0,615 de la largeur (capture : 0,615) et les cartes à
0,49 et 0,71 (capture : 0,48 et 0,74). Libellés de carte en `LABEL_TINT`
(bleu foncé) et **icône avant le montant** dans la zone de prix.

### Animation d'ouverture (`0051744c`, `004e590c`)

`0051744c` crée un lecteur sur l'archive `/58` entrée 4 (`58_004`, 42 frames)
et lance son animation 0 (35 aframes, somme des temps 126 → 4 158 ms à
33 ms par unité) à la position du `land_lock` (`+0x240`), à l'échelle
`zoom × 0,5 × 1,33` (facteur `006e21f8` pour `/58` entrée 4). Le son est
`sfx_scrat_expand` (monde glace) ou `sfx_buck_expand` (dino, via `+0x958`).
La parcelle n'est libérée (`0x400`, `0050f44c`) que lorsque l'animation est
finie : `004e590c` teste `UI + 0xa41` posé par `0051744c`, ouvre la parcelle
avec `0050f44c`, réécrit les verrous voisins et met à jour la quête.

## 5. Implémentation livrée

- `crates/reborn-core/src/land.rs` : `parcel_at`, `neighbours`, `inside_grid`,
  `adjacent`, `buyable`, `price_key`, `price`, `debit` (+ 5 tests).
- `crates/reborn-app/src/loading/village.rs` : parcelles chargées depuis
  `start.data` puis les `land_lock` ouverts de la carte ; `land_click`
  (écran → case → parcelle), `buy_land` (0x400 libéré sur 7 × 14, sol
  redessiné), `land_count`.
- `crates/reborn-app/src/loading/hud.rs` et `land_dialog.rs` : panneau P14
  (`19_020`) avec personnage, fond, panneau interne, croix, titre, message,
  deux cartes `28_001` avec illustration `24_004`, barre verte et prix +
  icône inline (`\[29]` / `\[22]`) ; puis confirmation P3
  (`19_003`) avec `MessageLandExpansionConfirm`, refus
  `MessageIAP_Popup_ConnectionFailedCash` (`%s`) ; débit retenu sur le solde
  de glands (`land_spent`) ou de pièces (`land_coins_spent`).
- `crates/reborn-app/src/loading/village.rs` : `start_land_reveal` joue
  `58_004` animation 0 sur la parcelle (pivot `pose_world(x, y, 14, 7)`),
  `land_reveal_done` laisse `0050f44c` ouvrir la parcelle à la fin.
- `crates/reborn-app/src/loading.rs` : clic libre → `land_click` →
  `begin_land_panel` ; clic sur un bouton → `begin_land_purchase` ; `Oui` →
  `start_land_reveal` + `land_paid` ; fin d'animation → `buy_land` + carte
  locale.
- `crates/reborn-app/src/loading/profile.rs` : `load_plots` et `store_plot`
  sur `IceAgeMap` (+ test).

## 6. Limites et points ouverts

- Le placement exact des widgets par `00516210` (décalages des libellés et
  de l'icône de prix) n'est pas reproduit au pixel : les positions viennent
  des fiches de `19_020`, le prix est centré dans sa zone et la troisième
  carte (fiches 18..23) n'est pas peinte. Le son `sfx_scrat_expand` n'est pas
  joué (aucune sortie audio dans le client).
- La remise VIP `LandExpansionPrice_Discount` n'est pas appliquée : le client
  n'a pas d'état VIP et le profil neuf est niveau VIP 0 (0 %).
- Le déclencheur exact du tap dans l'interface d'origine (callback du
  panneau P14 vers `00517a30`) n'est pas dans le dump ; le client branche le
  clic sur la parcelle libre dès que le tutoriel est terminé.

## 7. Essais

- `cargo test --locked -p reborn-core land::` : 5 tests (adjacence, limites,
  clés de prix, croissance et plafond, débit/refus).
- `cargo test --locked -p reborn-app profile::` : persistance `land_lock`.
- Capture hors écran (`land_expansion_capture`, ignorée) :
  `REBORN_P55_LANG=1 REBORN_TEST_CACHE=... REBORN_TEST_CAPTURE=/tmp/land-fr
  cargo test --locked -p reborn-app land_expansion_capture -- --ignored --nocapture`
  → `/tmp/land-fr-confirmation.png` (prix affiché), `/tmp/land-fr-achetee.png`
  (parcelle achetée), `/tmp/land-fr-confirmation-2.png` (prix 10 glands),
  `/tmp/land-fr-deux-parcelles.png`.
- Essai en jeu (écran virtuel `:97`, `REBORN_DEBUG_MENU=open`,
  « Sauter le tuto ») : clic sur `(14, 0)` → confirmation « Acheter cet
  agrandissement pour 0 [gland] ? » ; « Oui » → journal
  `Extension achetée : parcelle (14, 0), 0 glands (00517218, 0050f44c)`.
