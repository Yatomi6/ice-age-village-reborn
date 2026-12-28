# 68 — HUD du village 1:1 : dossier Ghidra complet (P=0), C27

Analyse statique du 27 décembre 2026 (tâche C27, branche `agent/hud-1to1`).
Complète [63](63-hud-code.md) (décodage C19) et
[integration-hud](../docs/archive/progress/integration-hud.md) (C20).
Méthode, commandes et vérifications : [hud-1to1](../docs/archive/progress/hud-1to1.md).
Sorties brutes (listings, pseudocode, scripts, table brute des 137 fiches) :
`/home/yatomi/tmp/c27/` — **hors dépôt**.

## 0. Ce qui change par rapport à C19

1. **Les fiches de `P=0` sont retrouvées et extraites** : elles ne sont pas
   construites par du code mais **stockées** dans l'asset APK `19`
   (AuroraX, 113 entrées), bloc `P` = bloc LZMA. 137 fiches pour `P=0`.
   Chaque fiche donne type, x, y, sprite/image, frame, animation, variante,
   compteur de handlers, visibilité.
2. **Repère** : les coordonnées des fiches sont **logiques**, hauteur
   **640**, largeur `W_écran × 640 / H_écran` (donc 1024 pour la capture
   1168×730). La conversion physique est `× H/640` sur les deux axes.
   Les pourcentages de `HudLayout::new` ne correspondent à rien.
3. **Ressource** : le sprite `4` du HUD est prouvé = **`24_004`**
   (`~/iav-cache/meta/24_004.bin` / `textures/24_004.png`), par les bornes
   des frames (barre XP 208×33, 5 icônes d'action 99×88, variantes appuyées
   313…318, barre haute 57 px de haut).
4. **Colonne d'actions** : ordre haut → bas **Shop, Breeding, Collection,
   Social, Menu** (clés `.LANG` lues dans le corps de chaque cas), clip
   (849,99) 102×458, icônes 99×88, libellés 82×19 centrés.

Confiance : **élevée** pour tout ce qui est lu dans les données ou le code
cité (adresse/provenance à chaque ligne), **moyenne (M)** pour les
interprétations (`HudLayout`/pairing), **basse (B)** signalée.

Adresse Ghidra = vaddr ELF + `0x100000`. Les adresses de ce document sont
données en espace Ghidra (comme 63/64) ; `objdump` les donne à −`0x100000`.

## 1. Repère, échelle et formules (élevée)

Globaux (Ghidra) : `1986954` largeur physique, `1986958` hauteur physique,
`198695c` **hauteur logique**, `1986960` **largeur logique**.

- `743f98(w,h)` (appelé à `35bf5c` depuis `Application::SecondaryInit`,
  après `PackageUtils::GetWidth/GetHeight`) écrit la taille physique puis
  fixe la **hauteur logique** à **640** (`0x280`), avec des exceptions
  selon la résolution (768/720… : `0x300` pour 1024×768/2048×1536,
  `0x2d0` pour 1024×720/1280×960). Élevée.
- `74409c–7440b8` : `largeur_logique = tronc(w_phys × hauteur_logique /
  h_phys)` (même code, division `s0 = hauteur_logique / h_phys` puis
  `largeur_logique = w_phys × s0`). Élevée. Pour 1168×730 : **1024**
  (exactement) ; pour 938×522 : **1150** ; pour 1280×720 : **1138**.
- `4c135c` (fin) écrit, à chaque (re)chargement de panneau :
  `UI[824] = largeur_logique / 960.0` et `UI[828] = hauteur_logique / 640.0`
  (constantes `1658664 = 960.0`, `1658668 = 640.0`). Élevée.
- `73f004` (découpage) : `glScissor(x×w_phys/w_log, (h_log−y−h)×h_phys/h_log,
  w×w_phys/w_log, h×h_phys/h_log)`. Élevée.
- Conséquence 1:1 : soit `s = H_écran / 640`. Alors
  **`x_px = x_log × s`, `y_px = y_log × s`, `w_px = w_log × s`** (les deux
  axes ont le même facteur) et la largeur logique utile vaut `W_écran / s`.
- `54313c` (dessin de sprite) applique en plus les drapeaux de la fiche
  `+0x38` (i28) : bit 0 → échelle X = `UI[824]/1.0`, bit 1 → échelle Y =
  `UI[828]/1.0` (`DAT_019860d0`, constante 1.0 en `16586d0`). Aucune fiche
  de `P=0` n'a ces bits. Élevée.

