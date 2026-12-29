# 71 — Dossier Ghidra du panneau P=13 « Boutique / inventaire » (Mainstore)

Analyse statique du 27 décembre 2026 (tâche C31). Projet Ghidra **privé**
`~/tmp/ghidra_proj_c31`, copie de `~/tmp/ghidra_proj_e7`, binaire
`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`,
base d'image `0x100000`. Les sorties brutes (pseudocode, listings, tables,
extraction et relevé des 60 fiches) restent hors dépôt dans
`/home/yatomi/tmp/c31/`. Commandes et vérifications :
[transmission](../docs/archive/progress/dossier-p13.md).

**Adresse Ghidra = vaddr ELF + 0x100000.** Toutes les adresses, offsets et
tailles sont hexadécimaux ; les indices de fiche `i`, les identifiants de
panneau `P` et les numéros de ressource sont décimaux. Niveau de confiance :
**élevée** = lecture directe du code, de la table ou des données extraites ;
**moyenne** = faisceau d'indices ; **basse** = piste non vérifiée. Aucun
pseudocode ni texte `.LANG` n'est recopié : ce document est une synthèse.

Complète [64 §3](64-ui-panneaux.md) (carte des panneaux), suit le modèle
[66](66-panneau-ui.md) (P=12) et reprend la méthode de
[68](68-hud-1to1.md) (extraction des fiches depuis l'asset `19`).

---

## 0. Résumé et corrections à C21

1. **P=13 est bien la boutique** : entrée de branche `560a84`
   (`table 1659640[13]`, relu, confiance élevée), ouverte depuis le HUD par
   `4945ec(UI)` → `497640(UI, 0x0d, 0, 1)` + `sfx_ui_open` (relu, élevée) et
   fermée par `4bcc38(UI, 0x0d, 0)` → `552ddc(UI, 0)` (relue, élevée).
2. **Ce n'est pas un panneau à « catégories »** : il n'y a **aucune** chaîne
   `Mainstore_category_*` dans le binaire (confirmé : `FindStr` de C21 et
   recherche des chaînes référencées par le corps). Le corps `560a84` ne
   référence **que deux clés `.LANG` de titre** :
   `MessageInventory_Title` (i=53) et `MessageCollection_Title` (i=54), plus
   `MessagePlace` dans l'aperçu article `61cda4`. Les noms d'articles et
   leurs prix viennent de **données d'exécution** (tableau de 12 chaînes
   `UI+0x1050` et 12 compteurs `UI+0x1068`), pas de constantes du binaire.
3. **60 fiches** (et non 2 bras) : elles sont stockées dans l'asset APK
   `19` (AuroraX, 113 entrées), bloc `P=13` LZMA1, comme en C27. Le
   sous-dispatch n'est pas une table unique mais **quatre tables courtes**
   (§4) plus un **clip** (i=3) et un **retour de clip** (i=47). La mention
   « 2 bras » de C21 est donc l'effet du parcours en largeur qui coupait sur
   les `br x8` intermédiaires.
4. `683f84` n'est pas un bras de dessin : c'est un **chercheur
   d'article** (clé de chaîne → pointeur de définition, `6849cc`) appelé par
   les bras 10…43 avant `61cda4`.
5. `664c70`/`664c94` ne sont pas des bras de dessin : ce sont les prédicats
   d'état **survol/focus** (3) et **maintien** (4) d'un bouton
   (`bouton+0x5c`), appelés par les bras i=10…43 pour ORer l'état dans la
   fiche d'aperçu.
6. `4db290(UI, 0x0d, n, 3)` (accesseur champ 3 = `y`) est utilisé comme
   **ancre de position** : les fiches 4 et 5 servent de gabarit de carte, les
   fiches 4/5/6/9 de repères pour l'aperçu.
7. `6e1844`/`6e17c8` sont les chargeurs de ressources : `"/28"` est la
   **famille de sprites de la boutique** (§8).

---

## 1. Panneau retenu, entrée, cycle de vie

| Élément | Valeur | Preuve (Ghidra) | Confiance |
|---|---|---|---|
| `P` | **13** (`0x0d`) | `497640(UI,0x0d,0,1)` dans `4945ec`, `4bcc38(UI,0x0d,0)` | élevée |
| Entrée de branche | **`560a84`** | `table 1659640[13]` (`1659674`), dispatch `55e9cc`/`55ea74` | élevée |
| Nombre de fiches | **60** (index 0…59) | bloc `P=13` de l'asset `19` (`/tmp/c31/13-records.txt`) | élevée |
| Ouverture HUD | callback i=83 → `4945ec` : `83bf64(0x4ffd)`, `457600+0x294 = 6`, garde `6f7e3c(world,0,0,0x53)`, `6c6428` (toast `0x25`), `UI+0x864 = 0` (défilement), heure `UI+0x1080` vidée, `4c888c` (état HUD), `4e62dc(UI,1)`, `497640(UI,0x0d,0,1)`, `sfx_ui_open`, `7a47fc`, `494a90` | `4945ec` | élevée |
| Ouverture | `497640` cas `0xd` : **`UI+0x8f4 = 2`, `UI+0x8f8 = 0`** (fondu, §5) **si** le panneau précédent (`UI+0x11ee8`) n'est pas `0x15` (P=21) ; sinon pas de fondu | `497640` | élevée |
| Initialisation | `55328c(UI,0x0d)` (restaure les fiches depuis `UI+0x1198`), `5e0850(UI,0x0d)` (liaisons boutons, §7), panneau empilé (`UI+0x238…0x240`), `UI+0x17a0[13] = 1` | `497640` `LAB_004978d0` | élevée |
| Mise en place `5e0850` cas `0xd` | `552ddc(UI,1)` (compteur famille boutique), `4e62dc(UI,1)` (tiroirs HUD), préambule de cadre (§3), 14 liaisons `6563b4` | `14-defs.log` | élevée |
| Fermeture | `4bcc38(UI,0x0d,0)` → `552ddc(UI,0)` ; `UI+0x11ee8 = 0x0d`, `UI+0x17a0[13] = 0`, `UI+0x1814[13] = 0` | `4bcc38` | élevée |
| Rôle du compteur | `552ddc(UI,1)` à l'ouverture, `(UI,0)` à la fermeture : incrémente/décrémente `UI+0x11fe0` et commute un timer audio (`DAT_19ac320`) | `552ddc` | élevée (mécanisme) / moyenne (rôle) |

