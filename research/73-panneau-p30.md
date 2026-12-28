# 73 — Dossier Ghidra du panneau P=30 « Collections » (Nursery / MarketHatch)

Analyse statique du 27 décembre 2026 (tâche C33). Projet Ghidra **privé**
`~/tmp/ghidra_proj_c33`, copie de `~/tmp/ghidra_proj_e7`, binaire
`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`,
base d'image `0x100000`. Les sorties brutes (pseudocode, listings, tables,
relevé des 50 fiches) restent hors dépôt dans `/home/yatomi/tmp/c33/`.
Commandes et vérifications : [transmission](../docs/archive/progress/dossier-p30.md).

**Adresse Ghidra = vaddr ELF + 0x100000.** Toutes les adresses, offsets et
tailles sont hexadécimaux ; les indices de fiche `i`, les identifiants de
panneau `P` et les numéros de ressource sont décimaux. Niveau de confiance :
**élevée** = lecture directe du code, de la table ou des données extraites ;
**moyenne** = faisceau d'indices ; **basse** = piste non vérifiée. Aucun
pseudocode ni texte `.LANG` recopié : ce document est une synthèse.

Complète [64 §3](64-ui-panneaux.md) (carte des panneaux, priorité 4 de §5) et
suit les modèles [66](66-panneau-ui.md) (P=12) et [71](71-panneau-p13.md)
(P=13, même méthode d'extraction des fiches depuis l'asset `19`).

---

## 0. Résumé et corrections à C21

1. **P=30 est bien le panneau ouvert par le bouton *Collection* du HUD** :
   entrée de branche **`561f40`** (`table 1659640[30]`, relue, élevée),
   ouverte par `497640(UI,0x1e,0,1)` depuis le callback HUD `493fcc` →
   `4cc148` (relu, élevée) et fermée par `4bcc38(UI,0x1e,0)` (relu, élevée).
2. **Le contenu est celui de la nurserie / éclosion** : toutes les clés
   référencées par les bras sont `MessageBreedingMenu_*`, `MarketHatch_*`,
   `MessageOpenNest` (§8) et le son de panneau est le cue audio
   `Nursery` (§10). Le libellé « Collections » du HUD (C21 §4) désigne donc
   l'écran **Collections d'élevage** (les trois emplacements de nid /
   couvée), pas une galerie de décorations.
3. **Point dur `165eb84` résolu : ce n'est pas une table.** `165eb84` n'a
   **aucune référence** (`DecompXrefs -n165eb84`) et les octets à cet endroit
   sont du **texte ASCII** (bloc de chaînes `Dialog_QuestStory*` /
   `UP5FunBuilding1`), pas une suite d'`i32` relatifs. La vraie table de
   sous-dispatch de P=30 est **`165ac04`** (`adrp/add` à `561f7c`–`561f84`),
   **22 entrées** pour `i = 21…42` (`sub w8,w25,#0x15; cmp w8,#0x15; b.hi`
   à `561f50`–`561f78`). Le « 56 bras » de C21 est un artefact du parcours
   automatique ; le panneau a **13 cibles de bras distinctes** plus une
   table secondaire `165ac5c` (6 entrées, §4).
4. **`3b80f0` n'est pas une fonction du panneau** : c'est le thunk
   `operator delete` (`PTR_operator_delete_0197a970`), appelé par les bras
   pour libérer les `std::string` temporaires. C21 le comptait comme API du
   panneau par confusion avec les destructeurs de chaînes.
5. **50 fiches** (`UI+0x11b0[30] = 50`), extraites du **bloc `P=30` de
   l'asset APK `19`** (AuroraX 113 entrées, LZMA1 clé `0x93`, 2384 octets,
   décalage fichier `0x32bf`), même source et même méthode que P=13 (§3).
   Relevé brut : `/home/yatomi/tmp/c33/13-records.txt`.
6. **Aucun clip** : le corps de P=30 n'appelle jamais `73f004` (ni dans les
   bras, ni dans le préambule). `55e500` n'a de cas particulier que pour
   `P=0x13` (P=13) — P=30 suit la boucle générique.
7. **Aucune constante spéciale `w23`/`w24`** : le masque `55e96c`–`55e98c`
   ne couvre que P=13 et P=45.
8. **3 boutons liés** (`5e0850` cas `0x1e`) : fiches **3**, **18** et **22**.
   Neuf objets boutons sont pourtant créés (`55e1c8`) : les fiches **5, 6,
   7, 8, 9, 10** portent `handlers = 1` mais **aucun délégué** (aucun
   `6563b4` ne les cible) — zones cliquables inertes.

---

## 1. Panneau retenu, entrée, cycle de vie

| Élément | Valeur | Preuve (Ghidra) | Confiance |
|---|---|---|---|
| `P` | **30** (`0x1e`) | `497640(UI,0x1e,0,1)` dans `4cc148`, `4bcc38(UI,0x1e,0)` dans `518bbc` | élevée |
| Entrée de branche | **`561f40`** | `table 1659640[30]` ; dispatch `55e9a4`–`55e9c8` | élevée |
| Nombre de fiches | **50** (index 0…49) | bloc `P=30` de l'asset `19` | élevée |
| Contenu | 27 images (type 1) + 23 textes (type 7) | relevé `13-records.txt` | élevée |
| Ouverture HUD | callback `493fcc` : garde `6f7e3c(world,0,0,0x55)`, `sfx_ui_open`, puis `4cc148` | `493fcc` | élevée |
| `4cc148` | `7a4b74(audio,"Nursery")`, `497640(UI,0x1e,0,1)`, `6fada8(0xf)`, `645318()+0x1dc = 0`, `UI+0x1200c = 0` (si `UI+0x1200b == 0`), `457600()+0x294 = 3` | `4cc148` | élevée |
| Ouverture `497640` cas `0x1e` | **`UI+0x8f4 = 2`, `UI+0x8f8 = 0`** (fondu, §9) ; `UI+0xa48 = 825060()` ; `FUN_007442f0(0)` | `497640` `caseD_2` / `LAB_004978d0` | élevée |
| Initialisation | `55328c(UI,30)` (restaure `UI+0x1198` → `UI+0x1190`), `5e0850(UI,30)` (liaisons boutons + `670304` + `4954b4(UI,1,1)` si `UI+0xa27 != 0`), panneau empilé (`UI+0x238…0x240`), `UI+0x17a0[30] = 1` | `497640`, `5e0850` cas `0x1e` | élevée |
| Fermeture | `4bcc38(UI,0x1e,0)` : **aucun cas dédié** (`0x1e` tombe dans le `default` du `switch`) → pas de son, pas de musique ; `UI+0x17a0[30] = 0`, `UI+0x1814[30] = 0`, dépile `UI+0x11ee8 = 0x1e`. Le son `sfx_ui_close` est joué **par l'appelant** `518bbc` | `4bcc38`, `518bbc` | élevée |
| Rôle du champ `457600()+0x294` | posé à **3** par l'ouverture HUD, **0** par le bouton 18, **1** par le bouton 22 ; relu par `4ce0c4` (onglet du panneau cible P=29) | `4cc148`, `514f14`, `4cce64`, `4ce0c4` | élevée (écriture) / moyenne (rôle) |

