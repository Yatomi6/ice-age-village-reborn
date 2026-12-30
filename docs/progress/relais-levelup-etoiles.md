# Relais — `levelup-etoiles`

[Sources et décodage](../../research/155-levelup-etoiles.md).

## Retour propriétaire traité

> « Ce n'est toujours pas bon : **ça couvre vraiment tout l'écran**, et **il
> manque l'animation des étoiles bleues**. »

### 1. La couverture

`FUN_00743f98` : `DAT_0198695c = 640` (768 ou 720 pour cinq résolutions
spéciales) et `DAT_01986960 = w × 640 / h` ; `004c135c` pose
`UI+0x824 = DAT_01986960 / 960`, `UI+0x828 = DAT_0198695c / 640`. Dans
`19_011`, seule la fiche 0 (`word[28] = 3`) est étirée, **sur les deux axes**
(`0054313c` bits 0 et 1). Le résultat est une constante :

- `783 × w / 960` → **81,56 %** de la largeur logique ;
- `591 × 640 / 640` → **92,34 %** de la hauteur.

À toutes les résolutions 16:9, 16:10 et 4:3 (le canevas logique absorbe les
résolutions spéciales). L'ancre de la fiche 0 vaut `480 × w / 960` = centre
exact de l'écran ; les décalages de fmodule suivent l'échelle. La couverture
du client est donc celle de la source ; rien à retirer.

Écart corrigé quand même : `DAT_019860d0`, diviseur appliqué aux deux facteurs
par `0054313c` (`004a62…`), vaut `2,0` quand `max(DAT_01986960,
DAT_0198695c) > 0x7ff` (canevas logique au-delà de 2047, écran > 3,2:1). Le
lot précédent ne l'appliquait pas : sur un tel écran, notre fond était deux
fois trop grand (41 % × 46 % au lieu de 82 % × 92 %). `stretch()` applique
maintenant ce diviseur (0,5 sous 321 px, 2,0 au-delà de 2047).

### 2. L'animation des étoiles bleues

Inventaire complet (balayage de toutes les tables `19_*.bin`) :

- `24_001` (sprite 1) anims **7–19** = couronnes/éclatements de petites
  étoiles bleues 8 × 7 (frames 25–32, 34–43, 45–54, 55–66, 110–128, 129–148) ;
- `36_004` (sprite 604) frames **23, 24 (83 × 77), 42 (65 × 66), 61 (47 × 46)**
  = étoiles bleues **statiques**, hors de toute animation ;
- `19_011` : `word[7]` ne vaut que `-1` ou `2..6` (onze fiches 62–72,
  étincelles blanches) ; `005e0850` cas `0xb` n'écrit jamais `word[7]` ;
- les anims 7–19 ne sont portées que par `19_094` fiche 2 (anim 9,
  panneau `0x5e`), `19_101` fiches 1–8 (anims 12–19, `0x65`) et `19_106`
  fiche 93 (anim 9, `0x6a`) ; aucune table du panneau `0xb` ni de ses
  suites (`00526f88` → `00497640(0xb)`, `004e7784`) ne les cite.

**Aucune source pour des étoiles bleues dans le panneau 0xb** : rien n'est
peint (règle d'or). Proposition d'entrée `UNKNOWNS` pour l'intégrateur :
« panneau 0xb : animation d'étoiles bleues (24_001 anims 7–19 ou 36_004
frames 23/24/42/61) — aucune fiche, aucune écriture `word[7]` ; effet hors
table non identifié ».

## Commandes

```bash
cargo test --locked -p reborn-app level_up   # 20 tests, dont 1 nouveau
./dev check                                   # garde-fous, build, Clippy, Python
```

## Reste ouvert

- Étoiles bleues du panneau 0xb : sans source (UNKNOWNS proposé).
- `table_ratio` (`004bfe7c`) des paquets `24/28/30/36` non extrait (U038).
- Les textes du panneau sans fondu (`0053f500` ne cite pas `UI+0x81c`).

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Ce qu'il doit voir : le panneau de montée de niveau au fond `30_001` occupant
81,6 % de la largeur et 92,3 % de la hauteur de l'écran (parts constantes,
fond centré), les onze étincelles blanches animées, le fondu d'ouverture de
350 ms ; si son canevas logique dépasse 2047 px, le fond est deux fois plus
petit (profil `DAT_019860d0 = 2`). Aucune étoile bleue n'est ajoutée : la
table `19_011` ne porte pas cette animation.
