# 262 — Acheter un animal : onglets, prix, solde

Réponse au problème **D** de `docs/progress/problemes-2027-01-01.md`
(« il n'est pas possible d'acheter d'animaux, ni de spécial, ni ami »).
ARM64 (`libiceage.so`, base Ghidra `0x100000`, `ELF = Ghidra − 0x100000`),
tables `21_000`, `21_001`, `21_002`, `19_019`.

## 1. Les onglets de P19

`004cff30` construit la liste `UI+0x10b0` : repère `−1`, puis `8`
(Nouveautés) si la liste d'offres n'est pas vide, puis `0`, `1`, `2`,
`10` et `7` ([104](104-boutique.md), [259](259-boutique-libre.md)).
`0049437c` donne l'index visuel de chaque identifiant, donc la clé
`.LANG` (catalogues `22.pak_001.bin`, français) :

| Id | Clé `.LANG` | Texte FR | Filtre `00621a90` |
|---|---|---|---|
| 0 | `Mainstore_category_animals` | Animaux | `006aea64(type 0)` |
| 1 | `Mainstore_category_fun` | Attractions | `006aea64(type 1, sous-type 0)` |
| 2 | `Mainstore_category_decoration` | Décorations | `006aea64(type 2)` |
| 7 | `Mainstore_category_special` | Spécial | `006aea64(type 3)` |
| 8 | `Mainstore_category_new` | Nouveautés | `006aea64(type 0x115c)` fusionné |
| 10 | `Mainstore_category_social` | Amis | `006aea64` sans filtre puis `+0x6c == 3` |

**Aucun des six onglets n'est conditionné par le niveau** : la liste
est construite entière pour tous les profils. Le blocage « on ne peut
même pas aller sur l'onglet Ami » venait du client, qui écartait
l'identifiant `10` dans `Market::section_at` (deux filtres `*id != 10`)
et renvoyait une liste vide pour `section == 10` dans
`reborn_core::shop::market_catalog`.

### Cas 10 (Amis)

`00621a90` cas 10 appelle `006aea64` sans aucun filtre puis conserve
les entrées dont `*(char*)(entrée + 0x6c) == 3` ; pour les autres il
décrémente `UI+0x104` quand `*(byte*)(entrée + 0x63) != 0` (badge de
nouveautés). La branche par défaut (catégories 0, 1, 2) fait
exactement l'inverse : elle écarte `+0x6c == 3`.

`+0x6c` est le drapeau de monnaie de `21_002` (`ShopEntry::flags`). Dans
le cache contrôlé, 18 offres portent `+0x6c == 3` : 5 animaux
(`ani_up2ape`, `ani_up7dilophosaurus_green`, `ani_up9giantmoth_green`,
`ani_up10archaeopteryx_green`, `ani_dlc14pachycephalosaurus`), 3
attractions, 7 décorations et 3 habitats. Toutes ont `category == 0`,
donc aucune n'est verrouillée par le niveau.

Après les conditions de modèle de `006aea64` (`flag143`, `b60`,
`flags_a[2..3]`, bits 1 et 2 de `+138`, liste de mondes contenant 0) et
le plafond `21_000[824]`, l'onglet Amis rend **13 cartes** au niveau 1.

### Cas 7 (Spécial)

`006aea64(…, 3, …)` : type 3, sous-type libre, **sauf 10**
(`006af450` : `if (*(short*)(puVar10 + 0x32) == 10) goto rejet`). Sept
cartes au niveau 1 : Kung Fu Scrat et Movie Theater à 1 000 pièces,
puis les offres de niveau 15 à 30. `2/7 débloqué(s)`.

## 2. Prix et icône de la monnaie

`00502964` lit `offre + 0x6c` :

| `+0x6c` | Format | Icône | Clé ELF |
|---|---|---|---|
| 0 | `\[22]%s` | 22 (pièce) | `0x155fbc6` |
| 1 | `\[29]%s` | 29 (gland) | `0x155fbbe` |
| autre | `\[50]%s` | 50 (cœur) | `0x155fbce` |

Les trois chaînes sont voisines dans `.rodata`. La fonction n'est pas
dans le dump (aucune fonction décompilée entre `0060a084` et
`00608cb8` ne la couvre) : la lecture vient du désassemblage
`llvm-objdump` de `libiceage.so` aux ELF `0x502968` (`ldrb w8,[x8,
#0x6c]`), `0x502978` (format 29), `0x50302c` (format 50). La planche est
`24_000` (id 0) : frames 22, 29 et 50, chacune à un seul module
(`24_000.bin`, 242 frames). Le client ne chargeait que 22 et 29, et
renvoyait `None` dès qu'une offre n'était ni en pièces ni en glands —
d'où l'impossibilité d'ouvrir l'onglet Amis.

## 3. Solde, débit et fonds insuffisants

`004dcfd0` résout l'offre par son nom (`006ad93c`), calcule le prix
ordinaire `00668864` et prend la monnaie dans `offre + 0x6c`
(`uVar18`, sauf `*offre == 2` qui bascule en slot 5 avec `+0x5c`).
`008087d0(profil, monnaie, −prix)` compare le solde du slot à
`−prix` : `solde + (−prix) ≥ 0`, soit `solde ≥ prix`. Refus → son
`sfx_ui_denied` puis un saut par monnaie dans la table `01658fa8`
(dialogues non décodés, voir U071). Succès → `sfx_ui_place_building`,
`008085cc` pour les types non nuls, création d'entité `0049814c`.

Pour le type 0 (animal), `004dcfd0` crée l'entité comme pour un
bâtiment (`0049814c`, position `0073c23c` au centre caméra), puis
appelle `0070bd80` sur elle : `+0x35c = 1`, `+0x318 = 300`, puis
`006ba120`. C'est `0070bdd0` qui fait entrer la famille (`0070be70`,
`0070bef0`, `0070bbf8`) : planche `v12c`, repos `v12e + 2`, arrivée
`v12e + 3`, tirage `00729820`. L'élément `ani_*` est donc l'habitat
que l'on pose, pas l'animal seul ; `00709b84` ne compte que les
occupants (`+0xec`, plafond 4) de l'habitat déjà en place. Le solde
affiché par P19 est lu sur les slots 0, 1 et 3
(fiches 150, 151 et 152 : `005a195c`, `005a19f4`, `005a1c40` →
`00808580(3)`, [98](98-soldes.md)) : la troisième barre de P19 est le
**slot 3**, celui des offres Amis. Elle vaut 0 sur le profil neuf
(`008080c8` met les dix cases à zéro, `0080834c` ne remplit que 0 et
1), donc **toute offre Amis est refusée en fonds insuffisants**.