Aucune autre ouverture de `0x1e` n'a été relue (seul le HUD via `493fcc`).

---

## 2. Cadre commun de dessin et ordre

`55e500(UI, P, …)` parcourt les fiches par **indice croissant** et aiguille
sur `fiche[0]` (i16) — boucle relue et commune à tous les panneaux
([66 §2](66-panneau-ui.md), [71 §2](71-panneau-p13.md)) :

| Type | Condition de dessin | Appel | Rôle ici |
|---|---|---|---|
| 1 | `fiche[+0x14] != 0` | `54313c` | sprite ou bouton (27 fiches) |
| 2 | `fiche[+0x0e] != 0` | `5df2ec` | **aucune fiche de type 2** |
| 4 | — | `5df108` | **aucune fiche de type 4** |
| 7 | `fiche[+0x0e] != 0` | `55e820(UI,P,i)` | texte (23 fiches), toutes `+0x0e = 1` |

Le seul cas spécial de `55e500` (`P == 0x13`, `i == 0x85`, clip) **ne
concerne pas P=30**. Confiance élevée.

Cadre `55e820` (commun, relu en asm, [71 §2](71-panneau-p13.md)) : pour chaque
fiche de texte, `[sp+0xe8] = X = fiche.x + (w >> 1)`,
`[sp+0xec] = Y = fiche.y + (h >> 1) + glissement`, `[sp+0xe0] = w`,
`[sp+0xdc] = h`, `[sp+0xf0] = fiche.x`, `w27 = 4db290(UI,P,i,3) = fiche.y`.
Comme P=30 est en **fondu** (`UI+0x8f4 = 2`, jamais `1`), le glissement
`w21` est **nul** : `X = x + w/2`, `Y = y + h/2`. Toutes les fiches de texte
P=30 ont `+0x1a = 0` → **aucune zone tactile de texte** (pas d'appel
`825ac8`/`825960`). Confiance élevée.

### Ordre de dessin (indices croissants, confiance élevée)

| Indices | Nature | Dessiné ? |
|---|---|---|
| 0…2 | T1 sprites `303 f0`, `600 f27`, `603 f0` | oui (`+0x14 = 1`) |
| **3** | T1 **bouton** `200 f12` (var 32) à (898,48) | oui, fermeture |
| 4 | T1 sprite `202 f12` | oui |
| 5,6,7 | T1 `201 f9` / `201 f33` ×2 (var 32, `handlers = 1`) | oui (boutons sans délégué) |
| 8,9,10 | T1 `200 f53` ×3 (var 54, `handlers = 1`) | oui (boutons sans délégué) |
| 11,12,13 | T1 `500 f58` ×3 | oui |
| **14,15,16** | T1 `603 f1` (var 2) | **non** (`+0x14 = 0`) |
| 17 | T1 `4 f99` (var 100) à (584,−6) | oui (`+0x14 = 1`, bandeau haut) |
| **18** | T1 **bouton** `4 f45` (var 312) | oui → P=29 (mode 0) |
| 19,20 | T1 `4 f454` (var 311) | **piloté** par le bras `i=21` (§5) |
| **21** | T7 hors écran (−35,678) 14×9 | bras « visibilité » (aucun texte) |
| **22** | T1 **bouton** `4 f45` (var 312) | oui → P=29 (mode 1) |
| 23…42 | 20 T7 visibles (§5, §8) | bras dédiés |
| **43** | T7 hors écran (−144,−61) 14×13 | table → `5c9474` (aucun dessin) |
| 44…49 | T1 `4 f495` ×3 et `4 f134` ×3 | **non** (`+0x14 = 0`, jamais réactivés) |

Il n'y a **ni clip ni fond propre** dans le corps P=30 : le décor (bandeau
haut, cadre) est porté par les sprites 0…17 et par le dessin du monde
sous-jacent. Confiance élevée.

---

## 3. Structure des fiches et source des données

- **Source** : asset APK `19`
  (`/home/yatomi/apks/iav_assets/assets/19`), AuroraX 113 entrées, ouvert
  par `4a00bc(ui,"/19")` / `49f9fc(ui,P)` ([68 §2](68-hud-1to1.md)).
  **Bloc P=30** : décalage fichier `0x32bf`, octet de tête `0x7f`, clé
  `0x93`, taille `2384` octets, **50 fiches**. Relevé complet :
  `/home/yatomi/tmp/c33/13-records.txt` (script `p30rec.py`).
- **Champs** (i16, mêmes offsets que P=12/P=13, [68 §3](68-hud-1to1.md)) :
  `+0x00` type, `+0x02` id, `+0x04` x, `+0x06` y, `+0x08` k, `+0x0a`
  sprite (T1) / largeur (T7), `+0x0c` frame (T1) / hauteur (T7), `+0x0e`
  anim (T1) / drapeau de dessin (T7), `+0x10`, `+0x12` handlers (>0 =
  bouton), `+0x14` visible, `+0x1a`/`+0x1c` zone tactile (toujours 0 / 1),
  `+0x28` variante, `+0x2e` rang bouton, `+0x38` drapeaux d'échelle (0).
- **Coordonnées logiques** : repère hauteur 640, largeur `W×640/H`
  ([68 §1](68-hud-1to1.md)).

### Relevé des 50 fiches (données, confiance élevée)

