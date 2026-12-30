# Relais — `levelup-etoiles-3`

[Sources et décodage](../../research/167-levelup-etoiles-3.md).

Deux questions posées par le lot précédent, deux réponses. **Aucune peinture
ajoutée** : la règle d'or s'applique.

## 1. La couverture : la piste du rognage est réfutée par la source

`FUN_00743f98(w, h)` (ligne 516873) fixe la **hauteur logique** — `0x280 = 640`,
sauf six résolutions où elle vaut `0x300 = 768` (320 × …, 1024 × 768,
2048 × 1536, 2560 × 1800) ou `0x2d0 = 720` (1024 × 720, 1280 × 960) — et en
**déduit la largeur**, `w_log = w × H_log / h`. Le canevas logique couvre donc
tout l'écran : c'est un `fit` par la hauteur, **ni bande, ni rognage**.
`0073f004` (`glScissor`) le confirme : un rectangle logique est projeté par
`DAT_01986954 / DAT_01986960` en X et `DAT_01986958 / DAT_0198695c` en Y,
l'inverse exact, sans décalage d'origine.

Conséquence chiffrée sur un écran 960 × 600 (`research/167` §1.2) : canevas
**1024 × 640**, `UI+0x824 = 1024/960`, fond `30_001` (`783 × 591`, module 0 à
`(-391, -295)`) dans `x 94,9 → 930,1` et **`y 24 → 615`**, soit une marge
verticale de **24 px en haut et 25 px en bas** (92,34 % de la hauteur) — et non
les 4,5 px / 98,5 % qu'annonçait l'hypothèse du rognage. La marge de 18 % ×
7,7 % est donc bien celle de l'image, pas celle du mapping.

Le client fait **déjà** le même mapping (`w = screen[0] × 640 / screen[1]`,
`Viewport::new([w, 640], screen)`) : il n'y a rien à corriger, et passer de
`fit` à `crop` serait l'erreur. Aux six résolutions spéciales le client reste à
`H_log = 640` là où l'original passe à 720 ou 768, mais le résultat en pixels
est identique (tout est linéaire et le diviseur `DAT_019860d0` ne bascule pas
dans ces cas) : `research/155` §1.2 et `research/167` §1.3. **Aucune demande
hors périmètre n'est nécessaire** pour ce point.

## 2. Les étoiles bleues : six recherches négatives de plus

L'émetteur reste introuvable hors table (`research/167` §2) :

- `005e0850` cas `0xb` : aucun `operator_new(0x38)`, aucun `00856494`, aucun
  `0085664c`. Les `/36` du cas servent uniquement à mesurer la largeur du mot
  et des chiffres (`006e1844(mgr, "/36", 4)` puis `0078b830`, huit sites
  `0x5eff98`…`0x5f0464`) ;
- `004d1858` (CONTINUE) : aucune création de lecteur ;
- `004e7784` (non décompilé) : **aucun** `BL` vers `00856494` ni `0085664c`
  dans `0x3e7784..0x3f02f8` (ELF) — la fonction n'est donc pas l'émetteur ;
- aucun des sites qui passent `anim ∈ {9, 10, 11}` à `0085664c` (269 sites
  décodés) n'appartient au chemin `00526f88 → 00497640 → 005e0850 →
  005f4b2c → 005f68d0 → 004d1858 → 00553e64 → 0055e500` ;
- `005540c4` (mise à jour par fiche) ne contient qu'un `0085664c`, anim 0 sur
  `UI+0x1da0` ;
- `19_000` (HUD) n'a que deux fiches animées (39 et 78, `24_004` anims 12 et
  7, animations d'**une seule frame**) : rien qui dépende de `UI+0x8f4 = 2`.

## Changements

`crates/reborn-app/src/loading/level_up.rs` :

- en-tête complété : le paragraphe du canevas logique (`00743f98`) ;
- `logical_canvas(w, h)` : la table des six résolutions spéciales et la
  formule `w_log = w × H_log / h`, avec sa provenance (`#[cfg_attr(not(test),
  allow(dead_code))]`, utilisé par les tests seulement — le câblage réel est
  dans `hud.rs`/`intro.rs`/`village.rs`, hors périmètre, et n'a pas besoin
  d'être touché) ;
- deux tests déterministes :
  - `level_up_logical_canvas_matches_00743f98` ;
  - `level_up_background_margin_on_a_960x600_screen` (canevas 1024 × 640,
    `y 24 → 615`, marges 24 / 25 et 94,9 / 93,9, part 92,34 %, rejet explicite
    de la marge de 4,5 px).

`research/167-levelup-etoiles-3.md` : la note complète.

## Commandes

```bash
cargo test --locked -p reborn-app level_up   # 24 tests, dont 2 nouveaux
./dev check                                   # garde-fous, build, Clippy, Python
```

## UNKNOWNS à ajouter (intégrateur)

> panneau `0xb` : la marge de 18 % × 7,7 % autour du fond `30_001` (783 × 591)
> laisse voir la scène et P0. **Précisé (167)** : la marge est celle du canevas
> logique `fit` par la hauteur (`00743f98` : hauteur 640, largeur
> `w × 640 / h`) et non d'un rognage ; sur un écran 960 × 600 le canevas est
> 1024 × 640 et la marge verticale vaut 24 px en haut et 25 px en bas, soit
> 92,34 % de la hauteur. Aucun voile (`005f68d0` cas `0xb` = `break`), aucune
> autre fiche étirée, aucune seconde frame de `30_001`. Si l'original couvre
> vraiment tout l'écran, le producteur n'est ni dans `19_011`, ni dans la pile
> des panneaux, ni dans le mapping du canevas.

> panneau `0xb` : animation d'étoiles bleues. Candidats mesurés : `24_001`
> anims 7–19 (petites étoiles bleues 8 × 7) et `36_004` anims 9–11 (étoile
> bleue 19 frames, 83 × 77 → 47 × 46). Aucune fiche, aucune écriture de
> `word[7]`, aucun `0085664c`, aucun créateur de lecteur dans tout le chemin du
> panneau (167 §2). Émetteur hors table non identifié.

## Reste ouvert

- Étoiles bleues de `0xb` : six mesures négatives de plus, aucune source.
  Piste non instruite : le sous-système d'effets `+0x118` (`46_000`,
  `research/85`) et ses tables de particules.
- `004e7784` toujours non décompilé (timeout 35 700 octets).
- `table_ratio` (`004bfe7c`) des paquets `24/28/30/36` non extrait (U038).
- Aucune capture de l'original du panneau `0xb` : la marge de 24 px est
  **calculée** depuis la source, pas mesurée.

## Essai propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Ce qu'il doit voir : le panneau de montée de niveau au fond `30_001` centré,
avec le village et le HUD visibles dans la marge — 18 % de la largeur et 7,7 %
de la hauteur —, le mot `LEVEL` et les chiffres, la planche, le bouton
CONTINUE, et les onze étincelles **blanches** qui clignotent en boucle. Ce lot
ne change aucun pixel : il établit que cette marge est bien celle du canevas
`fit` de l'original (`00743f98`), et non un rognage mal reproduit. Les étoiles
bleues restent absentes : la source n'en donne ni fiche ni émetteur.
