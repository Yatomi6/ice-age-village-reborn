# Relais — `levelup-etoiles-2`

[Sources et décodage](../../research/162-levelup-etoiles-2.md).

## Retour propriétaire traité

> « Le panneau doit normalement **prendre tout l'écran**, et **les étoiles
> bleues d'XP doivent apparaître**. »

### 1. La couverture : la source ne donne rien de plus que le fond

Chaîne relue en entier, dans l'ordre du binaire :

`00526f88` (montée de niveau) → `00497640(UI, 0xb, 0, 1)` (`UI+0x8f4 = 2`,
`UI+0x8f8 = 0`, `UI+0x17a0[0xb] = 1`) → `0055328c` (copie de `19_011`) →
`005e0850` cas `0xb` (init des fiches, frame du mot `LEVEL`, centrage des
chiffres) → chaque image : `004a5bb0` → `0049d4c8` → `005f4b2c` →
`005f68d0` (pile des panneaux : `0`, puis `0xb`) → `0055e500` (fiche par
fiche, `0054313c` pour les images) → `0055e820` pour les textes.

Ce qui est peint, dans l'ordre : fond `30_001` frame 0 étiré, mot `LEVEL` et
chiffres (`36_004`), planche `28_002` frame 183, décor `28_002` frame 85
(bornes nulles → rien), bouton `28_000` frame 27, onze étincelles `24_001`
(fiches 62–72), cases de déblocage (fiches 47–61), textes `MainContinue` et
`MessageLevel_%i`.

Le reste de l'écran n'est couvert par **rien** :

- `005f68d0` range `0xb` dans le groupe `case 2, 5, 6, 7, 0xb, …` qui sort
  sans rectangle (l. 319347–319351) : aucun voile, contrairement à `0x1e`,
  `0x2c`, `0x39`. Les 21 appels à `FUN_00740224` du dump ont été relus : aucun
  ne dépend de `0x0b` ;
- `19_011` : seule la fiche 0 porte `word[28] = 3` (étirement) ; les 73 autres
  sont à `0`. La fiche 14 pointe `28_002` frame 85, vide, et `30_001` n'a
  qu'**une** frame (`783 × 591`, opaque, crème) ;
- la scène du village et P0 restent peintes : le test du cas 0 de `005f68d0`
  énumère les panneaux qui masquent P0 et `0x17a0 + 0xb = 0x17ab` n'y figure
  pas.

Conclusion : **81,56 % × 92,34 %** (constant) est la couverture de la source ;
le client fait exactement cela. Entrée `UNKNOWNS` proposée à l'intégrateur :
« panneau 0xb : la marge de 18 % × 7,7 % autour du fond 30_001 laisse voir la
scène et P0 ; aucun voile, aucune autre fiche étirée, aucune seconde frame ;
si l'original couvre tout l'écran, le producteur est hors de 19_011 et hors
de la pile des panneaux ».

### 2. Les étoiles bleues : inventaire mesuré, aucune source pour `0xb`

Couleurs mesurées dans les PNG du cache (textures ETC1 de l'APK) :

- `24_001` anims 2–6, frames 22/23/24 (79×109, 63×87, 41×57) = **blanc crème**
  (187, 187, 173) — ce sont les onze fiches 62–72 du panneau `0xb` ;
- `24_001` anim 7 (frames 25–32) et anims 12–19 = **bleu** (65, 162, 223) ;
- `36_004` : frames 23/24 (83×77), 42 (65×66), 61 (47×46) = **bleu**
  (114, 191, 245) et **trois animations d'étoile bleue de 19 frames :
  anim 9 (23–41), anim 10 (42–60), anim 11 (61–79)** — nouveau, ces
  animations n'étaient pas inventoriées ;
- le mot `LEVEL` de l'écran `0xb` (`36_004` frame 90, table `0165b840`) est
  **orange** ; celui du panneau `0x65` (frame 94) est bleu.

Porteurs, après balayage des 113 tables `19_*.bin` : `24_001` anims 12–19 →
`19_101` fiches 1–8 (panneau `0x65`) ; anim 9 → `19_094` fiche 2 (`0x5e`) et
`19_106` fiche 93 (`0x6a`) ; anim 7 → personne ; `36_004` anims 9–11 →
personne ; `24_004` anims 7 et 12 → `19_000` fiches 78 et 39 (HUD) mais ce
sont des animations d'une seule frame fixe (6 et 22).

Aucune cascade : `00526f88` n'ouvre que `0xb` ; `0x65` n'est ouvert que par
`00527efc` ← `004e0efc` (bouton VIP, `sfx_ui_gold_vip_cue`) ; `004d1858`
(CONTINUE) ferme `0xb` puis appelle `004e7784`, dont les cibles `BL` scannées
dans `libiceage.so` ne contiennent ni `00497640` ni `004bcc38`.

Entrée `UNKNOWNS` proposée (intégrateur) : « panneau 0xb : animation d'étoiles
bleues — candidats mesurés `24_001` anims 7–19 et `36_004` anims 9–11 ; aucune
fiche, aucune écriture de `word[7]` ; émetteur hors table non identifié ».

## Changements

`crates/reborn-app/src/loading/level_up.rs` : en-tête complété (ordre du
rendu, absence de voile, inventaire des animations) et deux tests :

- `level_up_only_the_background_stretches_with_the_screen` ;
- `level_up_has_no_blue_star_animation_in_its_table`.

**Aucune peinture ajoutée** : la règle d'or s'applique, la source ne donne ni
le rectangle manquant ni la fiche d'étoile.

## Commandes

```bash
cargo test --locked -p reborn-app level_up   # 22 tests, dont 2 nouveaux
./dev check                                   # garde-fous, build, Clippy, Python
```

## Reste ouvert

- Couverture de `0xb` : marge de 18 % × 7,7 % (UNKNOWNS proposé).
- Étoiles bleues de `0xb` : aucune source (UNKNOWNS proposé), piste précise =
  `36_004` anims 9–11 jouées par du code hors fiches.
- `004e7784` non décompilé (timeout 35 700 octets).
- `table_ratio` (`004bfe7c`) des paquets `24/28/30/36` non extrait (U038).
- Lecture de `0165b840` : index d'écran (`0xb` → frame 90) ou de langue
  (recherche 132) — non rouvert ici, hors des deux questions posées.

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Ce qu'il doit voir : le panneau de montée de niveau au fond `30_001` centré,
occupant 81,6 % de la largeur et 92,3 % de la hauteur (parts constantes à
toutes les résolutions), avec le village et le HUD visibles dans la marge, le
mot `LEVEL` et les chiffres, la planche, le bouton CONTINUE, et les onze
étincelles **blanches** qui clignotent en boucle. Aucune étoile bleue : la
table `19_011` n'en porte pas.