| i | type | id | x,y | taille / sprite | variante | drapeaux | rendu | rôle |
|---|---|---|---|---|---|---|---|---|
| 0 | 1 | 29 | 481,360 | spr 303 f0 | 0 | v14=1 | 54313c | décor |
| 1 | 1 | 31 | 122,616 | spr 600 f27 | 0 | v14=1 | 54313c | décor |
| 2 | 1 | 1 | 424,288 | spr 603 f0 | 0 | v14=1 | 54313c | décor |
| 3 | 1 | 2 | 898,48 | spr 200 f12 | 32 | h12=1 v14=1 | 54313c | **bouton fermer** |
| 4 | 1 | 28 | 568,320 | spr 202 f12 | 0 | v14=1 | 54313c | décor |
| 5 | 1 | 3 | 372,377 | spr 201 f9 | 32 | h12=1 v14=1 | 54313c | bouton inerte |
| 6 | 1 | 4 | 588,378 | spr 201 f33 | 32 | h12=1 v14=1 | 54313c | bouton inerte |
| 7 | 1 | 6 | 802,378 | spr 201 f33 | 32 | h12=1 v14=1 | 54313c | bouton inerte |
| 8 | 1 | 32 | 371,505 | spr 200 f53 | 54 | h12=1 v14=1 | 54313c | bouton inerte |
| 9 | 1 | 34 | 588,505 | spr 200 f53 | 54 | h12=1 v14=1 | 54313c | bouton inerte |
| 10 | 1 | 35 | 802,505 | spr 200 f53 | 54 | h12=1 v14=1 | 54313c | bouton inerte |
| 11 | 1 | 36 | 364,456 | spr 500 f58 | 0 | v14=1 | 54313c | décor |
| 12 | 1 | 37 | 579,456 | spr 500 f58 | 0 | v14=1 | 54313c | décor |
| 13 | 1 | 38 | 797,456 | spr 500 f58 | 0 | v14=1 | 54313c | décor |
| 14 | 1 | 17 | 352,353 | spr 603 f1 | 2 | v14=0 | — | masqué |
| 15 | 1 | 18 | 572,353 | spr 603 f1 | 2 | v14=0 | — | masqué |
| 16 | 1 | 19 | 785,353 | spr 603 f1 | 2 | v14=0 | — | masqué |
| 17 | 1 | 39 | 584,−6 | spr 4 f99 | 100 | v14=1 | 54313c | bandeau haut |
| 18 | 1 | 40 | 568,21 | spr 4 f45 | 312 | h12=1 v14=1 | 54313c | **bouton → P=29 (mode 0)** |
| 19 | 1 | 56 | 432,2 | spr 4 f454 | 311 | v14=0 | — | badge (bras i=21) |
| 20 | 1 | 57 | 633,3 | spr 4 f454 | 311 | v14=0 | — | badge (bras i=21) |
| 21 | 7 | 58 | −35,678 | 14×9 | — | e=1 v14=0 | bras i=21 | hors écran |
| 22 | 1 | 44 | 758,21 | spr 4 f45 | 312 | h12=1 v14=1 | 54313c | **bouton → P=29 (mode 1)** |
| 23 | 7 | 43 | 440,11 | 106×21 | — | e=1 v14=1 | bras i=23 | en-tête gauche |
| 24 | 7 | 45 | 639,11 | 99×21 | — | e=1 v14=1 | bras i=24 | en-tête droit |
| 25 | 7 | 7 | 336,81 | 502×61 | — | e=1 v14=5 | bras i=25 | titre |
| 26 | 7 | 8 | 262,551 | 309×66 | — | e=1 | bras i=26 | info + compteur |
| 27 | 7 | 9 | 591,551 | 312×66 | — | e=1 | bras i=27 | info + compteur |
| 28 | 7 | 52 | 263,145 | 643×33 | — | e=1 v14=5 | bras i=28 | message d'état 1 |
| 29 | 7 | 55 | 263,182 | 643×33 | — | e=1 v14=5 | bras i=29 | message d'état 2 |
| 30 | 7 | 10 | 263,152 | 643×65 | — | e=1 v14=5 | bras i=30 | description |
| 31 | 7 | 14 | 267,432 | 204×46 | — | e=1 | bras i=31 | échéance case 0 |
| 32 | 7 | 15 | 483,432 | 204×46 | — | e=1 | bras i=32 | échéance case 1 |
| 33 | 7 | 16 | 697,432 | 204×46 | — | e=1 | bras i=33 | échéance case 2 |
| 34 | 7 | 24 | 267,228 | 204×50 | — | e=1 | bras i=34 | nom / action case 0 |
| 35 | 7 | 25 | 484,228 | 204×50 | — | e=1 | bras i=35 | nom / action case 1 |
| 36 | 7 | 26 | 697,228 | 204×50 | — | e=1 | bras i=36 | nom / action case 2 |
| 37 | 7 | 11 | 273,477 | 190×48 | — | e=1 | bras i=37 | libellé bouton case 0 |
| 38 | 7 | 12 | 490,477 | 190×48 | — | e=1 | bras i=38 | libellé bouton case 1 |
| 39 | 7 | 13 | 705,477 | 190×48 | — | e=1 | bras i=39 | libellé bouton case 2 |
| 40 | 7 | 20 | 281,293 | 169×131 | — | e=1 | bras i=40 | image + nom case 0 |
| 41 | 7 | 21 | 499,293 | 169×131 | — | e=1 | bras i=41 | image + nom case 1 |
| 42 | 7 | 22 | 715,293 | 169×131 | — | e=1 | bras i=42 | image + nom case 2 |
| 43 | 7 | 23 | −144,−61 | 14×13 | — | e=1 | aucun | hors écran |
| 44 | 1 | 46 | 429,425 | spr 4 f495 | 0 | v14=0 | — | masqué |
| 45 | 1 | 47 | 648,425 | spr 4 f495 | 0 | v14=0 | — | masqué |
| 46 | 1 | 48 | 864,425 | spr 4 f495 | 0 | v14=0 | — | masqué |
| 47 | 1 | 49 | 304,411 | spr 4 f134 | 0 | v14=0 | — | masqué |
| 48 | 1 | 50 | 520,411 | spr 4 f134 | 0 | v14=0 | — | masqué |
| 49 | 1 | 51 | 736,411 | spr 4 f134 | 0 | v14=0 | — | masqué |

Structure de scène déduite (confiance moyenne, à valider en capture) :
**3 colonnes** centrées à x ≈ 368 / 585 / 800 (cases 0, 1, 2), avec pour
chaque case : nom/action (`i = 34 + k`, y = 228), image + nom de petit
(`i = 40 + k`, y = 293), échéance (`i = 31 + k`, y = 432), libellé de bouton
(`i = 37 + k`, y = 477) ; en-tête (23, 24), titre (25), bandeau de message
(28/29/30), deux blocs d'info (26, 27).

---

## 4. Sous-dispatch

### 4.1 Table principale `165ac04` (22 entrées, `i = 21…42`)

Garde (`561f50`–`561f78`, élevée) : `sub w8,w25,#0x15` ; `cmp w8,#0x15` ;
`b.hi 0x5c9474` ; `ldrsw x8,[x9,x8,LSL#2]` avec `x9 = 0x165ac04`.
Hors bornes → `5c9474` (épilogue de libération des `std::string`
temporaires, puis `5cc1dc`) : **aucun dessin**.