Aucune autre ouverture de `0x0d` n'a été relue dans ce lot (seul `4945ec`
est référencé par [64 §4](64-ui-panneaux.md)). `4bcc38` traite `0x0d` dans
le même cas que `0x15` (P=21) et `0x1d` (P=29) → **famille boutique**.

---

## 2. Cadre commun de dessin et ordre

`55e500(UI, P, x, y, …)` parcourt les fiches par **indice croissant** et
aiguille sur `fiche[0]` (i16) — même boucle que P=12 ([66 §2](66-panneau-ui.md)),
relue ici : `type 1` → `54313c` si `fiche[0x14] != 0` ; `type 2` →
`5df2ec` ; `type 4` → `5df108` ; `type 7` → `55e820(UI,P,i)` si
`fiche[0x0e] != 0`. Confiance élevée.

Le **cadre de texte** `55e820` (`55e820`–`55ea74`, relu en asm) prépare pour
chaque fiche de type 7 :

| Registre / pile | Valeur | Preuve | Confiance |
|---|---|---|---|
| `w25` / `w28` | `i` / `P` | `55e858`/`55e85c` | élevée |
| `[sp+0xe8]` = X | `fiche.x + (fiche.w >> 1)` (centre X) | `55e9bc`/`55e9c0` | élevée |
| `[sp+0xec]` = Y | `fiche.y + (fiche.h >> 1) + glissement` (centre Y) | `55e9b4`–`55e9b8`, `55ea00` | élevée |
| `[sp+0xe0]` / `[sp+0xdc]` | largeur / hauteur | `55ea20`, `55ea1c` | élevée |
| `[sp+0xf0]` | `fiche.x` | `55e8fc`/`55e900` | élevée |
| `w27` | `fiche.y` via `4db290(UI,P,i,3)` (avec glissement éventuel) | `55e904` | élevée |
| `w23` / `w24` | constantes spéciales `0x0a4cb7ff` / `0x05265c00` posées pour P=13 et P=45 (`55e96c`–`55e99c`) ; **aucune utilisation relue dans les bras P=13** (écrasées avant usage) | `55e990`–`55e99c`, bras | moyenne |
| zone tactile | `fiche[+0x1a] != 0` → `825ac8`/`825960` ; **toutes les fiches T7 de P=13 ont `+0x1a = 0`** → aucune zone tactile de texte | `55e91c`–`55e950`, données | élevée |

Glissement vertical : identique à P=12 (`UI+8f4 == 1`, `UI+8f8 >= 0`,
panneau au sommet) — **P=13 n'utilise pas `UI+8f4 == 1`** (voir §5).

### Ordre de dessin observé (indices croissants, confiance élevée)

