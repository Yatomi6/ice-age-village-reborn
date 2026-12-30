# Consigne · lot `b4-eau-animee-2` — le fond de la boutique n'est toujours pas le bon

Worktree `agent/b4-eau-animee-2`, créé sur `main` = `22b3d8e`. Tranche 1 ouverte.

Travaille en français. Lis `AGENTS.md`, `research/164-b4-eau-animee.md`,
`research/152-b4-fond-zoom-3.md`, `research/147-b4-fond-zoom-2.md`,
`research/140-b4-fond-image.md`, `research/133-b4-fond-boutique.md` et
`docs/progress/relais-b4-eau-animee.md`.

## Le retour du propriétaire (essai du 30 décembre, après `22b3d8e`)

> « fais b4 eau animée, ce n'est toujours pas bon pour le visuel »

Autrement dit : l'animation livrée au lot `b4-eau-animee` (animation 2 de
`/58` entrée 6, 16 images de 99 ms, boucle de 1 584 ms) tourne, mais **le fond
de la boutique à l'écran n'est pas celui de l'original**. Le litige n'est donc
plus le rythme de l'animation ni son image de départ : c'est **la composition
du fond** (ce qui est peint, où, à quelle échelle, en combien de tuiles, et ce
qui reste de ciel).

## Ce que les lots précédents ont posé (à vérifier, pas à croire)

- `SHOP_BACKDROP_SPRITE = 606` (`006e17c8("/58", 6)`), image 32 → 47 ;
- pavage de tuiles de `SHOP_BACKDROP_TILE = [168, 42]` × `SHOP_BACKDROP_METRIC
  = 2`, pas de `(235,2 × 58,8)` au cadrage `SHOP_CENTER = [-159, -370]`
  (`research/152`) ;
- `clear_background` en RVB (41, 173, 255) « jusqu'à `y = 327` » puis l'eau
  en dessous, d'après `0052adb0` / `0052b70c` ;
- P19 (`36_002` frame 0, 924 × 555 à `(14, 57)`) par-dessus ;
- le cadrage pousse les villageois sous l'écran.

**Conséquence visible à corriger en priorité** : dans cet état, l'eau n'est
visible que dans les 14 px de marge gauche/droite et la bande du bas. Si
l'original montre l'eau sur une grande partie de l'écran, alors c'est la
**taille et la position du fond** qui sont fausses, pas l'animation.

## Ce que tu dois établir (puis corriger)

1. **Relire `0052adb0` et `0052b70c` en entier** dans le désassemblé ARM64
   (`~/apks/iav_work/lib/arm64-v8a/libiceage.so`, adresses Ghidra = vaddr ELF +
   `0x100000`) et dans le dump `~/tmp/reborn-exports/all.txt` :
   - la boucle de pavage : point de départ, nombre de tuiles en x et en y,
     pas réel, conditions d'arrêt ;
   - l'échelle appliquée au sprite (le facteur `+0x254` vaut 1,0 pour `/24`,
     **vérifie ce qu'il vaut pour `/58`** : `006e1844` ne traite que `/30`,
     `/36`, `/28` et `006e21f8` que `/46`…`/68 — donc a priori 1,0, ce qui
     contredit `SHOP_BACKDROP_METRIC = 2.` : tranche) ;
   - ce qui est peint **avant** (le `glClear` seul ? une autre image ? un
     dégradé ?) et la couleur exacte de l'effacement (`0073f208` : dit
     (41, 173, 255)) ;
   - la position du rectangle de dessin par rapport au cadrage de P19.
2. **Mesurer sur les captures de l'original** disponibles localement, hors
   dépôt et ignorées par Git : `screenshots/` à la racine du dépôt principal
   (`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`). Repère
   d'abord la ou les captures où P19 est ouvert, puis relève par script
   (masques de couleur, comme au lot 163) : hauteur de la bande d'eau, teinte
   du ciel, période du motif d'eau, échelle du motif par rapport à la tuile
   source (168 × 42), position du panneau P19. Ramène tout au canevas
   960 × 600 (ou 960 × 640, selon ce que tu établis) et note la précision.
   Les captures servent de **mesure** ; elles ne sont jamais copiées dans le
   dépôt ni citées comme un fichier versionné.
3. Corrige la géométrie du fond (et seulement elle) dans
   `crates/reborn-app/src/loading/village.rs`, avec des tests déterministes
   sur des valeurs sourcées ou mesurées.
4. Vérifie que la version en boutique reste couverte : eau animée, ciel,
   P19 par-dessus, aucun villageois visible — et que les autres écrans (P55,
   village, marché) ne changent pas.

## Règles de la maison

On n'invente rien : chaque constante garde sa provenance (adresse Ghidra du
dump, table, asset, ou mesure de capture explicitement étiquetée « mesure,
précision ± n px »). Si un paramètre ne peut pas être établi, pas de valeur
par défaut : entrée `UNKNOWNS` listée dans ton relais.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** fichier `research/165-b4-eau-animee-2.md` (162, 163 et 164
  sont pris) ;
- `docs/progress/relais-b4-eau-animee-2.md`.

**Interdits** : `crates/reborn-app/src/loading.rs`, les autres fichiers de
`crates/reborn-app/src/loading/*.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`. Pour `UNKNOWNS`, liste les
entrées à ajouter dans ton relais : l'intégrateur les intègre.

## Méthode et livrables

1. `cargo test --locked -p reborn-app the_shop` pendant le travail.
2. Tests déterministes de la géométrie retenue (point de départ du pavage,
   pas, échelle, nombre de tuiles, bande de ciel) sur un canevas donné.
3. Note `research/165-b4-eau-animee-2.md` : ce qui était faux, la mesure, la
   correction, ce qui reste ouvert.
4. `docs/progress/relais-b4-eau-animee-2.md` : réponse courte et chiffrée.
5. **`./dev check` seulement à la fin** (doit finir par OK).
6. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine ta réponse par : le **SHA complet** (`git rev-parse HEAD`), le résultat
de `./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à
ajouter, et la commande de lancement recopiée en clair avec ce que le
propriétaire doit voir du fond de la boutique.