| `i` | cible | bras |
|---|---|---|
| 21 | `5846a0` | visibilité des badges 19/20 |
| 22 | `5c9474` | vide (nettoyage seul) |
| 23 | `5846dc` | texte dynamique `5fa804` |
| 24 | `584574` | texte dynamique `5faa78` |
| 25 | `584a98` | titre |
| 26 | `584b90` | info + compteur 0 |
| 27 | `5845dc` | info + compteur 1 |
| 28 | `584744` | message d'état « éclosion » |
| 29 | `5848e0` | message d'état « avant perte / nid / récupération » |
| 30 | `584c54` | description |
| 31, 32, 33 | `561fbc` | échéances des 3 cases (même bras, aiguillé sur `w25`) |
| 34, 35, 36 | `56e07c` | nom / action des 3 cases |
| 37, 38, 39 | `56dfc0` | libellés de bouton (6 états) |
| 40, 41, 42 | `56df28` | image + nom de petit |

### 4.2 Table secondaire `165ac5c` (6 entrées, bras i=37…39)

Dans `56dfc0`, `ldrsw` sur `643ad8()+i*4+0x2c` (état de la case, 0…5) avec
`x9 = 0x165ac5c` (`56dff0`–`56dff8`, élevée) :

| état | cible | clé affichée |
|---|---|---|
| 0 | `59f988` | `MessageBreedingMenu_Button_Unlock` |
| 1 | `59f9f8` | `MessageBreedingMenu_Button_Breed` |
| 2 | `59f918` | `MessageBreedingMenu_Instant` |
| 3 | `56e00c` | `MessageBreedingMenu_Button_Place` |
| 4 | `59fa68` | `MessageBreedingMenu_Button_Heal` |
| 5 | `56e00c` | `MessageBreedingMenu_Button_Place` |

### 4.3 `165eb84` (C21) : faux positif

Aucune référence ; contenu = chaînes ASCII (§0.3). Ne pas l'utiliser.

---

## 5. Bras de texte (i = 21…42)

Toutes les positions sont celles du cadre `55e820` (centre du rectangle de
la fiche, §2) ; l'alignement est **3 (centré)** sauf les bras 37…39 et
40…42 (alignement **0x11** = gauche/vertical, cf. §8).

