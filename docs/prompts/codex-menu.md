# Prompt Codex — l'onglet Menu et tous ses sous-menus, fonctionnels

Travaille en français. Lis `AGENTS.md`, `research/79-hud-habitat.md`,
`research/249-hud-composition.md` et `docs/archive/progress/panneau-ui-1.md`
(piste **non prouvée**, à revérifier : « Menu / `MessageHUD_Tools_Menu`
(i=91, `49e3a4` → `497640(UI, 0x0c)`) »).

## L'objectif

L'**onglet Menu** du HUD (bouton `MessageHUD_Tools_Menu`, fiche **98** de la
colonne d'actions de P0) doit ouvrir **son menu**, et **tous ses sous-menus**
doivent être **fonctionnels** : on y entre, on navigue d'une page à l'autre, on
revient en arrière, on ferme, et chaque bouton fait ce que fait l'original.

Ce n'est pas « dessiner un panneau » : c'est la **chaîne complète** du menu de
l'original (panneau principal + chaque sous-panneau qu'il ouvre + la sortie),
reproduite depuis les sources.

État actuel : dans `crates/reborn-app/src/loading/hud.rs`, les cinq boutons de la
colonne d'actions existent (`const ACTIONS` : Shop 90, Breeding 86, Collection 84,
Social 100, Menu 98) et leurs textes sont chargés, **mais aucun écran de menu
n'est décodé ni rendu** ; seul le tiroir (`drawer_open`) existe.

## Ce qu'il faut établir (sources Ghidra)

Dump : `~/tmp/reborn-exports/all.txt` (`python3 tools/cases.py --addr 0x… --show
--lines N`, `python3 tools/resumes.py --query menu`, `python3 tools/cases.py
--dossier 0x86` pour les chaînes). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

1. **Le panneau du menu** : identifiant exact (`0x0c` ? autre ?), **table
   `19_xxx`** qui porte ses fiches, géométrie (fond, boutons, textes), variantes
   (pause ? village ? même panneau ?).
2. **Le contenu** : chaque bouton — fiche (planche + frame), position, clé
   `.LANG`, état (actif, grisé, verrouillé).
3. **Les sous-menus** : **tous** ceux que le menu ouvre (options, aide/langue,
   réglages, à propos, amis, crédits…). Pour chacun : identifiant, table,
   fiches, contenu, et **le bouton/la condition qui l'ouvre**.
4. **La navigation** : empilement dans `UI+0x240`
   (`00497640` ouvre, `004bcc38` ferme, `005f68d0` → `0055e500` peint,
   `00553e64` → `005540c4` met à jour, `0049d4c8` transition), bouton retour,
   fermeture par croix ou clic hors panneau, ce que « Retour » fait quand on est
   au premier niveau.
5. **Les effets réels** : ce que chaque bouton change (langue, son, mode,
   quitter…). **Un bouton dont l'effet n'est pas sourcé reste affiché mais
   inactif**, et son inconnue va dans `UNKNOWNS.md`. On n'invente pas d'effet.
6. **L'état du jeu** : le menu met-il le jeu en pause (temps figé ? caméra
   figée ? entrées bloquées ?), et que se passe-t-il au retour ?

## Ce qu'il faut livrer

1. **Une note** (`research/` numéro libre) : panneau, tables, sous-menus,
   navigation, effets, pausing — avec les adresses.
2. **L'implémentation** : le menu s'ouvre depuis le bouton 98 ; il se dessine
   selon sa table (données, pas de géométrie en dur) ; **chaque sous-menu
   s'ouvre et se referme** ; « Retour »/croix remonte l'empilement jusqu'à
   l'écran de jeu ; les boutons actifs réagissent, les inactifs sont grisés.
   Sans casser le reste de P0 (barre du haut, tiroir, colonne d'actions,
   messages du tutoriel) ni les écrans validés.
3. **Tests déterministes** : ouverture depuis le bouton 98, entrée et sortie de
   **chaque** sous-menu, retour au village, non-régression des autres boutons.
4. **Vérification par capture** (écran virtuel ou `REBORN_TEST_CAPTURE`) : une
   capture du menu et une de chaque sous-menu, comparées au comportement de
   l'original.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`. Aucun écran « en attendant ».
- Ne casse rien de validé : démarrage, HUD et barre du haut, P19 et son fond,
  croix de fermeture, réplique de Sid, P24/P8, guidage, P6/P30, adoption,
  éclosion, renommage du village, acteurs, ombres des oiseaux, déplacement des
  bâtiments et décorations.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). **Aucune autre variable.**
- Captures **hors dépôt**, invisibles chez le propriétaire :
  ```bash
  eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
  REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
  sleep 10
  import -window root /tmp/shot.png
  bash tools/infra/ecran-virtuel.sh stop
  ```
  (ou rendu hors écran : test ignoré + `REBORN_TEST_CAPTURE`).
- `cargo test --locked -p reborn-app` en cours de route, **`./dev check`** une
  seule fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, et la commande de
  lancement recopiée en clair.
