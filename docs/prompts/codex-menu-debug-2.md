# Prompt Codex — menu de debug : ergonomie, horloge, gel et accélération du temps

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-menu-debug.md`,
`docs/infrastructure.md` (variable `REBORN_DEBUG_MENU`) et
`crates/reborn-app/src/debug_menu.rs`.

## L'existant

Le panneau de debug (`F1`, autorisé par `REBORN_DEBUG_MENU=1` ou `open`) est une
liste unique de lignes : pièces / glands / cœurs (soldes visés), XP gagnée ×,
pièces récoltées ×, durée animaux / attractions / décors ÷, « Sauter le tuto »,
niveau (`+1` `-1` `XP plein`), `[capture PNG]`, `[réinitialiser]`. Les réglages
sont en **session** seulement (`crate::debug_menu`, `grants()`, `production_ms`,
`gain_multiplier`…), journalisés, et le panneau n'existe pas sans la variable.

Tout le temps de jeu passe par **`p6_clock::now_ms()`**
(`crates/reborn-app/src/loading/p6_clock.rs`, équivalent de `00825060`),
appelé ~25 fois : `production_remaining`, `tick_nest` / `refresh_eggs`,
`harvest` (RNG), `attraction_production`, `village.rs` (chargement, badges)…

## Ce qu'il faut faire

### 1. Ergonomie

- **Grouper** les réglages en sections ou onglets lisibles (par ex. *Ressources*,
  *Gains*, *Temps*, *Progression*, *Session*) ; tout doit tenir dans **1280×720**
  sans dépasser (défilement ou onglets si besoin), et rester lisible aux autres
  tailles (l'échelle `Viewport::new([w, 640], size)` du jeu).
- **Raccourcis clavier** : `F1` ouvre/ferme (déjà), `Tab`/`1`…`9` pour changer
  d'onglet ou passer d'un champ à l'autre, `Échap` ferme, `Entrée` valide.
- **Valeurs courantes visibles** (le panneau affiche déjà le solde et le niveau)
  et **état des réglages actifs** (par ex. « temps : gelé », « ×10 »).
- Champs numériques : saisie directe au clavier (existant), `−` `+` par pas
  connus, remise à zéro par ligne (`0`), `[réinitialiser]` global (existant).
- Le panneau ne doit **jamais voler un clic** quand il est fermé, ni le clavier
  du jeu quand il est fermé.

### 2. Horloge : avancer, geler, accélérer

Trois réglages de session, appliqués dans **`p6_clock::now_ms()`** (un seul
point d'entrée, donc partout à la fois : productions, œufs, quêtes, badges) :

1. **Avancer l'horloge** : boutons `+1 min`, `+10 min`, `+1 h`, `+24 h` et un
   champ `N` minutes. L'horloge courante (date/heure simulée) est **affichée**
   dans le panneau ; avancer l'horloge ne doit pas décaler les animations
   (elles lisent `get_time()` de macroquad, pas `now_ms`).
2. **Geler / dégeler** : quand c'est gelé, `now_ms()` rend une valeur fixe
   (l'instant du gel + les avances manuelles) ; le **rendu et les entrées
   continuent** de tourner. Les productions, œufs et minuteurs se figent.
3. **Accélérer le temps** : multiplicateur ×1 ×2 ×10 ×60 appliqué à
   l'écoulement de l'horloge de jeu (pas aux animations). Combinable avec le gel
   (gelé = ×0) et avec les « avances ».

**Ne pas casser** : le passage du chargement (`scene.passage`, `PlacementClock`,
le tutoriel), les délais du tutoriel (`step_started`), la sauvegarde, la
génération `harvest` et la capture PNG du panneau. Ces réglages sont **hors
règles du jeu** : rien n'est écrit sur disque, tout est remis à zéro par
`[réinitialiser]`.

## Ce qu'il faut livrer

- la **mise à jour** de `docs/progress/relais-menu-debug.md` (touches, onglets,
  chaque réglage, ce que fait le gel sur le temps de jeu) ;
- l'**implémentation** (ergonomie + horloge), avec `debug_menu.rs` découpé si
  cela clarifie (une table de lignes par onglet par exemple) ;
- des **tests déterministes** : (a) `now_ms()` avec gel + avance rend la valeur
  attendue ; (b) accélérer ×10 fait vieillir une production dix fois plus vite
  et `production_remaining` tombe à zéro en conséquence ; (c) un œuf « prêt »
  après avance ; (d) les onglets et les champs sont cliquables/saisissables et
  ne consomment rien panneau fermé ; (e) `[réinitialiser]` remet gel et
  accélération à zéro ;
- une **capture** du panneau (écran virtuel) montrant l'horloge et les réglages.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=open ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : ces réglages sont des outils ; s'ils touchent une
  règle dont la source manque, note-le dans `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, animaux).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