| Indices | Nature | Rendu |
|---|---|---|
| 0 | T1 sprite 102 f4, `vis=0` | non dessiné (caché) |
| 1 | T1 sprite 102, frame = `2 × UI+0x11fe8` (0 ou 2), `vis=1` | dessiné **avant le clip** |
| 2 | T1 sprite 606 f3, `vis=1` | dessiné avant le clip |
| **3** | **T7 = rectangle de clip** `(x=18, y=109, w=910, h=742)` | `73f004` : pose le `glScissor` (bras `57a058`) |
| 4…9 | gabarits de la carte article (T1/T7), `x = 1240…1331`, `vis=0` | **jamais dessinés** (hors écran, servent d'ancres à `61cda4`) |
| 10,13,…,43 | 12 fiches T7 « slot » (1×1) : ancre + état du bouton + carte article | bras §4, dessine via `61cda4` |
| 11,14,…,44 | 12 T1 sprite 201, `vis=0` | masqués au départ ; réutilisés comme ancre de sélection (i=46) |
| 12,15,…,45 | 12 T1 sprite 200 f58 (variante 59), `handlers=1`, `vis=0` | boutons d'article, masqués au départ (§7) |
| **46** | T7 = **curseur de sélection** (déplace la fiche 59) | bras `565bcc` |
| **47** | T7 = **retour de clip plein écran** | `73f004(0,0,w_écran,h_écran)` (bras `5807b8`) |
| 48 | T1 sprite 200 f12 (var 32), bouton, `vis=1` | dessiné **hors clip** |
| 49, 50 | T1 sprite 202 f102 / sprite 606 f0, `vis=1` | décor |
| 51 | T1 sprite 200 f13 (var 13), bouton, `vis=1` | onglet gauche (voir §7 : non lié) |
| 52 | T1 sprite 200 f14 (var 34), bouton, `vis=1` | onglet droit → `49409c` |
| 53 | T7 titre onglet, clé `MessageInventory_Title` | bras `5807ec` |
| 54 | T7 titre onglet, clé `MessageCollection_Title` | bras `580690` |
| 55 | T7 (19,125) 909×461, `vis=0` | aucun bras → **non dessiné** |
| 56, 57 | T1 sprite 203 f11 / f12, `vis=1` | décor (flèches latérales, cf. §9) |
| 58 | T1 sprite 102, frame = **3** si `UI+0x11fe8 == 0`, sinon **1** | préambule `560a84` |
| 59 | T1 sprite 4 f71 anim 51 (24_004), `vis=1` | **curseur de sélection**, positionné par i=46, dessiné en dernier |

Le clip (fiche 3) est donc actif pour les indices **4…46** et restauré par
la fiche 47 : les barres/onglets 48…59 sont dessinés sans découpe.
Confiance élevée (ordre de `55e500` + adresses des bras).

---

## 3. Structure des fiches et source des données

- **Source** : asset APK `19` (`/home/yatomi/apks/iav_assets/assets/19`,
  SHA-256 `782ac384…8cd6`), AuroraX 113 entrées, ouvert par
  `4a00bc(ui,"/19")` / `49f9fc(ui,P)` ([68 §2](68-hud-1to1.md)).
  **Bloc P=13** : décalage fichier `0x193b`, octet de tête `0x7f`, clé
  `0x93` (LZMA1 lc/lp/pb déduits), taille décompressée `2984` octets,
  **60 fiches**. Relevé brut complet : `/home/yatomi/tmp/c31/13-records.txt`.
- **Champs** (i16, voir [68 §3](68-hud-1to1.md) pour la preuve du format) :
  `+0x00` type, `+0x02` id, `+0x04` x, `+0x06` y, `+0x08` k, `+0x0a`
  sprite (T1) / largeur (T7), `+0x0c` frame (T1) / hauteur (T7), `+0x0e`
  anim (T1) / état (T7), `+0x10` i8, `+0x12` handlers (>0 = bouton),
  `+0x14` visible, `+0x1a`/`+0x1c` zone tactile, `+0x28` variante (frame
  appuyée/sélection), `+0x2e` rang bouton, `+0x38` drapeaux d'échelle.
- **Coordonnées logiques** : repère hauteur 640, largeur `W×640/H`
  ([68 §1](68-hud-1to1.md)) ; conversion physique `× H_écran/640`.
- **Fiches de P=13 : 22 textes (type 7) et 38 images (type 1)**, aucune de
  type 2 ou 4.
- Les fiches 4…9 et 1/12/58/59 sont des **gabarits ou curseurs** décrits
  ci-dessous ; les positions/tailles des 12 slots sont dans le tableau §6.

### Préambule exécuté à chaque passe (`560a84`–`560adc`, élevée)

1. `fiche 58 (+0x0c)` ← `3` si `UI+0x11fe8 == 0`, sinon `1` (frame du
   sprite 102 du bas de panneau).
2. `fiche 1 (+0x0c)` ← `2 × octet(UI+0x11fe8)` (0 ou 2).
3. `w19` ← `(int)float(UI+0x864)` = **défilement horizontal** de la grille
   (float, remis à 0 à l'ouverture par `4945ec`).
4. `cmp w25,#0x21` (i vs 33) puis `b.gt 565ba0` : le test porte bien sur
   **`i > 33`** (les drapeaux viennent de `560abc`, `fcvtzs` ne les modifie
   pas) — c'est la clé du double jeu de tables §4.

---

## 4. Sous-dispatch (quatre tables, 60 fiches)

Toutes les tables sont des `i32` relatifs à leur base (`ldrsw` + `add` +
`br x8`), format identique à [64 §2](64-ui-panneaux.md).

| Garde | Table | Indices `i` | Bras non vides |
|---|---|---|---|
| `i > 33` (`560abc`, `560ae8` → `565ba0`) | `165a034` | 34…43 | 34→`568890`, 37→`57b55c`, 40→`57b618`, 43→`57b328` |
| idem, `i ∈ 46…54` (`565bac`) | `165a05c` | 46…54 | 46→`565bcc`, 47→`5807b8`, 53→`5807ec`, 54→`580690` |
| `i ≤ 33`, `i ∈ 10…19` (`560aec` → `5687ac`) | `1659fe4` | 10…19 | 10→`5687c0`, 13→`57b3e4`, 16→`57b4a0`, 19→`57b26c` |
| `i ≤ 33`, `i ∈ 22…31` (`560af8` → `560b14`) | `165a00c` | 22…31 | 22→`560b18`, 25→`580518`, 28→`5805d4`, 31→`58045c` |
| `i == 3` (repli `57a058`) | — | 3 | clip `73f004` |
| tout le reste | — | 0,1,2,4…9,11,12,14…21,23,24,26,27,29,30,32,33,35,36,38,39,41,42,44,45,48…52,55,56…59 | épilogue `5cc1dc` (aucun dessin) |

Chaque bras d'index `i ∈ {10,13,16,…}` correspond au **slot**
`k = (i - 10)/3 ∈ 0…11` (confirmé par l'offset de chaîne `k*0x18` lu dans
`UI+0x1050` par les queues `5929b8`, `592aa0`, `592b14`, `592b88`, `590054`,
`590094`, `5900d4`, `590114`, … — relevé `/tmp/c31/13-tails-asm.txt`).

### Bras des slots (`i = 10 + 3k`, k = 0…11)

Tous identiques (exemple `5687c0` pour k=0, confiance élevée) :

1. **Bouton** de la fiche `12 + 3k` : si `fiche[0x12] > 0` et
   `UI+0x11a0[13][fiche[0x2e]] != 0` alors
   - `664760(bouton, scroll + X − fiche4.x + fiche5.x)` (centre X)
   - `664778(bouton, Y − 4db290(0xd,4,3) + 4db290(0xd,5,3))` (centre Y)
   - `w21 = 664c70(bouton) | 664c94(bouton)` (état 3 ou 4)
   avec `fiche4 = (1330,349)` et `fiche5 = (1331,438)` → **centre du bouton
   = `(X + scroll + 1, Y + 89)`** où `(X,Y)` est le centre de la fiche
   label `10+3k` (`Y = y_label` car `h = 1`).
2. `w20 = 6430f0()` (gestionnaire de ressources) ;
   `item = 683f84(w20, UI+0x1050[k])` (définition de l'article, 0 si absent) ;
3. `61cda4(UI, k, item, scroll + X, Y, largeur, état3|4, 0)` → **carte
   article** (§5).

### Bras 46 (curseur), 47 (clip), 53/54 (titres)

- **i=46** (`565bcc`, élevée) : si `UI+0x904 < 12`, lit la fiche
  `sel*3 + 11` de la copie **sauvegardée** `UI+0x1198[13]`, calcule
  `x = (int)(UI+0x864 + fiche.x)`, `y = fiche.y`, puis déplace la
  **fiche 59** à `(x, y)` et la rend visible (`+0x14 = 1`). Sinon
  `fiche59 +0x14 = 0`. Termine par `UI+0x904 = -1`.
  - Cas `lge_lg-e610` / `amazon` (chaîne `DAT_19ac410`, `475988`,
    `strstr`) : décalages `-0x41` / `-0x3c` et chemin alternatif
    `8565dc(x + w/2, y, …)` quand `world+0xa0 != world+0xa8` (moyenne).
  - Si `fiche 107 de P=0` est visible → `609268(UI, 0x0d, 0x2e, 0,0,0,1)`.
- **i=47** (`5807b8`, élevée) : `73f004(gfx, 0, 0, w, h)` — restaure le
  clip plein écran (pointeurs `19831c8`, `1983e90`).
- **i=53** (`5807ec`, élevée) : `53f910(UI, 0x51d, 1|10)` puis
  `5e0050(UI, 0x51d, variante, texte, X, Y, 3, 0xff)` —
  **`MessageInventory_Title`** (adresse `166034a`, longueur `0x16`).
- **i=54** (`580690`, élevée) : `53f910(UI, 0x51d, 1|10)` puis
  `792d90(font, b60, texte, X, Y, 3)` — **`MessageCollection_Title`**
  (adresse `1660361`, longueur `0x17`).

Variante de couleur `v = 10` si `UI+0x11fe8 != 0`, sinon `1` (constante
`1658710/14/18` : R 0,133 / V 0,588 / B 0,788 ; variante 10 : R 0,341 /
V 0,722 / B 0,302 ; `53f910`, élevée).

---

## 5. Aperçu article `61cda4` (carte + textes + « MessagePlace »)

`61cda4(UI, slot, item, X, Y, largeur, état3|4, 0)` — rendu de la carte
d'un article de boutique. Confiance élevée sur l'ordre, moyenne sur les
formules internes (dérivées des gabarits 4…9).

Préambule : si le monde a une entité sélectionnée dont le nom est
`deco_sign` (classe `1985510`), `ani_sloth` (classes `1984b40`/`1985118`)
→ `UI+0x904 = slot` (sélection automatique). Élevée (chaînes citées par
`61cda4`).

Ordre de dessin de la carte :

| # | Élément | Ancre / formule | Preuve | Confiance |
|---|---|---|---|---|
| 1 | **fond de carte** : ressource `6e1844("/28", 1)` (28_001), frame `5`, `78bccc` | `(X, Y)` (centre de la fiche label) | `61cda4`, `165c6cd` | élevée |
| 2 | **image article** : `6e17c8(sprite fiche 12)` = sprite 200 (28_000), frame `58` ou **`59` si état 3/4** | `(X − fiche4.x + fiche5.x, Y − fiche4.y + fiche5.y)` = `(X+1, Y+89)` | `78bccc` 2e appel | élevée |
| 3 | **nom localisé** : clé stockée dans `item+0x18` (std::string) → `72ea74` (localisation) ; police **`0x520`** (`UI+1cf8+0x2900`) | `(X, Y + décalage)` ; mesure `53f6d8`, réduction automatique par `543434` si le texte dépasse (boucle ×`DAT_165b9e8` jusqu'à ≈0,5) ; dessin final `53f500(échelle, UI, font 0x520, texte, X, Y, largeur, 0x11, 10000, 0xff)` | `61cda4` | élevée (mécanisme) / moyenne (décalage exact) |
| 4 | **quantité** `x%i` (format `1662bb2`) **si** `UI+0x1068[slot] > 1` **et** `item+0x30 != 0` | `(fiche8.x + fiche8.w − fiche4.x + X, fiche8.h/2 + (fiche5.y − fiche4.y) + Y)` ; police **`0x51a`** (`0x28d0`), `53f910(0x51a, v)`, `792d90` | `61cda4`, `1662bb2` | moyenne |
| 5 | **libellé `MessagePlace`** | `542f48(UI, 0x520, 0, texte, X, Y_g, fiche9.w, 3, 0xff)` ; `Y_g = Y + (fiche9.y − fiche4.y) + (fiche9.h >> 1)` | `61cda4` | élevée (clé) / moyenne (position) |

Notes :

- Le **nom** et la **quantité** ne sont pas des clés `.LANG` du binaire :
  la clé du nom vient de la définition d'article (`item+0x18`) ; la chaîne
  lue dans `UI+0x1050[k]` est la **clé d'article** (ex. `deco_sign`,
  `ani_sloth`), utilisée seulement pour retrouver la définition.
- `item+0x30 == 0` → taille/icône lues en `item+300` et `item+0xb8` ;
  sinon `665f6c` / `6660c8` / `666220` choisissent une variante de
  ressource selon `UI+0x11fe8` (jeu de données SD/HD). Confiance élevée
  sur l'aiguillage, moyenne sur la sémantique des variantes.
- Le libellé `MessagePlace` est dessiné dans tous les cas (carte active).
- `542f48` comme `543028` dessinent une **ombre noire en (x+1, y+1)**
  d'intensité `alpha/3` (`DAT_165873c = 1/3`) puis le texte (`53f910` →
  `792cf8`/`792d90`/`5e0050`/`53f500`). `543028`/`542f48` : élevée.

---

## 6. Grille des 12 articles (données, élevée)

Deux rangées de 6 colonnes. Pour chaque slot : label (T7 1×1), ancre visuelle
(sprite 201) et bouton (sprite 200 f58). Coordonnées **logiques** (hauteur
640) ; `Δ = (int)float(UI+0x864)` s'ajoute en X.

| Slot k | label `i` | `i` sprite | `i` bouton | label (x,y) | sprite (x,y) | bouton (x,y) | variante sprite |
|---|---|---|---|---|---|---|---|
| 0 | 10 | 11 | 12 | (−51, 246) | (−71, 246) | (−70, 335) | 1 |
| 1 | 13 | 14 | 15 | (−51, 473) | (−71, 473) | (−70, 562) | 2 |
| 2 | 16 | 17 | 18 | (145, 246) | (145, 246) | (146, 335) | 1 |
| 3 | 19 | 20 | 21 | (145, 473) | (145, 473) | (146, 562) | 8 |
| 4 | 22 | 23 | 24 | (341, 246) | (341, 246) | (342, 335) | 6 |
| 5 | 25 | 26 | 27 | (341, 473) | (341, 473) | (342, 562) | 8 |
| 6 | 28 | 29 | 30 | (537, 246) | (537, 246) | (538, 335) | 8 |
| 7 | 31 | 32 | 33 | (537, 473) | (537, 473) | (538, 562) | 8 |
| 8 | 34 | 35 | 36 | (733, 246) | (733, 246) | (734, 335) | 8 |
| 9 | 37 | 38 | 39 | (733, 473) | (733, 473) | (734, 562) | 8 |
| 10 | 40 | 41 | 42 | (929, 246) | (929, 246) | (930, 335) | 8 |
| 11 | 43 | 44 | 45 | (929, 473) | (929, 473) | (930, 562) | 8 |

Structure de la carte relative à l'ancre `(X,Y)` :

| Fiche gabarit | Champs | Valeur logique | Rôle |
|---|---|---|---|
| 4 | T1 sprite 201 f5 (var 6) | (1330, 349) | décalage X de la carte |
| 5 | T1 sprite 200 f58 (var 59) | (1331, 438) | décalage de l'image article |
| 6 | T7 | (1240, 244) 175×74 | largeur de carte (175) |
| 7 | T7 | (1314, 380) 37×30 | (non utilisée dans le chemin relu) |
| 8 | T7 | (1248, 314) 159×88 | largeur/hauteur du nom |
| 9 | T7 | (1256, 423) 144×25 | libellé `MessagePlace` |
| 12 | T1 sprite 200 f58 (var 59) | (−70, 335) | `handlers=1` (gabarit du bouton) |

Cellule de carte (déduite) : origine `(X−1330, Y−349)` ; largeur ≈175 (fiche
6) ; l'image article tombe à `(X+1, Y+89)`. Confiance moyenne (formules
relues, à valider par capture).

---

## 7. Boutons, hitboxes, états, callbacks, cibles

### 7.1 Création et géométrie

- Les boutons sont créés par `55e1c8(UI,13)` (fiches de type 1 avec
  `fiche[0x12] > 0`, rang écrit en `+0x2e`) : [63](63-hud-code.md)
  §« Zones d'entrée ». Rect = **`[a−2, a+w+2] × [b−2, b+h+2]`** (marges
  5,5 de `6642c0`, test `663d7c`), bornes incluses.
