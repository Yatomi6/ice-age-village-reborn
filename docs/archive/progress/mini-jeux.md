# M1 — Mini-jeux et Dino World

## Résultat

- Décompilation Ghidra **en lecture seule** d'une copie privée
  (`cp -a /tmp/ghidra_proj /tmp/ghidra_proj_m1`, `analyzeHeadless -readOnly`,
  base d'image `0x100000`, scripts `tools/ghidra/`) ; `/tmp/ghidra_proj` non
  modifié.
- Documentation créée : `research/28-mini-jeux-dino.md` (fonctions, tables,
  écrans, provenance et niveau de confiance pour chaque valeur).
- `research/18-plan-decompilation-1to1.md` : ligne 9 (mini-jeux / Dino World)
  marquée comme documentée.

### Ce qui est établi

- **Table `21_018` décodée** (paliers de déblocage `MainLevel*`, 10 entrées) :
  niveau de déblocage confirmé par `FUN_00526f88` (`entry+0x84`) —
  Kung Fu Scrat **3**, Social 6, Pirate Ship 11, Collect Frenzy 15, Hyrax Tree
  20, Holiday Kits 22, **Dino World 25**, **Sid's Egg Rescue 30**,
  `DINO_WORLD_UNLOCK` 35, personnalisation d'habitat 40.
- **Kung Fu Scrat** : entrée UI `KungFuScratMinigame`
  (`FUN_004deee0`/`FUN_0049cf14`), machine à états `FUN_006a3608` (états 1..8),
  barème par paliers `FUN_006a1f38`, spawns `FUN_006a2104`/`FUN_006a25d0`,
  sons, HUD, écrans de résultat/jackpot, record `IceAgePlayerVO+0x29c`,
  soumission de score `FUN_0050d26c` (classement `0xc`), `TaskKind 26`
  (`FUN_006c6428`), kinds d'événement 52/69 (`FUN_00497640`).
- **Sid's Egg Rescue** : déblocage niveau 30, bâtiment Pirate Ship (niveau 11),
  règles et écrans (swipe, bulles, poissons, récompense en glands, continuity
  tokens), tutoriels `TutorialsUP13_SidDiving_*`.
- **Dino World** : niveaux 25/35 (table + code), accès par la grotte,
  `MessageToDinoWorld` (`FUN_008184a0`), dialogues de Buck, boutique de
  déblocage anticipé + avantage VIP, sauvegardes `IceAgeDinoMap`/`IceAgeDTData`
  (xréfs localisées, format non décodé).
- **Limite identifiée** : tous les chiffres de gameplay (durées, seuils,
  points, prix) viennent d'un **magasin de réglages distant**
  (`FUN_004929b8` → `FUN_0067cd78`, maps `int → float`), absent de l'APK. Les
  ids sont documentés (`0x77+3L`, `0x78+3L`, `0x79+3L`, `0x2d1`, `0x2d2`,
  `0x2e4`, `0x2ea`, `0x2be`, `0x2bf`, `0x2c1`, `0x2c3`, `0x2c4`, `0x2c7`,
  `0x2cb`, `0x2c8`, `0x2bd`, `0x2c0`, `0xa4..0xa7`, `0x2e1`, `0x2c8`).

## Commandes / tests

```bash
cp -a /tmp/ghidra_proj /tmp/ghidra_proj_m1
~/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless /tmp/ghidra_proj_m1 iav \
  -process -readOnly -noanalysis -scriptPath tools/ghidra \
  -postScript FindStr.java "KungFu" "SidDiving" "Minigame"
# puis DecompAt.java / DecompXrefs.java sur les fonctions citées
```

- Analyse des tables `21_018`/`21_019` : script Python ponctuel (hors dépôt).
- `./dev agent check` → voir exécution ci-dessous (documentation seule).

## Limites / points à intégrer

- Aucune valeur chiffrée de barème/récompense/prix n'est dans l'APK (magasin de
  réglages distant) : seule la structure est documentée.
- Boucle de jeu de Sid's Egg Rescue non décompilée (accès, écrans et textes
  seulement).
- Bascule de monde Dino World et format `IceAgeDinoMap`/`IceAgeDTData` non
  décodés.
- Kinds `0x34`/`0x45` (52/69) hors table `21_004` : à confirmer.
- Projet Ghidra de travail volatile (`/tmp/ghidra_proj_m1`).
