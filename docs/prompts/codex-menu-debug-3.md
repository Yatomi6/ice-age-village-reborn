# Prompt Codex — refonte visuelle et ergonomique du menu de debug

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-menu-debug.md`
(le panneau actuel : onglets, raccourcis, horloge) et
`crates/reborn-app/src/debug_menu.rs`.

## L'existant

Le panneau `F1` (variable `REBORN_DEBUG_MENU=1` ou `open`) a déjà : cinq onglets
(*Ressources*, *Gains*, *Temps*, *Progression*, *Session*), une ligne d'état
(horloge, gel, vitesse, avances), la saisie au clavier, `1`…`5`, `Tab`,
`Échap`, `Entrée`, des champs numériques, des boutons `−` `+` `0`, `capture`,
`réinitialiser`. Il est peint avec les plaques bleues du jeu (plaque 9-slice
`19_051` + boutons verts) et la police des dialogues.

**Ce qui ne va pas** : l'habillage « jeu » rend le panneau brouillon (tout est
de la même couleur, les libellés, champs et boutons se ressemblent), la
hiérarchie est faible, les réglages actifs ne se voient pas assez, il n'y a
aucune aide à la ligne, pas de navigation clavier de ligne en ligne, pas de
presets, pas d'états `survol` / `appuyé` / `désactivé`, et la ligne d'état est
noyée.

## L'objectif

Une refonte **complète du style** : un panneau **sombre, net, professionnel**,
**très lisible**, **ordonné** (grille alignée, colonnes régulières), avec
**beaucoup de QoL**. C'est un outil de développement : il peut avoir un look
d'outil (pas de plaque de jeu), mais il reste dans la fenêtre du jeu
(1280×720 minimum, et lisible aux autres tailles via l'échelle du
`Viewport`).

## Style et structure demandés

- **Cadre** : panneau sombre semi-opaque (fond, bordure fine, coins arrondis si
  possible sans dépendance nouvelle, ombre légère), largeur fixe ou bornée
  (≤ 900 unités de référence), une **barre de titre** : nom du panneau,
  version/SHA court, croix de fermeture **cliquable**, et à droite les badges
  des réglages actifs (par ex. `gelé`, `×10`, `+1 h`).
- **Onglets** : barre d'onglets avec onglet actif souligné, compteur d'onglet,
  et un **badge** sur l'onglet quand un réglage y est actif.
- **Lignes** : une par réglage, alignées sur une grille (libellé à gauche,
  valeur au centre en chiffres alignés à droite ou centrée, contrôles à droite),
  séparateur discret entre sections, **titres de section**.
- **États clairs** : `survol`, `appuyé`, `focus` (ligne sélectionnée),
  `désactivé` (grisé), `valeur modifiée` (accent, par ex. couleur vive quand
  un réglage s'écarte du défaut).
- **Typographie** : deux tailles (titre / corps), chiffres alignés, unités à
  côté du champ (`pièces`, `glands`, `min`, `×`, `÷`), valeurs bornées
  affichées (`1…10 000`).
- **Aide contextuelle** : une ligne en bas (`footer`) décrit la ligne
  sélectionnée ou survolée (ce que fait le réglage, ses bornes, son défaut),
  et rappelle les touches utiles.
- **Rien qui déborde** : tout texte mesuré avec la police (`line_width`), pas
  de chevauchement, pas de troncature muette ; le panneau tient en 1280×720
  sans défilement (sinon molette).

## QoL demandés

- **Navigation clavier complète** : `↑`/`↓` (ou `Tab`/`Maj+Tab`) déplace la
  ligne sélectionnée, `←`/`→` ajustent la valeur de la ligne (par son pas),
  `Entrée` édite la valeur au clavier, `Échap` annule puis ferme, `1`…`5`
  onglets, `Espace` bascule un booléen (gel), `F1` ferme/ouvre.
- **Molette** : change l'onglet (ou fait défiler si une liste dépasse).
- **Aide-mémoire** : un bouton `?` (ou un panneau) qui affiche le tableau des
  touches et l'effet de chaque réglage.
- **Préréglages** en un clic dans l'onglet *Session* (hors règles du jeu,
  session seulement) : par ex. « Profil jeu libre » (niveau 10, 50 000 pièces,
  1 000 glands), « Temps ×10 », « Tout remettre à zéro ». Chaque préréglage
  n'utilise que les réglages existants.
- **Retour immédiat** : appuyer sur `+`/`−` en continu répète l'action
  (répétition après un délai), l'action est journalisée une seule fois.
- **Copier/coller** : `Ctrl+C` sur une ligne copie libellé + valeur (dans la
  sortie standard, pas de paquet presse-papier).
- **Mémoriser** dans la session : onglet courant, ligne sélectionnée, position
  du panneau si déplaçable (en faire une option) — jamais écrit sur disque.
- **Zéro régression** : les tests existants de `debug_menu.rs` doivent continuer
  à passer ou être adaptés en gardant les mêmes garanties ; le panneau n'existe
  toujours pas sans `REBORN_DEBUG_MENU`, et il ne consomme aucun clic ni aucune
  touche quand il est fermé.

## Ce qu'il faut livrer

- la **mise à jour** de `docs/progress/relais-menu-debug.md` : nouvelle
  structure, touches, états, préréglages, aide ;
- l'**implémentation** (`debug_menu.rs` et le rendu dans `loading.rs`/`main.rs`) ;
- des **tests** : grille sans chevauchement (bornes de chaque ligne/colonne),
  navigation clavier (déplacement de ligne, ajustement, édition), molette,
  booléen d'espace, préréglage appliqué, `rien` hors panneau, valeurs bornées ;
- une **capture** du panneau (écran virtuel) montrant les onglets et l'aide.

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

- **Aucune valeur inventée** : les réglages sont des outils ; une règle du jeu
  manquante va dans `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  menu debug et son horloge).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