- Ici les bras **recentrent** le rect à chaque passe :
  `664760`/`664778` remplacent le centre par `(X+scroll+1, Y+89)` en
  conservant la largeur/hauteur courante (donc `w`, `h` de la frame 58 du
  sprite 200 + 5). Confiance élevée sur le mécanisme, moyenne sur la taille
  exacte (taille de frame non extraite).
- **Boutons liés (14) dans `5e0850` cas `0xd`** (tous par
  `6563b4(bouton+0xc0, UI, délégué, 0)`, élevée) :

| Fiche | Rôle | Délégué | Cible / effet | Son |
|---|---|---|---|---|
| 48 | bouton haut (920,88) | `513dc4` | teste `6f7e3c(world,0,0xd,0x30)` ; si OK : `4c92c4`, `4c9264`, `sfx_ui_close`, **`4bcc38(UI,0x0d,0)`** (ferme P=13), `7a4cb4(audio,"Inventory")` + `7a4cb4(audio,"inventory")`, vide `UI+0x1080` ; sinon `sfx_ui_denied` | `sfx_ui_close` / `sfx_ui_denied` |
| 12,15,18,21,24,27 | slots 0…5 | `646334`…`64635c` | `498d84(UI, k)` (k = 0…5) | voir §7.2 |
| 30,33,36,39,42,45 | slots 6…11 | `646364`…`64638c` | `498d84(UI, k)` (k = 6…11) | voir §7.2 |
| 52 | onglet droit (607,60) | `49409c` | si `6f7e3c(world,0,0xd,0x34)` : masque fiche 59, vide `UI+0x1080` et `UI+0x800`/`UI+0x328`, `sfx_ui_select`, `4bcc38(UI,0x0d,0)`, `7a4b74(audio,"Collections")`, **`497640(UI,0x15,0,1)`** (P=21 Inventaire), `4cfef0(UI)` ; sinon `sfx_ui_denied` | `sfx_ui_select` / `sfx_ui_denied` |