| `i` | Preuve | Rendu (état, formule, clé) | Confiance |
|---|---|---|---|
| **21** | `5846a0` | Pas de texte. `643ad8()` non utilisé : `fiche20.+0x14 = 1` **si** `UI+0x12005 != 0` **et** `fiche18.+0x14 == 1`, sinon 0 ; `fiche19.+0x14 = 1` **si** `UI+0x12006 != 0` **et** `fiche22.+0x14 == 1`, sinon 0. (Badges des deux boutons d'onglet.) | élevée |
| **22** | `5c9474` | Rien. | élevée |
| **23** | `5846dc` | `5fa804(UI, &s)` : construit une chaîne localisée à partir de l'id `.LANG` porté par `**(u32**)(*(UI+0x4d8)+0x18)` (`730534` + `645368` + format `%s` `739bf0`). Dessin `542f48(UI, police 0x51b, 0, texte, X, Y, w, 3, 0xff)` (ombre noire (X+1,Y+1), alpha/3). | élevée (mécanisme) / moyenne (id) |
| **24** | `584574` | Idem avec `5faa78` : id `.LANG` = `*(u32*)(*(*(UI+0x4d8)+0x18)+4)`. Même appel `542f48` police `0x51b`, alignement 3, alpha 0xff. | élevée / moyenne |
| **25** | `584a98` | `641c3c()` + `72ea74` → clé **`MessageBreedingMenu_Title`** (`1660120`, longueur 0x19) ; `5e0050(UI, 0x51d, 0, texte, X, Y, 3, 0xff)`. | élevée |
| **26** | `584b90` | Fixe la couleur des polices `0x51a` et `0x51c` (`53f910`, variante 10 si `UI+0x11fe8 != 0` sinon 1) ; convertit `*(int*)(643ad8()+0xb0)` en texte (`657b20`/`657d00`) ; clé **`MessageBreedingMenu_Info1`** (`166013a`) dessinée `792d90(police 0x51a, UI+0xb60, texte, X, Y, 0x41)` ; puis le compteur `792d90(police 0x51c, …)` à `Y + (6 si UI+0x11e84 == 0xc, +8 si == 0xb, sinon +0)`, drapeaux `0x11`. | élevée |
| **27** | `5845dc` | Idem avec `*(int*)(643ad8()+0xb4)` et clé **`MessageBreedingMenu_Info2`** (`1660154`). | élevée |
| **28** | `584744` | Remet `643ad8()+0xde = 0`. Si `DAT_019ac2d8+0xa31 == 0` : boucle 3 cases lisant `643ad8()+0xe0+k` et `+0xe3+k`. Si **les deux familles présentes** → `78e550` (couleur), clé **`MarketHatch_RetrieveBoth`** (`166016e`) + `53f500(échelle 1.0 ou `DAT_01658758`, police 0x51a, texte, X, Y, w, 3, 10000)` ; sinon si `+0xb4 == 1` → **`MarketHatch_OneMoreBaby`** (`1660187`) ; sinon si `+0xb4 != 0` → **`MarketHatch_MoreFamily`** (`166019f`) + nombre formaté (`730534`, `739bf0`) → `53f500` ; enfin `643ad8()+0xde = 1` si un texte a été dessiné. | élevée (structure) / moyenne (formules) |
| **29** | `5848e0` | Remet `643ad8()+0xdf = 0`. Si `DAT_019ac2d8+0xa31 == 0` : si **une des cases 0…2 est à l'état 3** → **`MarketHatch_BeforeLost`** (`16601b6`) ; sinon si une case est à l'état 1 **et** `+0xb4 > 0` → **`MarketHatch_OpenNestFill`** (`16601cd`); sinon si une case `+0xe0`/`+0xe3` est active → **`MarketHatch_RetrieveIce`** (`16601e6`) quand `UI+0x11fe8 != 0`, **`MarketHatch_RetrieveDino`** (`16601fe`) sinon. Tous dessinés `53f500(1.0, police 0x51a, texte, X, Y, w, 3, 10000)` ; puis `+0xdf = 1`. | élevée |
| **30** | `584c54` | Si `643ad8()+0xde != 0` **ou** `+0xdf != 0` → rien. Sinon clé **`MessageBreedingMenu_Desc`** (`1660217`), `53f500(échelle 0.8 (`DAT_01658738`) si `UI+0x11e84 == 5`, sinon 1.0, police 0x51a, texte, X, Y, w, 3, 10000)` ; puis `643ad8()+0xdd = 1`. | élevée |
| **31-33** | `561fbc` | `53f910(UI, 0x51f, *(int*)(643ad8()+0xcc+(i-31)*4))`. Si la frame de la fiche **5** (i=31), **6** (i=32) ou **7** (i=33) vaut 33 ou 34 → `78e550(1,1,1, police 0x51f)` (texte blanc). Selon l'état `*(int*)(643ad8()+0xc0+(i-31)*4)` : **3 ou 5** → clé **`MessageBreedingMenu_TimeTilSick`** (`16602d0`) + valeur `(a − 825060()) + b + c` lue dans `643ad8()` (offsets `+idx*8`, `+0x18`, `+0x30`) formatée par `72cb8c`/`739bf0`, dessin `53f500(échelle 0.75 si UI+0x11e84 ∈ {5,0xc} sinon 1.0, police 0x51f, texte, X, Y, w, 3, 10000)` ; **2** → clé **`MessageBreedingMenu_UntilRdy`** (`16602f0`) + valeurs, échelle lue dans `DAT_0165b990[UI+0x11e84-5]` (8 entrées, sinon 1.0). Aucun autre état → rien. | élevée |
| **34-36** | `56e07c` | `53f910(UI, 0x520, *(int*)(643ad8()+0xcc+(i-34)*4))`. Si état `*(int*)(643ad8()+0xc0+(i-34)*4) == 1` → clé **`MessageOpenNest`** (`166030d`) + `72f248` → `792cb4` (échelle) → `53f500(police 0x520, texte, X, Y, w, 0x11, 10000)`. Sinon si la clé d'objet `643ad8()+0x48+(i-34)*0x18` est non vide → `683f84` (définition, comme P=13) → clé **`MessageBreedingMenu_Baby`** (`166031d`) + nom localisé de la définition (`def+0x18`) → `739bf0` → `72f248` → `792cb4` → `53f500(police 0x520, …, 0x11, 10000)` ; échelle = `792cb4` (0.7 (`DAT_016586c4`) si `UI+0x11e84 == 5`, sinon la valeur calculée). | élevée / moyenne |
| **37-39** | `56dfc0` | Lit la largeur `w` de la fiche (i=37…39 : 190) et l'état `*(int*)(643ad8()+0x2c+(i-37)*4)` (table `165ac5c`, §4.2) → clé du libellé (§4.2). Dessin **en deux passes** : `79207c(police 0x520, texte)` puis `78e550(0,0,0)` → `792cf8(police 0x520, UI+0xb60, texte, X+1, Y+1, 3, w, 0x55)` (ombre noire décalée, alpha 85) ; puis `78e550(1,1,1)` → `792cf8(…, X, Y, 3, w, 0xff)` (texte). | élevée |
| **40-42** | `56df28` | Charge `6e1844(6430f0(), "/36", 3)` → sprite **`36_003`** (référence tenue par `79521c`/`79523c`). Si la définition d'objet `683f84(6430f0(), 643ad8()+0x48+(i-40)*0x18)` existe : clé **`MessageBreedingMenu_Baby`** + nom localisé de l'objet → `739bf0` → `72f248` → `790168(1.0, police 0x51a, texte, w, 1, &rect)` (pré-réglage `78f378`/`78f350`). Puis frame = `DAT_0165b7c0[état-2]` (état 2…6 → frames 2,3,4,3,4 ; sinon 1) et **image** `543434(X, Y, w, h, 0, 0, 1.0, UI, res, frame, −1, 1, 0xff, 1)` : dessin cadré dans le rectangle de la fiche (169×131), centré. | élevée |

Remarque sur les chemins « état » (`643ad8()` = singleton de 0xe8 octets
alloué par `thunk_FUN_0082eab0` ; c'est l'objet d'état de la nurserie /
couvée). Les offsets relus : `+0xb0`, `+0xb4` (compteurs), `+0xc0 + k*4`
(état par case 0…2), `+0x2c + k*4` (état d'action 0…5), `+0xcc + k*4`
(variante de couleur), `+0x48 + k*0x18` (`std::string` clé d'objet),
`+0xdd/+0xde/+0xdf` (drapeaux « déjà dessiné »), `+0xe0 + k` / `+0xe3 + k`
(booléens par case). Confiance élevée sur les offsets, moyenne sur la
sémantique exacte.

---

## 6. Ressources

### 6.1 Familles (`66637c`, relue, élevée)

`sprite id → famille` par tranches de 100 :
`[0,100)`→`/24` (`165c6d1`), `[100,200)`→`/26` (`165cea4`),
`[200,300)`→`/28` (`165c6cd`), `[300,400)`→`/30` (`165cea8`),
`[400,500)`→`/32` (`165ceac`), `[500,600)`→`/34` (`165ceb0`),
`[600,700)`→`/36` (`165ceb4`), `[700,800)`→`/38` (`165ceb8`),
`[800,900)`→`/40` (`165cebc`), `[900,1000)`→`/42` (`165cec0`),
`[1000,1100)`→`/44` (`165cec4`). `6e17c8(res,id)` = `66637c` + `6e1844`.

### 6.2 Sprites utilisés par P=30

| Id | Famille | Cache local (`~/iav-cache/meta/`) | Frames | Confiance |
|---|---|---|---|---|
| `4` | `/24` | `24_004.bin` (présent) | 45, 99, 134, 454, 495 | élevée (P=13 + bornes) |
| `200` | `/28` | `28_000.bin` | 12, 53 | élevée |
| `201` | `/28` | `28_001.bin` | 9, 33 | élevée |
| `202` | `/28` | `28_002.bin` | 12 | élevée |
| `500` | `/34` | `34_000.bin` | 58 | élevée (famille) / moyenne (frame) |
| `600` | `/36` | `36_000.bin` | 27 | élevée (famille) / moyenne (frame) |
| `603` | `/36` | `36_003.bin` | 0, 1 | élevée (famille) / moyenne (frame) |
| `303` | `/30` | `30_003.bin` | 0 | élevée (famille) / moyenne (frame) |
| `36_003` via `6e1844("/36",3)` | `/36` | `36_003.bin` | 2, 3, 4 | élevée (arm i=40…42) |

Aucune texture du corps P=30 n'est référencée en dur hors `"/36"`
(`165ceb4`, bras i=40…42). Les sprites `303`, `600`, `603`, `500`, `200`,
`201`, `202`, `4` viennent des fiches. **À confirmer** : la correspondance
frame ↔ rectangle (largeur/hauteur) de chaque frame, non extraite ici
(même limite qu'en C31).

### 6.3 Polices (identifiants internes `UI+1cf8`)

| Id | Offset `UI+1cf8` | Usage P=30 | Correspondance fichier |
|---|---|---|---|
| `0x51a` | `+0x28d0` | info/compteur, messages, descriptions, image+noms (i=40…42) | à confirmer |
| `0x51b` | `+0x28d8` | deux textes dynamiques d'en-tête (i=23, i=24) | à confirmer |
| `0x51c` | `+0x28e0` | compteurs des blocs d'info (i=26, i=27) | à confirmer |
| `0x51d` | `+0x28e8` | titre (i=25) | à confirmer |
| `0x51f` | `+0x28f8` | échéances (i=31…33) | à confirmer |
| `0x520` | `+0x2900` | libellés de bouton (i=37…39), action/nom (i=34…36) | à confirmer |

(Offsets déduits des `ldr x0,[x8,#0x28xx]` ; `0x28d0 = 8×0x51a`.)

---

## 7. Boutons, hitboxes, états, callbacks, cibles

### 7.1 Création et géométrie

- `55e1c8(UI,30)` crée un objet bouton (`operator_new(0xd0)`, `663e04`) pour
  **chaque fiche de type 1 avec `fiche[+0x12] > 0`** : fiches **3, 5, 6, 7,
  8, 9, 10, 18, 22** (9 objets, `bouton` rangé dans `UI+0x11a0[30]`,
  index dans `fiche[+0x2e]`). Le rectangle vient de la **frame** du sprite
  (`78baac`) ajoutée à `(fiche.x, fiche.y)` et de sa taille (`78b830` /
  `78b868`).
- `6642c0(bouton, x, y, w, h, 5, 5, 0x14, rang, 1, P, drapeau)` applique les
  **marges 5,5** : `iVar1 = 5 >> 1 = 2` →
  **rectangle = `[x − 2, x + w + 2] × [y − 2, y + h + 2]`**, bornes
  **incluses** (`663d7c` : `x >= r0 && x <= r1 && y >= r2 && y <= r3`,
  relu). Le test d'ajustement par `P` de `6642c0` **retourne tôt** pour
  `P != 0` (`param_11 != 0`), donc aucune marge propre à P=30.
  Confiance élevée sur la formule, **moyenne** sur les dimensions exactes
  (taille de frame non extraite).
- **Aucun recentrage** dans les bras de P=30 (contrairement à P=13 qui
  appelle `664760`/`664778`) : la position du bouton est celle de la fiche
  et de sa frame.

### 7.2 Boutons liés (`5e0850` cas `0x1e`, élevée)

| Fiche | Sprite / position | Délégué (`bouton+0xc0`) | Cible / effet | Son |
|---|---|---|---|---|
| **3** | `200 f12` (898,48) | `518bbc` | si `UI+0x3b8 == 0` ou `6f7e3c(world,0,0x1e,3)` : `sfx_ui_close`, **`4bcc38(UI,0x1e,0)`**, `645318()+0x1dc = 0` (si `UI+0x1200b == 0`), `7a4cb4(audio,"Nursery")` ; sinon `sfx_ui_denied` | `sfx_ui_close` / `sfx_ui_denied` |
| **18** | `4 f45` (568,21) | `514f14` | garde `UI+0x1164 == 0`, `*PTR_DAT_01982a20 == 0`, `UI+0xa33 == 0`, `6430a0()+0x8c0 == 0`, `642ca4() == 0`, `(DAT_019ac2d8+0x480 == 0 ou 856934())` → `UI+0x9cc = 0`, `83bf64(0x4ff7)`, `457600()+0x294 = 0`, `sfx_ui_open`, **`493f44(UI)`** → `7a4b74(audio,"online_store")` + **`4ce0c4(UI,0)`** → ouvre **P=29** (`0x1d`) ; sinon `sfx_ui_denied` | `sfx_ui_open` / `sfx_ui_denied` |
| **22** | `4 f45` (758,21) | `4cce64` | garde `UI+0x1164 == 0` et conditions miroir (`UI+0x3c0 != 0`, `*PTR_DAT_01982a20 == 0`, `6430a0()+0x8c0 == 0`, `642ca4() == 0`, `856934()`) → `UI+0x9cc = 0`, `83bf64(0x4ff8)`, `457600()+0x294 = 1`, `sfx_ui_open`, **`493ebc(UI)`** → `7a4b74(audio,"online_store")` + **`4ce0c4(UI,1)`** → ouvre **P=29** ; sinon `sfx_ui_denied` | `sfx_ui_open` / `sfx_ui_denied` |

`4ce0c4(UI, mode)` (relu) : contrôle réseau `749c88(64374c(),0)` (popup
`MainNoInternetConnection` + `MessageCashConfirmCancel/Yes` via `6f36cc` si
hors ligne), pose `UI+0x7f0` sur la liste `UI+0x2f8` (mode 0) ou `UI+0x310`
(mode 1), `UI+0xab0 = mode`, puis `497640(UI,0x1d,0,1)` (avec fermeture
préalable de `0x20` et de `0x24`). Confiance élevée sur le mécanisme,
moyenne sur la sémantique des deux modes.

### 7.3 Boutons sans délégué (fiches 5, 6, 7, 8, 9, 10)

Objets boutons créés et rectangles cliquables actifs, mais **aucun
`6563b4`** ne les cible dans `5e0850` cas `0x1e` ni dans les autres cas
relus : ils ne déclenchent aucune action (sprites `28_001` et `28_000` des
cases). Rôle probable : zones survol/appui décoratives ou emplacements
réservés → **à vérifier à l'écran** (§11).

### 7.4 États

`bouton+0x5c` : 0/1 imposé par `4cbf70` / `4e3c54` ; **3** = survol/focus
(`664c70`), **4** = appui maintenu (`664c94`), **5/6** = relâchement →
délégué (`+0xc0`), mécanisme [63](63-hud-code.md) §« Zones d'entrée ».
**Aucun bras de P=30 ne lit ces états** (pas de variante d'image appuyée
propre au panneau) ; l'effet visuel d'appui vient du bouton générique.

### 7.5 Zones tactiles de texte

Toutes les fiches T7 de P=30 ont `+0x1a = 0` → **aucune zone tactile de
texte** (pas de `825ac8`/`825960`). Confiance élevée.

---

## 8. Textes (clés `.LANG` seulement)

| `i` | Clé `.LANG` | Adresse | Police | Échelle / alignement | Couleur / ombre | Preuve | Confiance |
|---|---|---|---|---|---|---|---|
| 23 | id dynamique (`*(u32*)(*(UI+0x4d8)+0x18)`) | — | `0x51b` | 1.0 / 3 | `53f910` variante courante + **ombre** (X+1,Y+1, alpha/3) via `542f48` | `5846dc`, `5fa804` | élevée (mécanisme) / moyenne (clé) |
| 24 | id dynamique (`…+4`) | — | `0x51b` | 1.0 / 3 | idem | `584574`, `5faa78` | élevée / moyenne |
| 25 | `MessageBreedingMenu_Title` | `1660120` | `0x51d` | 1.0 / 3 | `5e0050`, alpha 0xff, ombre (`791230`) | `584a98` | élevée |
| 26 | `MessageBreedingMenu_Info1` | `166013a` | `0x51a` (+ `0x51c` pour le compteur) | 1.0 / drapeaux `0x41` (libellé) et `0x11` (compteur, décalé en Y de +6/+8/+0) | `53f910` (variante 10 si `UI+0x11fe8 != 0`, sinon 1) | `584b90` | élevée |
| 27 | `MessageBreedingMenu_Info2` | `1660154` | `0x51a` + `0x51c` | idem | idem | `5845dc` | élevée |
| 28 | `MarketHatch_RetrieveBoth` / `MarketHatch_OneMoreBaby` / `MarketHatch_MoreFamily` | `166016e` / `1660187` / `166019f` | `0x51a` | 1.0 (ou `DAT_01658758`) / 3 | `78e550` (couleur courante) | `584744` | élevée (clés) / moyenne (conditions) |
| 29 | `MarketHatch_BeforeLost` / `MarketHatch_OpenNestFill` / `MarketHatch_RetrieveIce` / `MarketHatch_RetrieveDino` | `16601b6` / `16601cd` / `16601e6` / `16601fe` | `0x51a` | 1.0 / 3 | `78e550` | `5848e0` | élevée |
| 30 | `MessageBreedingMenu_Desc` | `1660217` | `0x51a` | 0.8 si `UI+0x11e84 == 5`, sinon 1.0 / 3 | `78e550` | `584c54` | élevée |
| 31-33 | `MessageBreedingMenu_TimeTilSick` / `MessageBreedingMenu_UntilRdy` | `16602d0` / `16602f0` | `0x51f` | 0.75 ou table `DAT_0165b990` / 3 | `53f910` (variante par case) + **blanc** si frame 33/34 de la fiche 5/6/7 | `561fbc` | élevée |
| 34-36 | `MessageOpenNest` / `MessageBreedingMenu_Baby` (+ nom d'objet localisé) | `166030d` / `166031d` | `0x520` | 0.7 (si `UI+0x11e84 == 5`) ou `792cb4` / 0x11 | `53f910` + `792cb4` | `56e07c` | élevée |
| 37-39 | `MessageBreedingMenu_Button_Unlock` / `_Breed` / `Instant` / `Button_Place` / `_Heal` | §4.2 | `0x520` | 1.0 / 3, largeur max = w de la fiche (190) | blanc, **ombre noire (X+1,Y+1) alpha 0x55** (`792cf8`) | `56dfc0` | élevée |
| 40-42 | `MessageBreedingMenu_Baby` (+ nom d'objet localisé) | `166031d` | `0x51a` | 1.0 / 0x11 (`790168`) | `78e550` | `56df28` | élevée |

Notes :

- `641c3c()` (cache de localisation), `72ea74(loc, clé, 0, "")` (formation de
  clé), `457c9c(buf, adr, len)` (construction `std::string`) : mécanisme
  identique à P=13 ([71 §5](71-panneau-p13.md)). `730534`/`72cb8c`/`72f248`/
  `739bf0` formatent les valeurs numériques/durées.
- La variante de couleur `v` de `53f910` est ici lue dans l'objet d'état
  `643ad8()+0xcc+k*4` pour les bras 31…36 ; les autres bras utilisent le
  schéma `v = 10` si `UI+0x11fe8 != 0`, sinon `v = 1` ([71 §4](71-panneau-p13.md)).
- Aucun autre littéral : le panneau n'a **aucune chaîne propre** en dehors
  des clés `.LANG` listées et des deux identifiants audio (§10).

---

## 9. Transitions, visibilité, minutage

- **Fondu** : `497640` cas `0x1e` pose `UI+0x8f4 = 2`, `UI+0x8f8 = 0`
  (groupe `caseD_2`), puis `55e500` applique
  `UI+0x81c = UI+0x8f8 / DAT_165ba00` (durée non résolue, `DAT_165ba00` vaut
  `0.0` dans le fichier, initialisée à l'exécution) et `UI+0x818 = 1.0`. Même
  cadre que P=12/P=13 ([66 §5](66-panneau-ui.md)).
- **Pas de glissement** : `UI+0x8f4` n'est jamais `1` pour P=30.
- **Visibilité** :
  - T1 : 9 fiches visibles à l'ouverture + **14,15,16,19,20,44…49 masquées**
    (`+0x14 = 0`). Le bras `i=21` active 19/20 selon `UI+0x12005`/`0x12006`
    et la visibilité des boutons 18/22 ; `14,15,16,44…49` ne sont **jamais
    réactivées** dans le code relu.
  - T7 : toutes dessinées (drapeau `+0x0e = 1`), sauf `i=43` (hors table) ;
    `i=21` est hors écran (14×9 à y=678) et ne sert qu'à la bascule de
    visibilité.
  - `4cbf70`/`4e3c54` ne sont **pas** appelés pour `0x1e` dans `5e0850` :
    aucune bascule générique de visibilité au démarrage.
- **Aucun clip** (`73f004` absent du corps).
- **Aucun minutage propre** : les temporisations viennent de `825060()`
  (horloge) et des champs de `643ad8()`.

---

## 10. Sons et événements audio

| Son / cue | Où | Preuve |
|---|---|---|
| `sfx_ui_open` | garde du bouton HUD (`493fcc`) et boutons 18/22 (`514f14`, `4cce64`) | chaînes `sfx_ui_*`, `493fcc`, `514f14`, `4cce64` |
| `sfx_ui_close` | fermeture par la fiche 3 (`518bbc`) | `518bbc` |
| `sfx_ui_denied` | refus des gardes (`493fcc`, `518bbc`, `514f14`, `4cce64`) | idem |
| cue audio **`Nursery`** | posé à l'ouverture (`4cc148`, via `7a4b74`) et retiré à la fermeture (`518bbc`, via `7a4cb4`) | chaîne `"Nursery"` |
| cue audio **`online_store`** | boutons 18/22 (`493ebc`/`493f44`, via `7a4b74`) | chaîne `"online_store"` |
| événements `83bf64(0x4ff7)` / `(0x4ff8)` | boutons 18 / 22 ; `83bf64(0x4ffe)` dans `493fcc` | `83bf64` (dispatch générique d'événements/analytics, détail hors périmètre) |
| `6fada8(0xf)` | ouverture (`4cc148`) | `4cc148` |

Aucun son dans les bras de dessin (§5).

---

## 11. Inconnues, valeurs non résolues, points à vérifier à l'écran

1. **`UI+0x12005` et `UI+0x12006`** : drapeaux qui conditionnent les badges
   19/20 ; écriture non localisée. Vérifier à l'écran quels états les
   affichent (probablement présence de couvées / famille disponible).
2. **Ids `.LANG` des textes d'en-tête 23 et 24** : lus à l'exécution dans
   l'objet `UI+0x4d8` (`+0x18`, décalages 0 et 4) ; noms des clés non
   résolus. À relever par capture (libellés affichés en haut).
3. **Taille exacte des hitboxes** : le rectangle dépend des dimensions de
   frame (28_000 frame 12 pour la fiche 3 ; 24_004 frame 45 pour 18 et 22),
   non extraites ici. À mesurer au doigt (bord de bouton).
4. **Boutons 5, 6, 7, 8, 9, 10 sans délégué** : confirmer à l'écran qu'ils
   n'ont aucun effet de clic (et s'ils réagissent au survol).
5. **Badges 19/20** (sprite 4 frame 454) : vérifier leur position exacte et
   leur affichage conditionnel.
6. **Rôles de P=29** (cible des boutons 18/22, modes 0/1) : hors périmètre
   (panneau non résolu en C21, table `165a80c`).
7. **Cible réelle des sprites** : correspondance frame ↔ boîte pour `303`,
   `600`, `603`, `500`, `200`, `201`, `202`, `4` non extraite.
8. **Polices `0x51a`, `0x51b`, `0x51c`, `0x51d`, `0x51f`, `0x520`** :
   correspondance fichier non établie (« à confirmer »).
9. **Sémantique des états** de `643ad8()` (`+0xc0+k*4`, `+0x2c+k*4`,
   `+0xe0/+0xe3`) : lue par les bras mais non documentée dans le binaire ;
   à confirmer par observation (état d'une case : 1 = nid à ouvrir, 2 = en
   attente, 3 = malade/perdu, 5 = ? — hypothèses).
10. **`UI+0x1200b` / `UI+0x1200c`** et **`457600()+0x294`** : drapeaux d'état
    de l'écran d'ouverture (bouton HUD) et des deux onglets ; rôle exact à
    confirmer.
11. **Helpers `790168`, `78f378`, `78f350`** (pré-réglage du texte de
    l'image 40…42) : seuls leurs appels ont été relevés ; leur effet
    exact (métriques/rect de destination) reste à détailler.
12. **Durée du fondu** `DAT_165ba00` : non résolue (comme P=12/P=13).

---

## 12. Provenance

Sorties brutes hors dépôt (`/home/yatomi/tmp/c33/`) :

| Fichier | Contenu |
|---|---|
| `01-table-165eb84.txt` | contrôle : `165eb84` n'est pas une table (octets ASCII) |
| `02-entry-asm.txt`, `04-region.txt` | listing de l'entrée `561f40` et du préambule de branche |
| `03-table-165ac04.txt` | table de sous-dispatch P=30 (22 entrées) |
| `05-arms.txt`, `08-cont.txt` | listings des bras et de leurs queues |
| `06-open.log`, `07-defs.log`, `13-cb.log`, `14-helpers.log`, `15-misc.log`, `17-aux.log`, `18-btns.log` | décompilations : `497640`, `4cc148`, `3b80f0`, `5e0850` (cas `0x1e`), `55328c`, callbacks `518bbc`/`514f14`/`4cce64`, helpers texte/boutons |
| `09-armflow.txt`, `10-arms-decomp.log`, `11-arms-decomp2.log`, `12-arms-decomp3.log` | flot et décompilation des 13 cibles de bras |
| `16-table-165ac5c.txt` | table secondaire (6 états de libellé) |
| `13-records.txt`, `p30rec.py`, `p13.py` (copie) | extraction et relevé des **50 fiches** du bloc P=30 de l'asset `19` |
| `readstr.py` (copie C31) | relecture des chaînes constantes (`/24`…`/44`, clés `.LANG`) |

Scripts ajoutés : **`tools/ghidra/UiArmFlow.java`** (flot + appels +
chaînes par bras) et **`tools/ghidra/UiArmDecomp.java`** (décompilation d'un
bras sur l'ensemble exact des instructions atteignables). Scripts réutilisés
sans modification : `Info`, `Asm`, `DecompAt`, `DecompXrefs`, `UiTable`.

Reproduction :

```bash
mkdir -p ~/tmp/ghidra_proj_c33 ~/tmp/c33
cp -a ~/tmp/ghidra_proj_e7/iav.{gpr,rep} ~/tmp/ghidra_proj_c33/
rungh() { bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
  ~/tmp/ghidra_proj_c33 iav -process libiceage.so -noanalysis \
  -scriptPath "$PWD/tools/ghidra" -postScript "$@"; }
rungh Info.java 561f40 3b80f0 4cc148 497640
rungh UiTable.java ~/tmp/c33/03-table-165ac04.txt 165ac04 22
rungh UiTable.java ~/tmp/c33/16-table-165ac5c.txt 165ac5c 6
rungh Asm.java ~/tmp/c33/02-entry-asm.txt 561f40-562200
rungh DecompXrefs.java -n165eb84
rungh UiArmFlow.java ~/tmp/c33/09-armflow.txt 5846a0 5c9474 5846dc 584574 \
      584a98 584b90 5845dc 584744 5848e0 584c54 561fbc 56e07c 56dfc0 56df28
rungh DecompAt.java 497640 4bcc38 4cc148 5e0850 55328c 4cce64 493f44 493fcc \
      6f7e3c 5fa804 5faa78 55e500 55e1c8 6642c0 663d7c 664c70 664c94 66637c
# décompilation des bras (copie jetable ghidra_proj_c33_s1) :
rungh_s UiArmDecomp.java ~/tmp/c33/10-arms-decomp.log 5846a0 5846dc 584574 \
      584a98 584b90 5845dc
rungh_s UiArmDecomp.java ~/tmp/c33/11-arms-decomp2.log 584744 5848e0 584c54 \
      561fbc
rungh_s UiArmDecomp.java ~/tmp/c33/12-arms-decomp3.log 56e07c 56dfc0 56df28 \
      518bbc 514f14
python3 ~/tmp/c33/p30rec.py > ~/tmp/c33/13-records.txt
```

Les projets d'origine `~/tmp/ghidra_proj_e7` (et les autres `ghidra_proj_*`)
**ne sont jamais modifiés**.
