# Prompt Codex — déplacer les bâtiments et les décorations du village

Travaille en français. Lis `AGENTS.md`, `docs/progress/ecrans-tutoriel.md` s'il
existe, `research/97-pose-habitat.md` (la pose de l'habitat, décodée),
`research/242-h3-habitat-deplacement.md` (l'investigation H3) et
`research/111-v1-placement.md`, `113-v1-collision.md`.

## L'objectif

Le jeu va jusqu'à la fin du tutoriel. Il manque **le déplacement des bâtiments
et des décorations** dans le village : pouvoir **prendre** un habitat, une
attraction ou une décoration déjà posés et le **déplacer** sur une autre case.

C'est aussi ce que le propriétaire demandait pour le tutoriel (**H3** :
« pouvoir déplacer l'habitat pendant le tutoriel, le mettre où l'on veut »), mais
la demande porte sur **tous les objets déplaçables du village**, pas seulement
l'habitat.

## Ce qui est déjà établi (à vérifier, pas à croire)

- **La pose** (habitat, `research/97`, `142`, `153`) : circuit
  `004d68c0` / `00498d84` → `004da8c4` → `00531dc4` → `0065d4f0`, avec la grille
  (`004bba68` pose les objets de `start.data`, `004c743c` rouvre les parcelles
  `7 × 14`, `0065cf68` occupe/libère un rectangle, masque `0x400`).
- **H3** (`research/242`) : le geste de déplacement est un **panoramique de
  caméra** (`0052ef18` ← `006e4084`) ; **le binaire ne restreint aucune case** ;
  la restriction actuelle est la nôtre (`village.rs` calcule
  `first_habitat_anchor(GRID.cell(CENTER))` une seule fois au chargement).
- Les acteurs du village et leurs cases (`006cc798`, `0065d37c` masque `0x801`).
- Le picking : `hit_animal`, `guide_target_polygon` (`0073c548` / `007399fc`).

## Ce qu'il faut établir (sources Ghidra)

1. **Le geste de déplacement** dans l'original : y a-t-il un mode « prise » (appui
   long ? clic sur l'objet → menu « déplacer » ?), ou un glisser direct ? Cherche
   les états de pose/déplacement (`0073b768`, `0070f130`, `0070bdd0`,
   `004b78b8`, `00531dc4`) et l'écran (bouton « déplacer » dans la fiche de
   l'objet ? panneau `19_xxx` ?).
2. **Les objets déplaçables** : quels types (habitat, attraction, décoration) et
   quels champs du modèle (`21_001`) l'autorisent.
3. **La validation de la case** : empreinte de l'objet, chevauchements, bordures
   de la carte, eau, routes, autres objets, acteurs — le binaire autorise-t-il
   tout, ou quelles cases refuse-t-il ?
4. **L'état du village** après déplacement : occupation de la grille libérée puis
   réoccupée, croix d'annulation, retour de l'objet à sa case d'origine,
   sauvegarde.
5. **Pendant le tutoriel** (H3) : la pose guidée autorise-t-elle le déplacement
   (le pan de caméra change la case proposée) ?

## Ce qu'il faut livrer

1. **Une note** (`research/` numéro libre) : le geste, les objets, la validation
   de case, l'état du village, avec adresses et champs.
2. **L'implémentation** dans le client : prendre un objet posé, le déplacer et
   valider la case, en réutilisant la pose existante
   (`village.rs`, `hud.rs`) — et le cas du déplacement **pendant le tutoriel**
   (H3 : la case proposée suit le panoramique de caméra, la pose est acceptée
   sur la case obtenue).
3. **Tests déterministes** : pose possible sur une autre case que la case
   proposée ; occupation de la grille correcte après déplacement ; refus des
   cases interdites par la source.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`) ; sinon `UNKNOWNS.md`.
- Ne casse rien de validé : démarrage, HUD et barre du haut, P19 et son fond, croix
  de fermeture, réplique de Sid, P24/P8, guidage, P6/P30, adoption, éclosion,
  renommage du village, acteurs (Sid / Manny), ombres des oiseaux.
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
