# Prompt Codex — l'onglet Menu et tous ses menus

Travaille en français. Lis `AGENTS.md`, `research/79-hud-habitat.md` et
`docs/archive/progress/panneau-ui-1.md` (pistes **non prouvées**, à revérifier :
« Menu / `MessageHUD_Tools_Menu` (i=91, `49e3a4` → `497640(UI, 0x0c)`) »).

## L'objectif

L'**onglet Menu** du HUD (bouton `MessageHUD_Tools_Menu`, fiche **98** de la
colonne d'actions de P0) et **tous ses menus** doivent fonctionner : ouvrir le
panneau correspondant, y naviguer (pages, catégories, boutons), en sortir
proprement, et « Retour » ramène à l'écran précédent.

Dans le client actuel, les cinq boutons de la colonne d'actions existent
(`const ACTIONS` dans `crates/reborn-app/src/loading/hud.rs` : Shop 90,
Breeding 86, Collection 84, Social 100, Menu 98) et leurs textes sont chargés,
mais **les panneaux du menu ne sont pas décodés ni rendus**.

## Ce qu'il faut établir (sources Ghidra)

Dump : `~/tmp/reborn-exports/all.txt` (`python3 tools/cases.py --addr 0x… --show
--lines N`, `python3 tools/resumes.py --query menu`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

1. **Le panneau du menu** : quel identifiant (`0x0c` ? un autre ?) et quelle
   table `19_xxx` porte ses fiches ; sa géométrie (fond, boutons, textes).
2. **Le contenu** : quels boutons (options, aide, langue, réglages, à propos…),
   leurs clés `.LANG`, leurs icônes (fiche, planche, frame).
3. **La navigation** : sous-pages ou sous-panneaux (`0x55`, `0x6d`… ?),
   ouverture/fermeture, bouton retour, empilement dans `UI+0x240`.
4. **Les effets réels** : ce que chaque bouton fait (changer la langue, couper le
   son, quitter, ouvrir la boutique…). Ne branche que ce qui est sourcé — un
   bouton dont l'effet est inconnu reste **affiché mais inactif** et listé en
   `UNKNOWNS`.
5. **Le tiroir / menu de pause** : est-ce le même panneau ou deux ? (le code
   client a un `drawer_open` ; la source dit-elle qu'ils sont liés ?)

## Ce qu'il faut livrer

1. **Une note** (`research/` numéro libre) : panneau, table, fiches, navigation,
   effets, avec adresses.
2. **L'implémentation** : le menu s'ouvre depuis le bouton 98, se dessine selon
   sa table, ses boutons répondent, « Retour »/croix ferme, et les sous-menus
   s'empilent correctement — sans casser le reste de P0 (barre du haut, tiroir,
   colonne d'actions, messages du tutoriel).
3. **Tests déterministes** : ouverture depuis le bouton 98, navigation entre
   pages, fermeture, et non-régression des autres boutons.
4. Vérification par **capture** (écran virtuel ou `REBORN_TEST_CAPTURE`).

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien de validé : démarrage, HUD et barre du haut, P19 et son fond,
  croix de fermeture, réplique de Sid, P24/P8, guidage, P6/P30, adoption,
  éclosion, renommage du village, acteurs, ombres des oiseaux.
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