### Ancrage à droite (M)

Mesures sur captures (hors dépôt) :

| Élément | logique | 1168×730 prédit | 1168×730 mesuré | 938×522 prédit | 938×522 mesuré |
|---|---|---|---|---|---|
| GOALS icône | (10,536) 100×100 | 11–125 / 611–725 | 18–146 / 628–730 | 8–90 / 437–519 | 26–82 / 467–509 |
| STUFF icône | (850,532) 100×100 | 970–1084 | **1040–1160** | 693–775 | **856–928** |

GOALS correspond sans correction ; STUFF est décalé vers la droite de
`largeur_logique − 960` (64 en 1024, 190 en 1150). Même ordre de grandeur
pour la colonne d'actions et le côté droit de la barre haute. Conclusion M :
les éléments **ancrés à droite** utilisent `x_aff = x_fiche +
(largeur_logique − 960)` ; le bloc gauche (nom, niveau, XP) reste en
coordonnées absolues. À confirmer à l'écran (voir §9).

## 2. Source des fiches : asset `19` (élevée)

- `/home/yatomi/apks/iav_assets/assets/19`, 34 313 octets, AuroraX
  (inventaire `research/asset-inventory.json` : type aurorax, 113 entrées),
  SHA-256 `782ac384abea68fa51544e9fa8c94a29d3ca24f8e41d3776b17faeb149cf8cd6`.