## 4. Ce que le client fait maintenant

- `reborn_core::shop::market_catalog` gère `section == 10` (drapeau 3)
  et n'ouvre la monnaie 3 que pour cette section ; `animal_unlock_counts`
  prend la section active (le compteur de la fiche 175 suit l'onglet,
  comme `00621a90`).
- `displayed_balance_index` / `can_afford` reproduisent `008087d0` sur
  les trois cases affichées.
- `market.rs` charge l'icône 50, rend l'onglet Amis atteignable
  (`section_at` sans filtre 10) et émet `Release::Animal(Order)` pour
  une carte d'animal non verrouillée de la boutique libre.
- `hud.rs` traite cet ordre comme celui d'une attraction : solde
  vérifié (`008087d0`), aperçu de pose (`004d68c0`, `00531dc4`), puis
  débit à la confirmation (`004dcfd0`, `004dd20c`).

### Bâtiments des onglets Spécial et Amis

`0049814c` crée l'entité à poser selon `00665054(type, sous-type)` :

| Type | Sous-type | Classe | Pose |
|---|---|---|---|
| 1 | 0 | `0070ee54` | priorité 3 (`00721160`) |
| 2 | 1, 4 / 2, 3 / 2, 5 | `00713e80` | `map_priority` |
| 3 | 0 | `007b2bb4` → `0072136c` → `0070ee54` | comme une attraction |
| 3 | 1 | `0072136c` → `0070ee54` | comme une attraction |
| 3 | 3, 4, 6, 7, 9 | `00715628`, `0071c2d8`… | entités d'événement, hors pose |
| 4 | 0 | réutilise `param_1 + 0x378` | aucun objet créé (U071) |

L'ordre de pose suit donc `placeholder` (types 1, 2 et 3 sous-types 0 et
1) et le slot du portefeuille vient de `displayed_balance_index` : un
article Amis (drapeau 3) arme un ordre sur la case 2, refusé tant que le
solde de cœurs est nul.
- `village.rs` : `finish_move` rend le rang de l'objet validé et
  `arrive_family` (0070bdd0) attache la famille de l'habitat acheté
  (effet 2 de `0070bd80`). `Sheet::load` accepte les planches `48_001`
  à `48_014` au facteur 1,33 (`006e2388`, entrées 1 à 14 de /48).

## 5. Limites

- Le dialogue de fonds insuffisants par monnaie (table `01658fa8`) et
  son `sfx_ui_denied` ne sont pas décodés : le refus est muet.
- Les articles de type 3 hors sous-types 0 et 1 (déblocage de mini-jeu,
  packs, projets) et les habitats de type 4 restent sans effet : la
  classe de leur entité n'est pas décodée.
- La famille de l'habitat acheté n'existe que pour les planches dont
  le facteur est sourcé (`48_000` à 1, `48_001`–`48_014` à 1,33) et
  sans animation alternative (`v134` négatif) : les autres espèces
  posent l'habitat sans occupants.
- Aucune sauvegarde : le débit reste en mémoire, comme le reste du
  profil libre.
