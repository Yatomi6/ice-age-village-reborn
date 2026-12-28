# 80 — Suite du tutoriel Habitat (P0)

Sources ARM64, adresses Ghidra (ELF + 0x100000). Complète [79](79-hud-habitat.md).

## Pas 0 → 1 : bouton STUFF (P0/79)

- `FUN_004954b4(UI, 0, 0)` bascule `UI+0xa27` (`^= 1`), joue
  `sfx_ui_expand` / `sfx_ui_retract` et met à jour les fiches du tiroir. En fin
  de fonction, si `UI+3b8` existe et que `UI+a30 == 0 || UI+ab9 != 0`, elle
  appelle `FUN_006f7164(UI+3b8, 0)`.
- `FUN_006f7164` lit l'entrée courante du gestionnaire (`+0x70`) et compare
  `slot+0x30` (`006faf2c`, table `01673320 = [0,1,2,3,22]` indexée par
  `+0x64 - 1`) à l'argument. Égalité → `FUN_006f7114` → `slot+0x28`
  (`006faf54`). Le compteur est incrémenté avant le `switch`.
- `004954b4` est le callback de la fiche 79 (lié dans `005e0850`, cas 0).
  Le filtre `006fb1b0` (compteur 1) accepte `(P0, 0x4f)` seulement si
  `UI+a27 == 0`. La cible tactile du bouton suit `6642c0` :
  `[a-2,a+w+2] × [b-2,b+h+2]`, élargi de 10 en X pour 79/87 si `*1982e88 == 0`.
  Boîte logique de 79 : `(850,532) 100×100` (research 68 §4).

## Pas 1 : Shop (P0/87)

- Cas 1 de `006faf54` : clé `.LANG` `TutorialsTutorial_1_Habitat_Shop`,
  `FUN_006f6804` sur le gestionnaire, puis `006f6d24(manager, 0, 3,
  X87 - 50, Y87, 0, 0)`.
- `006f6d24` choisit `DAT_01673110[direction]` = `50` (table
  `[49,52,51,50]`), charge `/24` entrée 4 (`24_004`) et lance l'animation 50.
  `004db290(UI, 0, 0x57, 2/3)` donne X/Y de la fiche 87 ; `01658690 = 50.0`
  et `019860d0 = 1.0` en profil standard (≥ 321 px) : origine
  `(X87 - 50, Y87)`.
- Filtre `006fb1b0` (compteur 2) : accepte `(P0, 0x57)` ou `(P0, 0x4f)` si
  `UI+a27 == 0`. Le clic sur 87 appelle `004d0708` → `00494228` : ouverture du
  panneau `0x13` (`FUN_00497640(UI, 0x13, 0, 1)`), `offline_store`, puis
  `FUN_006f7164(UI+3b8, 1)`.
- Cas 2 : `005250d4(UI,1)` pose `+0x11ff5 = 1`, `0049437c(UI,0,1,-1)`,
  `006f6830(UI+3b8, 0)` masque la bulle, `004951e8(UI, "ani_sloth", 1, 1)`.

## Vérification des flèches et de l'enchaînement (29/12)

- La flèche du cas 0 est l'animation 52 de `24_004` : son premier AFrame
  porte `flags = 2` (miroir Y). La flèche du cas 1 est l'animation 50 : son
  premier AFrame porte `flags = 4` (quart de tour horaire). Le rendu
  `Sprite::draw_flags` applique maintenant le masque 4 autour de l'origine
  du sprite (`0078c64c`) en plus des miroirs X/Y ; l'ancien chargement
  refusait `flags & 0x3c` et bloquait donc tout le HUD sur l'écran de logo.
- Les animations 52 et 50 bouclent (`0085664c(..., -1, 0)`). Le temps de la
  flèche est remis à zéro à chaque transition de cas, comme un nouveau
  lecteur créé par `006f6d24`.
- `dialogue_open` est remis à faux quand P55 se ferme ; les relâchements
  suivants sont alors filtrés par `006fb1b0`. Vérifié à l'écran : clic sur
  STUFF → bulle `Shop` + flèche 50 tournée vers Shop ; clic sur Shop →
  bulle, portrait et flèche masqués, `OBJECTIFS`/`MENU` restent.

## Limite U030

Le client implémente pas 0 → pas 1 (sur relâchement de STUFF) et pas 1 → 2
(sur relâchement de Shop) : bulle `Shop`, flèche animation 50 et masquage de
la bulle au cas 2. Il ne dessine ni l'animation du tiroir `004954b4` (fiches
78/79/85/87/83/99/91 et libellés 90/86/84/100/98), ni le panneau `0x13`, ni
les cas 2–4 suivants. Ces éléments restent U030.
