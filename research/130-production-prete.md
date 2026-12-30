# 130 — la pastille « production prête » au-dessus de l'habitat

Écart du propriétaire (essai du 30 décembre) : « Après le temps de production,
il y a normalement **l'icône de pièce au-dessus de l'habitat ou de
l'attraction** qui indique que la production est prête — là elle n'y est pas
dans notre copie. »

Toutes les valeurs viennent du binaire (`libiceage.so` ARM64 privé, dump des
20 233 fonctions, `tools/cases.py`) et de l'archive `24_004` du cache. Aucune
vérification visuelle n'a été faite : le propriétaire juge l'écran.

## 1. Ce qui manquait

Le temps de production de l'habitat est déjà modélisé (`reborn_core::breeding::
production_remaining_ms`, origine posée au placement dans `p6_clock.rs`), mais
la **pastille** que l'objet porte au-dessus de lui n'était jamais dessinée :

| slot | adresse | rôle |
|---|---|---|
| `+0x60` | `0071025c` | corps : projette `0073c1b0` et blitte le sprite `+0x110` |
| `+0x90` | `0070d5fc` | (occupants) |
| `+0x80` | `0070d28c` | **la pastille** `+0x128` levée par le drapeau `+0x2a6` |
| `+0x30` | `0070f230` | entrée de la liste triée : bascule `+0xf1`, `+0x48`, pivot |
| `+0x48` | `709c38` | animations d'animaux |
| `+0xd0` | `0070fa8c` | crée `+0x128` et pose l'animation `0x2e` |
| `+0xd8` | `0070dbb8` | rappel de bascule du drapeau → appelle `0070fd9c` |
| `+0x118` | `0070e2fc` | état de l'habitat (1 → 5) |

Vtables : `01933b30` = habitat arrivé (`00709928`, celui que `00551f60`
parcourt), `01937350` = classe de base (son `+0x80` = `007104e8` retombe sur
`0073c2bc`, la bulle de quête de l'acteur, et son `+0xd8` = `0070fd9c`).
`00551f60` appelle `+0x60` (corps) puis `+0x80` (pastille) de l'objet : la
pastille reste **à la profondeur de l'objet** dans la liste triée, elle n'est
pas dessinée par-dessus la pile.

## 2. Quelle image

`0070fa8c` (création) et `0070fd9c` (mise à jour) lisent tous deux
`006e1844(gestionnaire, "/24", 4)` : **`24_004`** — la même planche que la
bulle de quête (`0071e3bc`), pas `24_000` (la table des icônes de gabarits, dont
`182` est la pièce du rendu de P6).

- état 2 → `0085664c(sprite, 0x2e, 0, 0)` (monde glace, `UI+0x11fe8 = 0`) ;
- état 3 → `0x2f` ; monde dino (`UI+0x11fe8 ≠ 0`) : `0x82` et `0x83` ;
- habitation à 4 occupants avec les drapeaux `UI+0x4c0+0x362/0x363` : l'animation
  vient alors de la table (`007f9c68(...)+0x48`), pas de la constante.

`24_004` animation `0x2e` (46) : une seule aframe (157), image **185** aux
bornes `(−29, −30, 60 × 61)` — deux modules : `221` (bulle, 60 × 61 en
`1766, 612`) et `79` (pièce d'or, 39 × 38 en `3, 859`). L'image est centrée sur
le pivot (pas d'ancrage vers le haut comme la bulle de quête, bornes `−42,
−100`). Échelle `008565e4(1,0)`, alpha `0xff` (le fondu `UI+0xacd` n'est pas
reproduit).

`24_004` est déjà chargée par `village.rs` sous la clé `quest::SHEET_KEY`
(`Sheet::named(cache, "24_004", 1.)`) : le correctif n'ajoute aucun chargement.

## 3. Quelle condition

`0070f1f4` : `1` tant que `0073dba0` (temps restant) rend au moins 1 ms et que
`+0x2c5` est nul, `2` sinon. `0070e2fc` transforme ce couple en état :

1. `+0x358` non nul → cet état (cache) ;
2. `007f85f4` trouve le modèle dans la table de `007f93e4` → `1` ;
3. état 2 et `+0xf0` non nul → `3` ;
4. sinon `4` / `5` / `1` selon les tables `00670618`, `00670738` et le nombre
   d'occupants `+0xec`.

`0070fd9c` :

```c
if (sprite +0x128 == 0) return;
etat = (**(vtable + 0x118))();
if (etat == 3) { anim = 0x2f; }
else if (etat != 2) { *(+0x2a6) = 0; return; }   // production en cours
else { anim = 0x2e; }
0085664c(sprite, anim, 0, 0);
*(+0x2a6) = 1;
```

Donc : **pastille dessinée si et seulement si le temps restant est retombé à
zéro** ; pendant la production `+0x2a6` reste abaissé et `0070d28c` ne blitte
rien (elle teste `+0x2a6` avant de dessiner, et remet le drapeau à zéro quand
l'animation courante du sprite vaut `0x5e` ou `0x41` et est finie).

## 4. Où

`0070d28c` :

```asm
bl 0073c1b0            ; point écran de l'objet (+0x240/+0x244)
adrp/ldr → 0x19ac2e8   ; ancre caméra
ldr  s10, [x8, #0x38]  ; DAT_019ac320 : échelle du monde
ldr  s0,  [UI, #0x11e50] ; zoom
ldr  s1,  [obj, #0x350]
fmul s0, s10, s0 ; fmul s0, s0, s1 ; fadd s1, y, s0
bl 008565dc            ; position du sprite
bl 008565f4(255) ; 0085686c(0) ; 008565e4(1,0)
```

`y_écran = y_projeté + DAT_019ac320 × zoom × [objet+0x350]` (le même terme que
le « +gain » volant `0070ce1c`, où `+0x350` sert aussi de départ vertical).

`[objet+0x350]` est écrit par `0070bdd0`, au début de l'effet d'arrivée : c'est
la **hauteur mesurée de l'étiquette de nom** de l'objet, lue dans la police de
la définition (`006660c8` = police, `00665f6c` = glyphe de l'icône,
`00666220` = glyphe du texte, métriques `0078b8e8` / `0078baac`). Le client ne
dessine pas cette étiquette et ne calcule pas ses métriques : **ce terme
vertical n'est pas reproduit ici** (voir la proposition d'`UNKNOWNS` du fichier
de progression). La pastille est donc posée exactement sur le pivot de
l'habitat, là où `0070d28c` la pose quand le terme est nul.

## 5. Ce que fait le client

`crates/reborn-app/src/loading/village.rs` :

- `BADGE_ANIMATION = 0x2e` et `badge_frame(header, remaining_ms)`, fonction
  pure : `None` tant que `remaining_ms >= 1`, sinon l'image de l'animation
  `0x2e` de `24_004` (185) ;
- `Residents::production_ms` = `modèle.ints[0]` de `21_001`, la même durée que
  la fiche 15 de P6 (`companion.rs`, `timer_duration_ms`) ;
- dans `draw`, après le corps et les occupants de l'habitat (donc dans la liste
  triée, comme le slot `+0x80` après `+0x60`) : si la production est terminée,
  pousse la frame de la pastille au pivot de l'objet, échelle 1,0.

Test : `the_ready_badge_only_exists_when_production_is_over` (à 1 ms de la fin
aucune image, à 0 et en dessous l'image 185).