- Ouverture par le moteur : `4a00bc(ui, "/19")` et `49f9fc(ui, P)` —
  chaîne du nom d'archive construite à `49fb80` (`sprintf("/%i",
  *(ui+0xc60))`) ; `4afc18` (index) lit `u16 n = 113` en tête, puis
  `n` offsets `i32` relatifs au fichier ; le sous-bloc du panneau `P`
  commence à `offsets[P+1]` et a pour longueur `offsets[P+2] −
  offsets[P+1]` (l'offset 0 vaut 1 et n'est pas utilisé).
- Bloc compressé si le premier octet est ≥ `0x7f` (`49fd9c`) : l'octet
  suivant code `(lc, lp, pb)` (`b = pb*45 + lp*9 + lc`), la taille
  décompressée est un `i32` à `+6`, la charge LZMA1 brute commence à
  `+14` (probabilités `0x300 << (lp+lc) + 0x736`, `kNumMoveBits = 5`,
  `4a2a98` décodeur). Sinon bloc brut.
- **`P=0`** : octet de tête `0x7f`, clé `0x5d` (lc=3, lp=0, pb=2), taille
  `6568` octets, 137 fiches.
- `4c135c(ui, P, data, len)` est le **chargeur de fiches** : il compte les
  fiches (`4c13c8`: longueur = `10 + 2 × i16(+8)`), alloue
  `UI+11b0[P]` (nombre), `UI+1190[P]` (fiches de travail) et `UI+1198[P]`
  (copie d'origine), copie chaque fiche, compte les boutons dans
  `UI+11b8[P]`, et normalise les marqueurs de frame `-2`/`-3` de type 1 en
  drapeaux `0x200`/`0x400` de `+0x0e`.

## 3. Format d'une fiche (élevée)

Tableau de `i16` little-endian, longueur `5 + i4` mots. Champs lus dans
`4c135c` (chargeur), `54313c` (sprite, `FUN_0054313c`) et `65e820`
(texte, `FUN_0055e820`).

| Offset | Nom | Sens | Preuve |
|---|---|---|---|
| `+0x00` | type | 1 = image/bouton, 7 = texte, 4 = autre | `4c135c` (`*psVar7 == 1`) ; `65e500` |
| `+0x02` | id | identifiant interne de l'élément (non utilisé pour l'affichage) | données ; rôle exact à confirmer |
| `+0x04` | x | logique | `54313c`, `65e820` |
| `+0x06` | y | logique | `54313c`, `65e820` (`4db290(...,3)`) |
| `+0x08` | k | nombre de mots `i16` suivants (`longueur = 10 + 2k`) | `4c135c` |
| `+0x0a` | sprite (T1) / **largeur** (T7) | id de ressource image / w logique | `54313c` |
| `+0x0c` | frame (T1) / **hauteur** (T7) | index de frame (T1) / h logique (T7) | `54313c`, `65e820` |
| `+0x0e` | animation (T1) / état (T7) | anim `−1` = frame fixe ; T7 : `0`/`1` | `54313c` |
| `+0x10` | i8 | > 0 → `792db0` autour du dessin (T1) | `54313c` |
| `+0x12` | handlers | > 0 = **bouton** (compté dans `UI+11b8`) | `4c135c` |
| `+0x14` | visible | `!= 0` = fiche active (conditions des cas) | `65e500` (ex. fiche 19) |
| `+0x16` | i11 | valeur de liaison (souvent l'id du parent, 103/80/75/10…) | données |
| `+0x1c` | i14 | paramètre passé au dessin de sprite | `54313c` |
| `+0x22` | i17 | constante 100 sur toutes les fiches `P=0` | données |
| `+0x26` | i19 | indicateur (1 sauf fiches 40/50) | données |
| `+0x28` | variante | frame de remplacement (état appuyé/sélection) | `54313c` (`5def8c`) |
| `+0x2e` | rang bouton | écrit par `45e1c8` (0 avant) | `45e1c8` |
| `+0x38` | drapeaux | bit 0/1 = échelle X/Y par `UI[824]/UI[828]` | `54313c` |

Le libellé, la police et le contenu d'un texte (type 7) ne sont pas dans la
fiche : chaque cas de `P=0` construit sa clé `.LANG` et appelle `542f48`
(police `0x51b`) ou `619cb0` (variante de police selon `UI+11e84`).

## 4. Fiches `P=0` utiles (extraits, élevée)

Table brute des 137 fiches (tous champs) :
`/home/yatomi/tmp/c27/p0_records.txt`. Boîtes logiques calculées en
ajoutant l'ancre de la frame BSPRITE (`24_004`) au point `(x,y)` de la
fiche ; c'est le coin **haut-gauche réel** du sprite.

| # | type | x,y | sprite/frame (ou w×h) | boîte logique | rôle |
|---|---|---|---|---|---|
| 0 | 1 | 441,0 | sp4 fr539 | 7,0 869×57 | fond de la barre haute |
| 7 | 1 | 7,0 | sp4 fr269 | 9,0 232×57 | barre haute, morceau gauche (masque/biseau) |
| 5 | 1 | 683,0 | sp4 fr3 (var 311) | 464,0 428×57 | barre haute, morceau droit |
| 61 | 1 | 354,32 | sp4 fr110 (var 349) | 239,0 245×57 | plaque VIP |
| 68 | 1 | 363,29 | sp4 fr473 | 241,0 244×57 | plaque VIP (variante) |
| 8 | 1 | 21,10 | sp4 fr64 | 23,10 208×33 | **fond de la barre XP** |
| 9 | 7 | 31,9 | 200×36 | 31,9 200×36 | **zone utile / texte XP** |
| 10 | 7 | 59,13 | 170×28 | 59,13 170×28 | **nom du village** |
| 12 | 1 | 31,26 | sp4 fr1 | 7,2 50×48 | **pastille de niveau** |
| 16 | 7 | 17,17 | 30×23 | 17,17 30×23 | **texte niveau / VIP** |
| 6 | 1 | 696,28 | sp4 fr45 (var 312) | 680,11 33×34 | **bouton `+` (gauche)** |
| 11 | 1 | 870,28 | sp4 fr45 (var 312) | 854,11 33×34 | **bouton `+` (droite)** |
| 59 | 7 | 558,18 | 122×20 | 558,18 122×20 | **solde (pièces)** |
| 60 | 7 | 745,18 | 110×20 | 745,18 110×20 | **solde (glands)** |
| 74 | 1 | 928,32 | sp4 fr271 (var 272) | 900,6 58×53 | **bouton menu supérieur** |
| 55 | 1 | 96,556 | sp4 fr489 | 71,530 53×53 | **icône badge de quêtes** |
| 56 | 7 | 78,542 | 41×37 | 78,542 41×37 | **texte badge de quêtes** |
| 52 | 1 | 60,587 | sp4 fr20 (var 21) | 10,536 100×100 | **bouton GOALS** (hexagone) |
| 58 | 7 | 16,606 | 88×19 | 16,606 88×19 | **libellé GOALS** |
| 39 | 1 | 61,586 | sp4 anim12, fr −1 | — | **bouton GOALS (variante animée)** |
| 53/54 | 1 | 25,557 | sp501 fr5 / fr3 | — | pièces du tiroir GOALS (sprite 501) |
| 57 | 7 | 849,99 | 102×458 | 849,99 102×458 | **clip de la colonne d'actions** |
| 79 | 1 | 899,583 | sp4 fr6 | 850,532 100×100 | **bouton STUFF** |
| 78 | 1 | 899,584 | sp4 anim7, fr −1 | — | **STUFF variante animée** |
| 82 | 7 | 859,599 | 80×24 | 859,599 80×24 | **libellé STUFF** |
| 87 | 1 | 899,138 | sp4 fr51 (var 318) | 850,93 99×91 | **action 1 (Shop)** |
| 85 | 1 | 899,227 | sp4 fr50 (var 317) | 850,183 99×88 | **action 2 (Breeding)** |
| 83 | 1 | 899,315 | sp4 fr49 (var 316) | 850,271 99×88 | **action 3 (Collection)** |
| 99 | 1 | 899,403 | sp4 fr48 (var 315) | 850,359 99×88 | **action 4 (Social)** |
| 91 | 1 | 899,488 | sp4 fr47 (var 314) | 850,444 99×88 | **action 5 (Menu)** |
| 90 | 7 | 860,163 | 82×19 | 860,163 82×19 | libellé 1 = `MessageHUD_Tools_Shop` |
| 86 | 7 | 858,251 | 82×19 | 858,251 82×19 | libellé 2 = `MessageHUD_Tools_Breeding` |
| 84 | 7 | 858,338 | 82×19 | 858,338 82×19 | libellé 3 = `MessageHUD_Tools_Collection` |
| 100 | 7 | 858,432 | 82×19 | 858,432 82×19 | libellé 4 = `MessageHUD_Tools_Social` |
| 98 | 7 | 858,510 | 82×19 | 858,510 82×19 | libellé 5 = `MessageHUD_Tools_Menu` |
| 92 | 1 | 1309,622 | sp4 fr46 (var 313) | 1260,578 | 6e icône, hors écran à gauche (voir §9) |
| 104/105 | 1 | 547,9 / 742,5 | sp4 fr454 | 539,33 / 734,29 33×50 | épingles de la barre haute |
| 93 | 1 | 466,32 | sp4 fr464 | 433,−1 66×66 | pastille centrale de la barre |
| 94 | 1 | 465,28 | sp903 fr0 | 467,28 254×57 | bandeau central (sprite 903) |
| 95 | 1 | 467,33 | sp4 fr187 (var 189) | 416,−18 102×102 | avatar / médaillon |
| 17 | 1 | 162,115 | sp4 fr401 (var 402) | 119,72 87×87 | bouton (bulle de collecte ?) |
| 19 | 1 | 197,85 | sp4 fr489 | 172,59 53×53 | icône |
| 40…50 | 1 | −248… | sp4 fr358 (var 351) | hors écran gauche | tiroir latéral gauche (6 entrées) |
| 114…131 | 1/7 | x>1000 ou y>560 | — | hors cadre | fiches d'autres modes / hors HUD |

Coordonnées absolues calculées (mêmes formules, `s = H/640`) :
`s = 0,8156` pour 938×522 (largeur logique 1150) et `s = 1,125` pour
1280×720 (largeur logique 1138).

| Élément | logique | 938×522 | 1280×720 |
|---|---|---|---|
| Barre haute (fond) | 7,0 869×57 | 5,7,0 709×46 | 7,9,0 978×64 |
| Barre XP (fond) | 23,10 208×33 | 18,8,8,2 170×27 | 25,9,11,2 234×37 |
| Nom | 59,13 170×28 | 48,1,10,6 139×23 | 66,4,14,6 191×32 |
| Pastille niveau | 7,2 50×48 | 5,7,1,6 41×39 | 7,9,2,2 56×54 |
| Texte niveau | 17,17 30×23 | 13,9,13,9 25×19 | 19,1,19,1 34×26 |
| `+` gauche | 680,11 33×34 | 554,6,9,0 27×28 | 765,0,12,4 37×38 |
| `+` droite | 854,11 33×34 | 696,5,9,0 27×28 | 960,8,12,4 37×38 |
| Menu haut | 900,6 58×53 | 734,1,4,9 47×43 | 1012,5,6,8 65×60 |
| Solde 1 | 558,18 122×20 | 455,1,14,7 100×16 | 627,8,20,2 137×23 |
| Solde 2 | 745,18 110×20 | 607,6,14,7 90×16 | 838,1,20,2 124×23 |
| Badge quêtes (icône) | 71,530 53×53 | 57,9,432,3 43×43 | 79,9,596,2 60×60 |
| GOALS icône | 10,536 100×100 | 8,2,437,2 82×82 | 11,2,603,0 113×113 |
| GOALS texte | 16,606 88×19 | 13,1,494,3 72×16 | 18,0,681,8 99×21 |
| STUFF icône (ancrée à droite) | 850+Δ,532 100×100 | 848,434 82×82 | 1003,599 113×113 |
| STUFF texte | 859+Δ,599 80×24 | 855,489 65×20 | 1018,674 90×27 |
| Colonne (clip) | 849+Δ,99 102×458 | 848,81 83×374 | 1003,111 115×515 |
| Actions 1→5 | 850+Δ,93 / 183 / 271 / 359 / 444 (99×88) | y 76 / 149 / 221 / 293 / 362 | y 105 / 206 / 305 / 404 / 500 |

`Δ = largeur_logique − 960` (64 en 1024×640, 190 en 1150×640) pour les
éléments ancrés à droite ; confiance M (§1). Sans ancrage, les colonnes
« 938×522 » et « 1280×720 » ci-dessus sont exactes (élevée).

## 5. Barre haute (éléments et états)

- **Fond** : fiche 0 (frame 539, 869×57) + morceau gauche 7 (frame 269,
  232×57) + morceau droit 5 (frame 3, 428×57) + épingles 104/105
  (frame 454, 33×50) + bandeau central 94 (sprite 903) et pastille 93
  (frame 464). Toutes les pièces font **57 de haut** (logique).
- **Nom du village** : fiche 10 (texte, 59,13 170×28), clé
  `MessageHUD_Name` (`59a844`, `5a9cb0`), repli si chaîne vide
  (`J+1f0`), police `0x51b`, fondu `255 × borne(−UI[a00]/500, 0, 1)`
  (`1658794/1658798`), intensité nulle → pas de dessin (élevée, C19).
- **Niveau / VIP** : pastille 12 (frame 1, 50×48) + texte 16 (17,17 30×23)
  + nombre `UI+4d8→+18→+c` (`5a87c`, `59ab10`, `5c450c`) ; la fiche 12
  est aussi la base du badge de niveau (C19, élevée pour la lecture,
  M pour l'appartenance niveau/VIP).
- **Barre XP** : fond 8 (frame 64, 208×33 à 23,10 → la barre *utile* est
  la boîte 9 : x 31, y 9, L 200, H 36). Remplissage = clip
  `(0,0, x + tronc(L×R), h_écran)` (`59abd4`) puis sprite 8, texte de
  pourcentage à `x + tronc(L/2) + 5, Y + 2`, échelle 1, blanc
  (`5c48e4`), intensité `255 × borne(UI[a00]/500, 0, 1)` avec
  `UI[a00] = UI[a00] − UI[cc0]` à chaque passe (`5c3df0`), cas niveau 1
  et niveau 2 à 0 % omis. R = XP(J+284) / seuil du niveau (`67cd78`,
  table `1985238`, niveau J+280−1 plafonné à 147). `UI+a00` et `UI+a04`
  sont initialisés à **−500** par `5e0850` (donc fondu entrant de 500
  unités avant apparition complète). Élevée (C19 + fiches).
- **Soldes** : textes 59 (pièces) et 60 (glands) ; formatés par le code
  (C19 ne relève pas de clé `.LANG` propre : nombres + icônes).
- **Boutons `+`** : fiches 6 (gauche) et 11 (droite), même frame 45
  (33×34), variante 312 (état appuyé). Callbacks C19 : `i=6` → mode 0
  (`514f14 → 493f44 → 4ce0c4`, écrit 0 à `+294` de `457600`), `i=11` →
  mode 1 (`4cce64 → 493ebc → 4ce0c4`, écrit 1, exige `UI+3c0` non nul) ;
  même clé de boutique ; garde `UI+1164` nul, `UI+9cc` remis à 0.
  Attribution pièces/glands **M** (C19 : « attribution par devise à
  confirmer ») : géométriquement le `+` de gauche (680) est proche du
  solde 1 (558…680) et celui de droite (854) du solde 2 (745…855).
- **Menu supérieur** : fiche 74 (frame 271, 58×53, variante 272) à
  (900,6). C19 : `92` porte le callback `5f148c` (`UI+12044 = 1` puis
  `6309e4(UI,0)`), association visuelle à confirmer. Le bouton `17`
  (`514f14`, masqué au départ) et `7` (`4cc6d0` → panneau `0x33` nom du
  village) sont aussi dans la barre haute.

## 6. Badge de quêtes (fiche 56)

Cas 56 (`59a65c`) : si la fiche 55 est visible (`+14 = 1`), nombre
décimal `(fin − début) / 8` via `6c7e48` (`642de4 − 1`), police `0x51b`,
alignement 3, intensité 255. Icône = fiche 55 (frame 489, 53×53 à
71,530). Le compteur de quêtes est M (C19 : le lien avec la catégorie
comptée n'est pas prouvé). Les autres fiches 55/56/57 de `P=0` (57 =
clip de la colonne) sont distinctes.

## 7. Tiroirs GOALS et STUFF

- **GOALS** : bouton 52 (frame 20, variante 21, 100×100) ; libellé 58
  (`MessageHUD_Quest`, police `0x51f`, cas 58 → `59b140`), boîte
  (16,606) 88×19 ; cas 58 garde `+14 = 1` sur 52 **ou** 39 ; ajustement
  L−2 si `UI+11e84` vaut 12. Pièces du tiroir : 53/54 (sprite 501) et 55
  (icône badge). Le tiroir gauche (fiches 40…50, x = −248, y de 135 à
  653, pas de 99/112) est **hors écran à gauche** : son ouverture est un
  glissement (curseur `UI+a28`, callback 52 : bascule, sons `sfx_ui_expand`
  / `sfx_ui_retract` sur `4954b4`).
- **STUFF** : bouton 79 (frame 6, 100×100) et sa variante animée 78
  (anim 7, frame −1 ; ressource `/24` entrée 4 = `24_004`) ; libellé 82
  (`MessageHUD_Tools`, cas 82 → `599cb0`, police `0x51f` en 0,7,
  `792cb4` pour réduire, max 1 → 0,9 si `UI+11e84` vaut 6). Callback 79 :
  bascule `UI+a27` (tiroir droit), masqué au départ.
- États fermé/ouvert : `UI+a27` (droite) et `UI+a28` (gauche) basculés
  par 79 et 52 ; `5540c4` gère les badges 80/88 selon l'état. Ordre de
  dessin : voir §9 de [63](63-hud-code.md) (indice croissant de fiche, la
  visibilité et les tirages imbriqués décident).
- Titres : `MessageHUD_Quest` (GOALS) et `MessageHUD_Tools` (STUFF) ;
  fermeture : les mêmes boutons (bascule), sons `sfx_ui_expand` /
  `sfx_ui_retract` (M pour l'attribution exacte).

## 8. Colonne d'actions à droite (élevée sur les données, M sur les callbacks)

Clip fiche 57 : `(849,99) 102×458` logique → `73f004`, restauré à
`(0,0,w_écran,h_écran)` en fin de chaque cas (`5a4c6c`…).

| rang | icône (fiche, frame) | boîte logique | variante appuyée | libellé (fiche) | clé `.LANG` | ouvre (C19) |
|---|---|---|---|---|---|---|
| 1 | 87, fr51 | 850,93 99×91 | fr318 | 90 (860,163 82×19) | `MessageHUD_Tools_Shop` | panneau `0x0d` boutique |
| 2 | 85, fr50 | 850,183 99×88 | fr317 | 86 (858,251 82×19) | `MessageHUD_Tools_Breeding` | panneau `0x13` nurserie |
| 3 | 83, fr49 | 850,271 99×88 | fr316 | 84 (858,338 82×19) | `MessageHUD_Tools_Collection` | panneau `0x1e` collections |
| 4 | 99, fr48 | 850,359 99×88 | fr315 | 100 (858,432 82×19) | `MessageHUD_Tools_Social` | `493de0` (ferme les tiroirs) |
| 5 | 91, fr47 | 850,444 99×88 | fr314 | 98 (858,510 82×19) | `MessageHUD_Tools_Menu` | panneau `0x0c` menu |

- **Ordre** : géométrie des libellés **et** clés lues dans le corps de
  chaque cas : `90 → 499174` (`MessageHUD_Tools_Shop`, `499260`),
  `86 → 4992f8` (`Breeding`, `4993e4`), `84 → 499b2c` (`Collection`,
  `499c18`), `100 → 49b540` (`Social`, `49b64c`), `98 → 49b6e0` (`Menu`,
  `49b7ec`). Élevée.
- **Écart avec C19** : C19 associait `85 → Collection`, `87 → Breeding`,
  `83 → Shop`. La géométrie et les clés donnent `83 ↔ Collection`
  (3e rang), `85 ↔ Breeding` (2e), `87 ↔ Shop` (1er). Les rappels
  (`493fcc`, `4d0708`, `4945ec`) restent valables pour l'ensemble, mais
  leur **appariement à la fiche** doit être tranché à l'écran en cliquant
  chaque icône (voir §10).
- Chaque cas : clip 57, puis si `UI+a27` non nul et fiche 87 visible,
  voie directe sinon voie « par frame » (animation de la fiche 78,
  `78b9a0/78b638/78b65c/78b8e8`), garde `19ac29a` (hauteur < 540 :
  texte sauté), puis `619cb0` (libellé, police `0x51d`/`0x51e`/`0x51f`
  selon `UI+11e84`). États de bouton : `6642c0` → croix de hitbox
  `[a−2, a+w+2] × [b−2, b+h+2]` (bornes incluses), élargie de 10 en X
  pour 83/85/87/91/99 (+52,79) quand `*1982e88 = 0` ; états lus dans
  `6649bc` (1 repos, 3 survol/focus, 4 maintien intérieur, 5/6
  relâchement → délégué `+c0`).

## 9. Éléments cherchés et non trouvés dans `P=0`

- **zoom ±, plein écran, infobulle, pied XP distinct** : aucune fiche
  `P=0` ne porte ces libellés (137 fiches listées) et aucune branche du
  corps `P=0` (table de dispatch `155a888`/`155a974`/`155a9cc` + cas
  directs 97/98/100/113) n'y fait référence. `HudLayout::{zoom_in,
  zoom_out, fullscreen, footer}` actuels sont donc sans source.
- **Sons** : le corps `P=0` ne joue aucun `sfx_*` ; les sons viennent des
  callbacks (`sfx_ui_open` sur `49e3a4` Menu, `493fcc` Collection,
  `4945ec` Shop, `4d0708` Breeding, `4cce64` `+` glands), des tiroirs
  (`sfx_ui_expand`/`sfx_ui_retract` sur `4954b4`/`4cfbf8`) et
  `sfx_ui_denied` (retour bloqué, `49e844`).
- **Fiche 92** (fr46, x = 1309) : 6e icône d'action hors cadre à gauche
  (position logique au-delà de 1024). Rôle exact (bouton caché ou 6e
  entrée de la colonne) **à confirmer**.

## 10. Ressources et cache local

| Id interne | Contenu prouvé | Fichier cache local | Confiance |
|---|---|---|---|
| sprite `4` (T1) | HUD village (frames 1…539) | `~/iav-cache/meta/24_004.bin`, `textures/24_004.png` | élevée (bornes des frames 45/64/47-51/313-318/269/311/539 identiques aux boîtes) |
| ressource `/24` entrée `4` | 5 icônes d'action + variantes appuyées | idem `24_004` | élevée (chaîne `"/24"` en `165c6d1`, `6e1844(...,4)` à `499200`) |
| sprite `201` | 2 pièces de la barre haute (fr 35) | à confirmer | basse |
| sprite `200`, `202` | icônes (portrait ?), fr 36/53/65/85/93/195 | à confirmer | basse |
| sprites `500`, `501`, `903` | pièces du tiroir GOALS / bandeau central | à confirmer | basse |

Textures BSPRITE : `24_004` = 545 modules, 674 frames, 177 animations
(`~/iav-cache/index.json`). Clés `.LANG` (noms seuls, aucun texte
recopié) : `MessageHUD_Name`, `MessageHUD_Quest`, `MessageHUD_Tools`,
`MessageHUD_Tools_Shop`, `MessageHUD_Tools_Breeding`,
`MessageHUD_Tools_Collection`, `MessageHUD_Tools_Social`,
`MessageHUD_Tools_Menu`, `MessageHUD_Tools_Customize` (cette dernière
n'apparaît pas dans `P=0`).

## 11. Écarts avec le client actuel (`ui_hud.rs` / `scene_ui.rs`)

| Élément | Client actuel | Original (fiches `P=0`) |
|---|---|---|
| Repère | `Bounds::percent` sur la fenêtre ; hitboxes posées par `scene_ui::layout(Village)` | repère logique hauteur 640, largeur `W×640/H`, conversion `× H/640` |
| Barre haute | `area([3.0,0.0,88.0,10.2])`, soit 88 % de large | fiche 0 : (7,0) 869×57 logique ; 3 pièces + 2 épingles |
| Nom | `area([8.4,0.9,20.8,6.3])` | fiche 10 : (59,13) 170×28 |
| Niveau | `area([3.8,0.4,4.2,7.0])` | pastille 12 (7,2) 50×48 + texte 16 (17,17) 30×23 |
| VIP | `area([29.8,0.8,13.2,8.5])` | plaque 61/68 (239,0) 245×57 + textes 69/73 |
| Avatar | `area([43.6,0.0,9.1,10.8])` | fiche 95 (médaillon 102×102) — appartenance M |
| Pièces / glands | `area([53.2..])`, `area([70.8..])` | textes 59 (558,18) 122×20 et 60 (745,18) 110×20 |
| Boutons `+` | `area([66.0,0.8,4.7,8.5])`, `area([84.0,0.8,4.7,8.5])` | fiches 6 (680,11) et 11 (854,11) 33×34, frame 45 / variante 312 |
| Menu | `area([93.0,0.8,5.8,8.5])` | fiche 74 (900,6) 58×53, frame 271 / var 272 |
| GOALS | `area([1.6,84.0,10.2,13.2])` | icône 52 (10,536) 100×100 frame 20 + texte 58 (16,606) 88×19 |
| Badge quêtes | `area([8.6,82.1,4.4,6.2])` | icône 55 (71,530) 53×53 + texte 56 (78,542) 41×37 |
| STUFF | `area([88.2,84.0,10.2,13.2])` | icône 79 (850,532) 100×100 + texte 82 (859,599) 80×24, ancré à droite |
| 5 actions | 5 boîtes en pourcentage `92.6 %` / 11→47 % | colonne clip 57 (849,99) 102×458 ; 5 icônes 99×88 à y 93/183/271/359/444 ; libellés 82×19 ; ordre Shop, Breeding, Collection, Social, Menu |
| Barre XP | `xp_bar` en pied (`footer`) ou barre haute | fond 8 (23,10) 208×33, zone 9 (31,9) 200×36 dans la **barre haute** |
| Étiquettes | clés et styles client | clés prouvées §8 ; polices `0x51b` (nom, XP, quêtes), `0x51f` (tiroirs), `0x51d/0x51e/0x51f` (actions selon `UI+11e84`) |
| zoom ±, plein écran, pied | présents | **inexistants** dans `P=0` |
| Sprites | `textures::Skin` (bar, plate, badge, button, currency) | sprite 4 = `24_004` ; 5 icônes = frames 47-51 / 313-318 |

## 12. Inconnues restantes et vérifications à l'écran

1. **Appariement icône ↔ panneau** : cliquer chaque des 5 icônes et
   relever le panneau ouvert (tranche le conflit C19 §8).
2. **Ancrage à droite** : vérifier en changeant de format (16:9 / 4:3)
   que STUFF et la colonne se décalent de `largeur_logique − 960`.
3. **Soldes** : confirmer que la fiche 59 porte les pièces et 60 les
   glands, et quelles clés `.LANG`/format de nombre sont utilisées
   (aucune clé propre relevée dans `P=0`).
4. **Fiche 92** hors cadre et fiche 39 (GOALS animé) : rôle.
5. **Ordre de dessin** exact des pièces de la barre haute (0,5,7,61,68,
   93,94,104,105) : suivre `5e0850` + indices croissants.
6. **Zoom / plein écran / pied** : aucun dans `P=0` ; vérifier s'ils
   viennent d'un autre panneau ou d'une surcouche de jeu avant de les
   garder dans le client.