- **Fiches sans délégué** : `51` (onglet gauche, `handlers=1`, visible) et
  `5` (gabarit hors écran, `handlers=1`) ne sont liées ni dans `5e0850`
  cas `0xd` ni dans les autres cas relus. Pour 51, l'absence de délégué est
  cohérente avec un onglet **actif** (P=13 est l'onglet « Inventory ») ;
  point à confirmer à l'écran (§11).
- **Textes cliquables** : aucun (toutes les fiches T7 ont `+0x1a = 0`).

### 7.2 Callback d'article `498d84(UI, slot)` (confiance élevée)

1. `642f60` + `69dac4` : parcourt le catalogue du monde pour retrouver
   l'entrée de `UI+0x1050[slot]` ; `UI+0x1150 = rang`.
2. `69e9c0(local, monde, rang)` : chaîne de l'entrée ; si vide → fin.
3. Contrôle de disponibilité : `6f7e3c(world, 0, 0xd, iVar5)` avec
   `iVar5 = 11` (0xb) ou `(rang−1)*3 + 14` (0xe), borné à 11 pour
   `rang > 11`. Échec → `sfx_ui_denied`.
4. Si l'entité sélectionnée est `ani_sloth` ou la définition d'article est
   absente → bascule vers le dialogue **`MessageCannotUseCraftable`** /
   `MessageCashConfirmCancel` / `MessageCashConfirmYes` (`6f36cc`).
5. Sinon : `4c92c4`, `4c9264`, `sfx_ui_confirm`, **`4bcc38(UI,0x0d,0)`**
   (ferme P=13), calcule le point de pose (centre écran `≫1` via
   `19831c8`/`1983e90`), `497504`, `666b94`+`714304` (objet de placement),
   **`4da8c4(UI, &x, &y, objet)`**, `73c23c`, `497fc8`, écrit `UI+0x468` =
   objet, `UI+0xa45 = 1`, `UI+0x950 = 1`, `UI+0xa3f = 1`, `6f0a28` (plante
   l'objet), et si `item+0x30 == 2` remet à 0 une série de compteurs puis
   `499c54(UI, …, 0)`. Fin : `6fc338(0x1e)`, `702b38(0x1e)`, `86647c(0x1e)`,
   `6f7164(world, 0x1e)`.
6. `UI+0x800`/`UI+0x328`/`UI+0x1080` vidés, `64b068` libéré.

Les **trois valeurs de `item+0x30`** relues : `0` (article simple),
`2` (article « plaçable », déclenche `499c54`), autre (chemin par défaut).
Confiance moyenne.

### 7.3 États du bouton

`bouton+0x5c` : 0/1 imposé par `4cbf70` / `4e3c54` (masqué/visible),
3 = survol/focus, 4 = maintien intérieur, 5/6 = relâchement (délégué
`+0xc0`) — mécanisme [63](63-hud-code.md) §« Zones d'entrée ».
Les bras i=10+3k lisent `664c70` (==3) et `664c94` (==4) pour passer
l'état appuyé à `61cda4` (variante de frame 59 de l'image article).

### 7.4 Sons du panneau

| Son | Où | Preuve |
|---|---|---|
| `sfx_ui_open` | ouverture HUD (`4945ec`) | chaîne `165cf82`, `4945ec` |
| `sfx_ui_close` | fiche 48 (`513dc4`) | chaîne `165cf8e` |
| `sfx_ui_confirm` | achat/pose (`498d84`) | `498d84` |
| `sfx_ui_denied` | refus (`498d84`, `513dc4`, `49409c`) | chaîne `165cf4b` |
| `sfx_ui_select` | onglet droit (`49409c`) | `49409c` |
| `sfx_ui_expand` / `sfx_ui_retract` | tiroirs HUD refermés par `4e62dc(UI,1)` à l'ouverture | `4e62dc` |

Aucun son dans les bras de dessin (§4/§5).

---

## 8. Textes (clés `.LANG` seulement)

| Emplacement | Clé | Police | Échelle / alignement | Couleur | Preuve | Confiance |
|---|---|---|---|---|---|---|
| Onglet gauche (i=53) | `MessageInventory_Title` | `0x51d` | 1.0 / 3 (centré) | `53f910` 1 ou 10 + ombre (`5e0050`, alpha 0xff) | `5807ec`, `166034a` | élevée |
| Onglet droit (i=54) | `MessageCollection_Title` | `0x51d` | 1.0 / 3 | idem (`792d90`, sans ombre explicite) | `580690`, `1660361` | élevée |
| Nom d'article (aperçu) | clé portée par `item+0x18` | `0x520` | 1.0 → réduite si dépassement / gauche | `53f910` 1 ou 10 | `61cda4` | élevée (mécanisme) |
| Quantité / prix | format `x%i` (`1662bb2`) | `0x51a` | 1.0 | `53f910` 1 ou 10 | `61cda4` | moyenne |
| Libellé « placer » | `MessagePlace` | `0x520` | 1.0 / 3 + ombre | `53f910` / `542f48` (0xff) | `61cda4` | élevée |
| Dialogue (achat impossible) | `MessageCannotUseCraftable`, `MessageCashConfirmCancel`, `MessageCashConfirmYes` | — | — | — | `498d84` | élevée |

Aucune **chaîne littérale** propre à P=13 en dehors de `Collections`
(panneau 21) et des textes de dialogue ci-dessus ; `x%i` est le seul format.

---

## 9. Ressources

### 9.1 Familles (`66637c`, élevée)

`sprite id → famille` par tranches de 100 (`[0,100)` → `/24`, `[100,200)` →
`/26`, `[200,300)` → `/28`, `[300,400)` → `/30`, `[400,500)` → `/32`,
`[500,600)` → `/34`, `[600,700)` → `/36`, `[700,800)` → `/38`,
`[800,900)` → `/40`, `[900,1000)` → `/42`, `[1000,1100)` → `/44`) ;
`6e17c8(res, id)` = `49b3e8` (`66637c`) + `6e1844(res, nom, id)`.
Sous-index = `id % 100` (`6e1844`, `6e1844+…`) ; en mode `UI+0x11fe8 != 0`,
`5e07c8` remappe quelques ids (`0x12f`… → `0x130`, `0x321` → `0x322`).

### 9.2 Sprites utilisés par P=13

| Id interne | Famille | Cache local (`~/iav-cache/`) | Frames utilisées | Confiance |
|---|---|---|---|---|
| `4` | `/24` | `meta/24_004.bin` (674 frames, 177 anims) | f71 + anim 51 (fiche 59) | élevée (déjà prouvé C27) |
| `102` | `/26` | `meta/26_002.bin` (8 frames) | 0, 2, 1, 3, 4 | moyenne (bornes compatibles) |
| `200` | `/28` | `meta/28_000.bin` (142 frames) | 12, 13, 14, 58, 59 | élevée (bornes + usages) |
| `201` | `/28` | `meta/28_001.bin` (92 frames + 41 aframes) | 5, 8 (+ variantes 1/2/6/8) | élevée (bornes) |
| `202` | `/28` | `meta/28_002.bin` (256 frames) | 102 | élevée (bornes) |
| `203` | `/28` | `meta/28_003.bin` (17 frames) | 11, 12 | élevée (bornes) |
| `606` | `/34` | `34_006` **absent du cache extrait** (la famille `/34` n'a que `34_000`/`34_001`) | 0, 3 | basse (à confirmer) |

Fond de carte de l'aperçu : `6e1844("/28", 1)` = **`28_001`, frame 5**
(élevée, chaîne `165c6cd` = `"/28"`).

### 9.3 Polices (identifiants internes `UI+1cf8`)

| Id | Offset `UI+1cf8` | Usage P=13 | Correspondance fichier |
|---|---|---|---|
| `0x51a` | `+0x28d0` | quantité/prix (`x%i`) | à confirmer |
| `0x51d` | `+0x28e8` | titres d'onglets | à confirmer |
| `0x520` | `+0x2900` | nom d'article, `MessagePlace` | à confirmer |

### 9.4 Table locale `21_002`

`~/iav-cache/tables/21_002.bin` (34 312 octets, famille APK `21` entrée 2) :
catalogue de **621 entrées** (u32 en tête = 621, puis des chaînes de type
`ani_*`, `deco_*`, `fun_*`, `spe_*`, dont `ani_sloth` et `deco_sign`). Les
enregistrements font 35 octets utiles après le nom (format non décodé ici).
C'est le catalogue dans lequel `498d84` cherche la chaîne de `UI+0x1050[k]`
(`69dac4`) ; la correspondance exacte catalogue ↔ `UI+0x1050` reste à
confirmer (moyenne).

---

## 10. Transitions, visibilité, minutage

- **Fondu** : `UI+0x8f4 = 2`, `UI+0x8f8 = 0` à l'ouverture sauf si le
  panneau précédent est `0x15` (`497640`). Facteur `UI+0x81c = t/DAT_165ba00`
  (même cadre que P=12, [66 §5](66-panneau-ui.md)) ; `DAT_165ba00` vaut
  `0.0` dans le fichier (initialisé à l'exécution) → **durée non résolue**.
- **Pas de glissement** : `55e500` n'active le glissement que si
  `UI+0x8f4 == 1`, jamais posé par P=13.
- **Défilement horizontal** : `UI+0x864` (float, remis à 0 par `4945ec`) ;
  entre dans `x` des boutons/hitboxes (§4) et de la carte article (§5) ;
  son écriture en cours de panneau n'est pas tracée (probablement un
  glissé de doigt sur la grille) → §11.
- **Visibilité** : les 12 slots (labels T7 + sprites/boutons T1) partent
  avec `vis = 0` et ne sont pas dessinés. Le writer `00494a90` remplit les
  vecteurs de clés `UI+0x1050` et de compteurs `UI+0x1068` depuis la
  collection de `0069eaac`; cette fonction ne prouve pas l'activation des
  fiches. `4cbf70`/`4e3c54` forcent `+0x14` et l'état bouton 0/1, mais leur
  chaîne d'appel qui rend visibles les 12 slots reste à relier.
- `61cda4` ne s'exécute que si `683f84` retourne une définition
  d'article ; le bras appelle toujours `61cda4` mais `param_3 == 0` coupe
  le rendu. Confiance élevée.

---

## 11. Inconnues, valeurs non résolues, points à vérifier à l'écran

1. **Contenu de la collection au premier lancement** : `004945ec` appelle
   `0069eaac`, cherche `ani_sloth` pour le chemin objet de type 3 (et
   `deco_sign` pour l'autre branche), puis arrondit l'indice trouvé vers le
   bas au pair avec `& ~1` avant `00494a90`. Si la clé est absente, l'index
   reste à zéro. Ce writer met deux clés précédentes dans les slots 0/1 si
   elles existent, la clé à l'indice pair dans le slot 2, puis les suivantes
   dans les slots 3–11 si
   `00475988` les accepte. Le rang de `ani_sloth` est donc calculé depuis
   cette collection runtime, pas fixé dans le code. `0069eaac` sélectionne
   l'arbre du gestionnaire `+8` par `UI+0x11fe8`; en mode 0, il copie les
   clés de cet arbre sans filtre de modèle. Le chemin de première ouverture
   `0048c6b4` appelle `00642f60` puis `0069d8e8`, qui vide les deux arbres P13.
   `004951e8 → 0062c6fc` cherche `ani_sloth` par nom dans les pointeurs
   d'offres `UI+0xff0..+0xff8`, écrit la sélection dans `UI+0x9bc` et appelle
   `005f1edc` pour positionner page et curseur; cette voie ne remplit pas
   `UI+0x1050/+0x1068`. Ces vecteurs de clés/comptes sont alimentés par
   `00494a90` depuis `0069eaac`, puis lus par `61cda4` pour dessiner les cartes.
   `005f1edc` copie séparément les pointeurs visibles dans `UI+0x1008`; le lien
   entre ces listes et les écritures qui activent les slots de carte reste
   inconnu. Un chargement peut repeupler le singleton : `00832ef4` appelle
   `0069dd68` par entrée du flux, mais son appelant identifié `007b196c`
   n'exécute cette voie que sous le tag `IOS`; la branche `ANDROID` ne la
   charge pas. Aucun chemin depuis le premier lancement Android n'est établi
   dans les exports disponibles.
2. **Prix / monnaie** : le panneau n'affiche en `61cda4` qu'un format
   `x%i` conditionné à `count > 1` et `item+0x30 != 0`. Le prix en pièces
   ou glands n'est pas lu dans le corps de P=13 (probablement dans
   `498d84` / le dialogue de confirmation). À vérifier à l'écran : quel
   texte apparaît sous la carte et dans la confirmation.
3. **Onglet 51 (gauche) sans délégué** : rôle exact (onglet actif ou
   bouton non lié), à tester par clic.
4. **Bouton 48** : identifié comme fermeture (`4bcc38(0x0d)`) après le
   contrôle `6f7e3c(world,0,0xd,0x30)` ; texte/icône exacts à l'écran.
5. **Curseur 59** : déplacement sur `sel*3+11` de la copie sauvegardée ;
   vérifier visuellement la position quand la grille est défilée (`UI+0x864`).
6. **Défilement** : écriture de `UI+0x864` non tracée ; mesurer à l'écran
   si la grille défile horizontalement et l'amplitude.
7. **Fiche 606** : famille `/34` mais sous-index 6 absent du cache local
   extrait ; vérifier si les sprites 2 et 50 s'affichent (sinon
   correspondance à corriger).
8. **Taille exacte des hitboxes** : dépend de la frame 58 du sprite 200
   (28_000) + marges 5,5 ; bornes de frame non extraites ici. À mesurer au
   doigt (clic en bord de bouton).
9. **Durée du fondu** `DAT_165ba00` (initialisée à l'exécution) et
   `825060()` non décompilée.
10. **`item+0x30`** : valeurs 0 / 2 relues, autres cas non couverts.
11. **Fiche 55** (T7 909×461, `vis=0`) : aucun bras → non dessinée ;
    confirmer qu'elle n'est jamais activée.
12. **`7a4cb4` / `7a4b74`** : appelés avec `"Inventory"`, `"inventory"` et
    `"Collections"` ; assimilés à un changement d'ambiance/musique
    (moyenne) — à confirmer par écoute.
13. **`4cfef0(UI)`** après ouverture de P=21 (onglet 52) : non décompilé.
14. **Constantes `w23`/`w24`** posées pour P=13 et P=45 (`55e990`) :
    aucune utilisation relue ; à confirmer qu'elles sont mortes.

---

## 12. Provenance

Sorties brutes hors dépôt (`/home/yatomi/tmp/c31/`) :

| Fichier | Contenu |
|---|---|
| `01-info.log` | base d'image `0x100000`, fonctions `61cda4`, `683f84` |
| `02-entry-asm.txt`, `09-frame-asm.txt`, `11-dispatch-asm.txt`, `12-arms-asm.txt`, `13-tails-asm.txt`, `15-tail10-asm.txt`, `23-store-arm.txt` | listings assembleur du cadre `55e820`, de l'entrée `560a84`, des bras et des queues |
| `03-decomp-a.log` | `61cda4`, `683f84`, `664c70`, `664c94`, `4db290`, `4945ec`, `6e1844`, `6e17c8`, `552ddc`, `73f004`, `5f1340`, `54313c`, `55e500` |
| `04-decomp-b.log`, `05-decomp-c.log` | helpers boutons/textes, `497640`, `4bcc38` |
| `06-table-165a00c.txt`, `08-tA/B/C.txt`, `24-table-1659640.txt` | tables de sous-dispatch P=13 et table de dispatch principale |
| `07-regions-asm.txt` | entrées `5687ac`, `57a058`, `565ba0`, `58045c` |
| `10-slice1.txt` | décompilation de tranche `55e820-55e9c0` (échec flot) et `560a84-560b20` (switch complet) |
| `13-records.txt`, `p13.py` | extraction et relevé des **60 fiches** du bloc P=13 de l'asset `19` |
| `14-defs.log` | `55328c`, `5e0850` (cas `0xd` : liaisons boutons) |
| `16-cb.log`, `20-513.log`, `21-open.log` | `498d84`, `49409c`, `513dc4`, `4e62dc`, `4cbf70`, `4e3c54`, `6563b4`, `6642c0`, `663d7c`, `6647a4`, `4e6640`, `7a4cb4` |
| `17-res.log`, `18-id2name.log`, `19-helpers.log`, `25-index.log` | `6e1844`/`6e17c8`/`66637c`/`5e07c8`, `53f910`, `53f500`, `542f48`, `543434`, `5e0050`, `792d90`, `78bccc`, `665f6c`, `6660c8`, `666220` |
| `22-xref4e3c54.log` | xréfs de `4e3c54` (localisation des écritures de visibilité) |

Scripts réutilisés sans modification : `tools/ghidra/{Info,Asm,DecompAt,
DecompXrefs,UiSlice,UiTable}.java`. **Aucun script ajouté.**

Reproduction :

```bash
mkdir -p ~/tmp/ghidra_proj_c31 ~/tmp/c31
cp -a ~/tmp/ghidra_proj_e7/iav.{gpr,rep} ~/tmp/ghidra_proj_c31/
rungh() { bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
  ~/tmp/ghidra_proj_c31 iav -process libiceage.so -noanalysis \
  -scriptPath "$PWD/tools/ghidra" -postScript "$@"; }
rungh Info.java 560a84 61cda4 683f84
rungh UiTable.java ~/tmp/c31/24.txt 1659640 14
rungh UiTable.java ~/tmp/c31/08-tA.txt 1659fe4 10
rungh UiTable.java ~/tmp/c31/06-t.txt 165a00c 10
rungh UiTable.java ~/tmp/c31/08-tB.txt 165a034 10
rungh UiTable.java ~/tmp/c31/08-tC.txt 165a05c 9
rungh DecompAt.java 61cda4 683f84 664c70 664c94 4db290 4945ec 6e1844 6e17c8 552ddc 73f004 54313c 55e500
rungh DecompAt.java 497640 4bcc38 5e0850 55328c 498d84 49409c 513dc4
rungh Asm.java ~/tmp/c31/asm.txt 55e820-55e9c8 560a84-561400 5687c0-568950 57b26c-57b700 580680-580840
```
(Copies jetables `ghidra_proj_c31_s1` pour les tranches `UiSlice` ; les
projets d'origine `~/tmp/ghidra_proj_e7` ne sont jamais modifiés.)
