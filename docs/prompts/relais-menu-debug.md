# Consigne · lot `menu-debug` — un menu de triche/débogage

Travaille en français. Lis `AGENTS.md`, `crates/reborn-app/src/diagnostics.rs`
(le moniteur de frames F3/F4 déjà présent), `crates/reborn-app/src/loading/village_levels.rs`
(l'option `--xp X` déjà présente) et `tools/infra/project.py`.

## L'objectif

Le propriétaire veut un **menu de débogage** qui permette de tester le jeu
rapidement : **donner le nombre de ressources voulu**, **modifier les temps de
production des animaux et des attractions**, **modifier l'XP qu'ils donnent**,
**sauter le tutoriel**, etc.

C'est un **outil de développement**, pas un écran de jeu : il ne doit jamais
apparaître en jeu normal, et il ne doit modifier aucune règle du jeu
elle-même (les multiplicateurs et valeurs saisies restent en session).

## Le principe

- **Caché par défaut** : activé par **une variable d'environnement** (propose un
  nom, par ex. `REBORN_DEBUG_MENU=1`, dans l'esprit des `REBORN_*` existants)
  et/ou par une **touche** (par ex. `F1`), sur le modèle du moniteur F3/F4.
- Un **panneau** compact, lisible (police monospace ou la police du jeu), avec
  des **lignes + / −** ou des champs numériques, affiché par-dessus le jeu,
  qui **ne vole pas les clics** quand il est fermé.
- Chaque réglage est réversible (bouton remise à 0) et **journalisé**.
- Des **tests déterministes** par réglage (le multiplicateur s'applique bien au
  calcul, sans cache).

## Réglages demandés (minimum)

1. **Ressources** : fixer ou ajouter des **pièces**, **glands**, **cœurs**.
2. **Temps de production** : multiplicateur pour **animaux**, **attractions**,
   **décorations** (et éclosion/nurserie), par ex. ×0, ×0,1, ×1, ×10, et
   « avancer l'horloge de N minutes » pour terminer une production.
3. **Gains** : multiplicateur **XP** et **pièces** des récoltes (le `--xp`
   existant peut être repris/complété).
4. **Tutoriel** : **sauter le tutoriel** (aller à la fin) ou aller à une
   **étape** donnée (`Stage`), et rejouer depuis le début.
5. **Niveau** : fixer le niveau / l'XP, déclencher une montée de niveau.

## Autres idées (à faire si c'est simple, source-les)

- **Débloquer tous les objets** : forcer le niveau de déblocage à 1 (boutique
  P19, P13, P30).
- **Ouvrir un panneau directement** : P6, P7, P12, P13, P16, P19, P24, P25,
  P26, P30, P34, P108 (liste des `19_0xx`).
- **Caméra** : saisir les coordonnées / le zoom, aller à un objet ou à un
  habitat.
- **Afficher l'état** : case sous le curseur, coordonnées monde/écran, zoom,
  entité sélectionnée, stage du tutoriel.
- **Overlay de zones cliquables** (hitbox, zones de sélection) — le moniteur
  F4 `bounds` en montre déjà une partie.
- **Journal** : les N derniers événements du jeu (achats, récoltes, quêtes).
- **Capture d'écran** : écrire un PNG dans `/tmp` (déjà faisable par test, ici
  par une touche).
- **Profil** : repartir d'un profil neuf (sans sauvegarde) ou basculer
  `REBORN_SAVE_ON`.
- **Langue** : changer la langue à chaud (déjà fait par P16, à exposer).
- **Éclosion / nurserie** : terminer une éclosion, remplir un nid.
- **Quêtes** : marquer une quête comme terminée.
- **FPS/bench** : reprendre F3/F4 existants sans les casser.

## Ce qu'il faut livrer

- une note (`research/` ou `docs/progress/relais-menu-debug.md`) : touches,
  variable, chaque réglage et la valeur par défaut ;
- l'implémentation du panneau + des multiplicateurs ;
- tests déterministes par réglage ;
- une capture du panneau ouvert (écran virtuel) ;
- mise à jour de `docs/progress/captures-ecran.md` ou du README des variables.

## Règles

- **Aucune valeur inventée** pour le jeu : ces réglages sont des outils, hors
  des tables. Si un réglage touche une règle dont la source manque, note-le
  dans `UNKNOWNS.md` (sans inventer la règle).
- Le menu **ne doit pas apparaître** sans la variable : en jeu normal, rien ne
  change.
- Ne casse rien de validé (tutoriel, HUD, P19, menu, inventaire, déplacement,
  renommage, déblocage…).
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). Aucune autre variable (hors celle du menu de debug).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
