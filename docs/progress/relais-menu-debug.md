# Lot `menu-debug` — menu de triche/débogage

Outil de **développement**, hors règles du jeu : aucun texte, aucune valeur
n'est prise dans les tables `21_0xx`, dans `.LANG` ou dans une fonction
décompilée. Rien n'est écrit dans la sauvegarde, rien n'est relu au lancement
suivant. Sans la variable d'environnement, le client se comporte exactement
comme avant.

## Activation

| Moyen | Effet |
|---|---|
| `REBORN_DEBUG_MENU=1` | autorise le menu, panneau **fermé** ; `F1` l'ouvre et le ferme |
| `REBORN_DEBUG_MENU=open` | autorise le menu et l'ouvre à la première image ; `F1` garde ensuite la main |
| sans `REBORN_DEBUG_MENU` | aucun panneau, `F1` sans effet, aucun clic ni touche détournés |

Commande d'essai :

```bash
REBORN_DEBUG_MENU=open REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Le panneau s'affiche en surimpression en haut à gauche, dans l'espace de
référence 640 du HUD. **Fermé, il ne vole aucun clic** : `debug_menu::retains`
répond faux hors du panneau, et le relâchement continue vers le jeu ; aucune
touche n'est lue non plus (`layout` rend `None` avant `hotkeys`/`keys`).
Un bouton ne s'applique qu'à l'**appui** (`press`) ; le survol ne change rien.

`REBORN_DEBUG_MENU=open` n'ouvre le panneau qu'à la première image : avant,
il le ré-ouvrait à chaque tour et `F1` semblait ne pas fermer.

## Onglets

Le panneau est découpé en cinq onglets, pour tenir dans 1280×720 sans
défilement :

| Onglet | Lignes |
|---|---|
| **Ressources** | Porte-monnaie : Pièces, Glands, Coeurs (champ du solde visé, `−` `+` `0`) |
| **Gains** | Multiplicateurs : XP gagnée, Pièces récoltées (champ, `−` `+`) |
| **Temps** | Horloge de jeu (Gel, Vitesse, avance, champ minutes) puis Durées de production (animaux, attractions, décors) |
| **Progression** | Niveau (champ, `+1` `-1` `XP plein`), Tutoriel (`Sauter le tuto`) |
| **Session** | Préréglages, capture, réinitialiser, panneau, aide |

Chaque onglet porte son **compteur** (`1/5` … `5/5`, en haut à droite de la
barre d'onglets) et un **badge** (un point bleu) quand l'un de ses réglages est
actif : le propriétaire voit d'un coup d'œil ce qui est modifié.

Sous la barre d'onglets, une **ligne d'état** toujours visible donne l'horloge
de jeu et les réglages actifs, par exemple :

```
Horloge 2027-01-02 16:09 UTC | gelé | x2 | +1 j 1 h
```

La **grille est la même pour tous les onglets** : libellé à gauche, valeur en
champ, puis deux colonnes de boutons à des abscisses fixes (`COL_VALUE`,
`COL_CTRL`). La largeur du panneau va de 560 à 800 unités de référence (900 au
plus) et la hauteur suit l'onglet affiché ; rien n'est calculé à la main, tout
vient de `lay()` (fonction pure, testée sans écran).

### Raccourcis clavier

| Touche | Effet |
|---|---|
| `F1` | ouvre / ferme le panneau |
| `1` … `5` | affiche l'onglet correspondant (dans l'ordre ci-dessus) |
| `Haut` / `Bas` | ligne sélectionnée (`Tab` / `Maj+Tab` font la même chose) |
| `Gauche` / `Droite` | ajuste la valeur de la ligne (pas précédent / suivant) |
| `Entrée` | ouvre la saisie du champ, ou **active** la ligne |
| `Espace` | bascule un réglage à deux états (`Gel`) |
| `Échap` | annule la saisie en cours ; sinon **ferme le panneau** |
| `?` | ouvre / ferme l'aide-mémoire |
| `Ctrl+C` | copie `libellé : valeur` de la ligne sélectionnée sur la sortie d'erreurs |
| `Retour arrière` | efface le dernier chiffre du champ |
| `/` | ouvre le **filtre** des lignes de l'onglet (voir plus bas) |
| `Maj+/` (soit `?`) | ouvre / ferme l'aide-mémoire |
| molette | onglet précédent / suivant (jamais la caméra du village) |

`Échap` est traité par le panneau **avant** le client : une ligne de `main.rs`
(`!debug_menu::took_escape()`) empêche la fermeture de l'application quand le
panneau a consommé la touche. Panneau fermé, `Échap` quitte comme avant.

Les touches `1`…`5` et `Tab` sont lues par `is_key_pressed`, sans vider la file
de caractères : elles ne prennent rien au jeu quand aucun champ n'est ouvert.

La **ligne sélectionnée** est peinte d'un fond bleuté et d'un liseré à gauche :
c'est elle que `Haut`/`Bas`, `Entrée` et `Ctrl+C` visent. La sélection est
gardée par onglet (`State::selected[5]`).

### Préréglages, aide, déplacement

- **Préréglages de session** (onglet *Session*) : `Profil jeu libre`
  (niveau 10, 50 000 pièces, 1 000 glands, par les mêmes réglages que les
  onglets), `Temps x10`, `Tout remettre à zéro`. Aucun n'écrit de valeur qui
  ne soit un réglage de ce panneau.
- **Aide-mémoire** (`?` en haut à droite, ou la ligne *Aide*, ou la touche `?`) :
  un panneau opaque par-dessus, liste des touches puis l'effet de chaque
  réglage affiché (`RowSpec::effect`, une ligne par réglage). Fermé par
  `?`/`Échap`/clic sur la croix.
- **Déplacer** : la barre de titre se **glisse** à la souris (le panneau suit
  le pointeur, borné à l'écran) ; un **double-clic** sur la barre (400 ms) le
  recentre comme le fait `Recentrer` ; la ligne *Panneau* donne la position en
  unités de référence et `Recentrer` la remet à (16, 74).
- **Filtrer** (`/`) : les lignes de l'onglet affiché sont filtrées par leur
  libellé, sans tenir compte de la casse ni des accents ; les intertitres qui
  ne gardent aucune ligne disparaissent. Le champ du filtre s'affiche dans la
  bande d'état, `Entrée` referme la saisie (le filtre reste), `Échap` retire
  le filtre avant de fermer le panneau. Un clic sur le champ le rouvre.
- **Boutons tenus** : un appui maintenu sur `+`/`−` répète l'action après
  420 ms, puis toutes les 60 ms. Seul l'appui est journalisé (`apply`), la
  répétition passe par `apply_quiet` : une seule ligne par clic dans le journal.
- **États** : survol, appui, actif (badge, onglet) et désactivé (bouton gris,
  aucun effet : `0` quand le solde est déjà à zéro, `Recentrer` quand le
  panneau est à sa place, `réinitialiser` quand rien n'est réglé).

## Saisie au clavier

Chaque ligne réglable porte un **champ** (la plaque verte à gauche des
boutons) qui affiche la valeur courante :

1. clic sur le champ : la saisie s'ouvre, le champ s'éclaire ;
2. chiffres au clavier (le premier remplace la valeur affichée), `Retour
   arrière` efface ;
3. `Entrée` valide, `Échap` annule, `Tab` valide et passe au champ suivant.

Aucune touche n'est lue quand aucun champ n'est ouvert : la file de caractères
reste au jeu. Ce que la validation déclenche (`debug_menu::parse`) :

| Champ | Valeur saisie | Effet |
|---|---|---|
| Pièces / Glands / Cœurs | solde voulu | la différence est ajoutée au porte-monnaie (`Effect::Grant`) |
| XP gagnée / Pièces récoltées | multiplicateur | posé tel quel, borné à 1…10 000 (0 serait absurde) |
| Durée animaux / attractions / décors | diviseur | posé tel quel, borné à 1…10 000 |
| Avance (minutes) | minutes | l'horloge de jeu avance d'autant, borné à 0…525 600 min (un an) |
| Niveau | niveau voulu | `Command::SetLevel`, borné à 1…99, posé directement comme `LevelDown` |

`SetLevel` ne passe pas par `gain_xp` : au-delà d'un palier sans récompense
dans la table, la montée s'arrête. Le bouton `+1`, lui, garde le vrai chemin
`00526f88`.

## Réglages

Chaque réglage est relu **au moment du calcul**, sans cache, et journalisé sur
la sortie d'erreurs (`Menu debug : …`).

| Ligne | Boutons | Défaut | Appliqué dans |
|---|---|---|---|
| Pièces / Glands / Cœurs | champ, `−` `+` `0` (±1 000 / ±10 / ±1) | 0 | `Habitat::wallet` (`hud.rs`) : ajoutés au porte-monnaie, sous le plafond `WALLET_MAX` pour les pièces |
| XP gagnée | champ, `−` `+` (x1 x2 x5 x10 x100) | x1 | `Habitat::gain_xp` (`village_levels.rs`), après le facteur `--xp` |
| Pièces récoltées | champ, `−` `+` (x1 x2 x5 x10 x100) | x1 | `Habitat::harvest` (`hud.rs`), branche `Collect`/`Attraction` |
| Durée animaux / attractions / décors | champ, `−` `+` (/1 /2 /10 /100) | /1 | `Projection::production_remaining` (`movement.rs`) : divise `production_ms` selon `type_` (`0` habitat, `1` attraction, `2`/`3` décor) |
| Gel | `Geler` / `Dégeler` | en marche | `debug_menu::clock`, donc `p6_clock::now_ms` (voir ci-dessous) |
| Vitesse | `x1` `x2` `x10` `x60` | x1 | `debug_menu::clock` |
| Avance | `+1 min` `+10 min` `+1 h` `+24 h` et le champ « Avance (minutes) » | 0 | `debug_menu::clock` |
| Tutoriel | `Sauter le tuto` | — | `Habitat::debug_play_tutorial` : rejoue toutes les étapes (voir ci-dessous) ; sans effet si la famille est déjà installée |
| Niveau | champ, `+1` `-1` `XP plein` | — | `Habitat::debug_command` : `game.level`/`game.xp` ; `+1` passe par le vrai chemin `gain_xp` (`00526f88`) |
| `[ capture PNG ]` | — | — | `get_screen_data().export_png` dans `/tmp/reborn-debug-<n>.png` |
| `[ réinitialiser ]` | — | — | remet tous les réglages de session à zéro, **horloge comprise** ; le panneau reste ouvert et l'onglet affiché ne change pas |
| Préréglages | `Appliquer` sur `Profil jeu libre`, `Temps x10`, `Tout remettre à zéro` | — | compose les réglages ci-dessus (aucune autre écriture) |
| Panneau | position en clair, `Recentrer` | (16, 74) | déplace le panneau dans l'espace de référence ; `Recentrer` rend faux quand il y est déjà |
| Aide | `?` | — | ouvre l'aide-mémoire (touches + effet d'une ligne par réglage) |

Deux garde-fous : une durée de production non nulle reste non nulle après
division (le minuteur existe encore), et une durée nulle reste nulle (l'objet
ne produit toujours pas).

## Horloge de jeu : gel, avance, accélération

Tout le temps de jeu passe par **`p6_clock::now_ms()`** (équivalent de
`00825060`), appelé ~25 fois : `production_remaining`, `tick_nest` /
`refresh_eggs`, `harvest` (graine du RNG), `attraction_production`,
`village.rs` (chargement, badges), `companion.rs` (minuteurs de panneau).
Ce point d'entrée unique appelle maintenant `debug_menu::clock()` : un seul
réglage suffit donc à geler ou accélérer productions, œufs, quêtes et badges
ensemble. Sans réglage, `clock()` rend l'heure murale telle quelle.

Modèle (pur, sans fenêtre) :

```
instant de jeu = ancre_virtuelle + (instant réel − ancre_réelle) × vitesse
gelé           → instant du gel, que les avances déplacent
```

- **Geler** : pose l'instant courant comme valeur fixe (`State::frozen`). Le
  rendu et les entrées continuent — les animations lisent `get_time()` de
  macroquad, pas `now_ms` — mais tout minuteur de jeu s'arrête : les
  productions ne vieillissent plus, les œufs restent à leur état, les badges
  restent figés.
- **Dégeler** : ré-ancre sur l'instant atteint ; l'horloge repart au rythme
  courant sans saut.
- **Avancer** : décale immédiatement l'instant de jeu de la durée demandée
  (boutons ou champ en minutes), gelé ou non ; l'horloge ne recule jamais.
- **Vitesse** : ×1 (temps réel), ×2, ×10, ×60. Changer de vitesse ré-ancre
  sur l'instant courant : rien n'est perdu ni sauté.
- Les trois se combinent : gelé + avance = horloge figée sur une date choisie ;
  ×10 + avance = saut puis écoulement accéléré.
- `[ réinitialiser ]` remet gel, vitesse et avances à zéro : l'horloge revient
  au temps réel.

Ne sont **pas** touchés (ils lisent `get_time()`) : le passage du chargement
(`scene.passage`, `PlacementClock`), les délais du tutoriel (`step_started`),
la sauvegarde et la capture PNG. `p6_clock::note_placement_start` lit toujours
`now_ms()` : gelé, l'origine du placement est la valeur gelée, ce qui reste
cohérent puisque le minuteur lit la même horloge.

## Habillage — direction artistique (lot 4)

Aucun asset du jeu n'est utilisé : le panneau est **dessiné** (rectangles
arrondis, ombres, liserés) par `debug_paint`, dans l'espace de référence du
HUD. Les textes sortent de `debug_menu::texts(layout)` (fonction pure, testée)
et sont peints dans une **police monospace système** — aucun fichier de police
n'est dans le dépôt.

### Palette (`debug_menu::palette`)

| Rôle | Couleur |
|---|---|
| fond du panneau | `#0E1116` à 92 % (`BG`, `BG_SOLID` pour la fenêtre d'aide) |
| surface (bande d'état, pied, onglets) | `#161B22` |
| surface surélevée / survol | `#1C2430` |
| séparateur | `#232B36` |
| texte principal | `#E6EDF3` |
| texte secondaire | `#8B98A9` |
| accent (onglet affiché, focus, liseré) | `#4C8DFF` |
| valeur modifiée | `#D29922` |
| succès (avance d'horloge) | `#3FB950` |
| erreur / désactivé | `#F85149` / `#5B6675` |
| creux d'un champ / son bord | `#0B0E13` / `#2B3644` |
| contour intérieur | 1 px blanc à 6 % (`INNER`) |

Un test mesure les contrastes WCAG : `TEXT`, `TEXT_DIM`, `ACCENT`, `CHANGED`,
`OK` et `ERROR` dépassent **4,5:1** sur le fond comme sur une surface (6,4:1
pour le texte secondaire, 5,9:1 pour l'accent). `MUTED` (`#5B6675`, 3,2:1)
est réservé aux contrôles **désactivés**, comme le veut la palette.

### Formes, espacement, typographie

- coins arrondis : rayon **10** pour le panneau et la fenêtre d'aide, **8**
  pour les blocs intérieurs (bande d'état, pied, onglets, lignes) ;
- **ombre douce en deux passes** (deux rectangles noirs translucides décalés
  vers le bas), **contour intérieur** d'un pixel, aucune bordure extérieure
  grasse ;
- séparateurs d'un pixel `#232B36` ; les coins des contours sont des arcs
  (`rounded_outline`, `draw_arc`) ;
- grille de 4 : padding intérieur **16**, gouttière **12**, hauteur de ligne
  **32**, bouton **22**, intertitre **24**, bande d'état **28** ;
- trois niveaux typographiques nets : titre **19**, intertitre de section
  **11** en capitales, corps **13,5** (unités de référence) — un test vérifie
  l'ordre des trois niveaux et l'appartenance à la grille.

### Contrôles

| Élément | Dessin |
|---|---|
| Barre de titre | pas de bandeau : liseré d'accent de 3 px devant le nom, filet de séparation sous la barre, `?` et `x` en **boutons icône ronds** (fond transparent, pastille `#1C2430` au survol) |
| Badges des réglages actifs | pastilles en accent très sombre (18 %), `+N` pour celles qui ne tiennent pas |
| Onglets | **barre segmentée** (fond de surface) ; l'onglet affiché est une pilule d'accent à 20 % **soulignée** de 2 px ; survol éclairci ; pastille d'accent si l'onglet porte un réglage ; compteur `n/5` à droite |
| Bande d'état | bande de surface avec l'horloge, le champ de filtre et des **pastilles colorées** : gel **bleu** (`ACCENT`), vitesse **orange** (`CHANGED`), avance **vert** (`OK`) |
| Sections | filet au-dessus, titre **en capitales** (`SIZE_SECTION`), sans trait d'accent |
| Lignes | filet de séparation ; sélection = surface surélevée arrondie + liseré d'accent de 3 px à gauche ; survol = surface |
| Champs | **pilule** (fond `#0B0E13`, bord 1 px `#2B3644`), valeur alignée à droite, unité à côté en texte secondaire, bord orange si la valeur s'écarte du défaut, bord accent + **liseré de focus de 2 px** et **curseur qui clignote** (500 ms / 500 ms) pendant la saisie |
| Boutons | un libellé d'un seul caractère (`+`, `-`, `0`, `?`, `x`) est un **bouton icône rond de 22** à fond transparent, éclairci au survol, accent à l'appui ; les autres sont des pilules de surface, accent quand l'option est retenue, grisées quand elles sont inactives |
| Pied | encadré de surface arrondi avec une **puce** d'accent, l'aide de la ligne survolée ou sélectionnée, puis les raccourcis en **capsules de touches** (`Haut` `Bas` `Gauche` `Droite` `Entrée` `Échap` `/` `?` `Ctrl+C`) mêlées à leurs mots ; une touche ne se sépare jamais de son mot |
| Aide-mémoire | fenêtre **opaque** posée par-dessus (même cadre, bandeau de titre, liseré, croix ronde) : peinte entre les deux couches de textes, elle prend seule les clics |

### Micro-animations

- **Fondu de 80 ms** à l'ouverture et à la fermeture (`FADE_MS`) : l'opacité
  courante (`Layout::alpha`) multiplie toutes les couleurs ; pendant le fondu
  de fermeture, le panneau s'efface **sans garder aucun clic** ;
- **survol lissé** sur 90 ms (`Layout::hover_mix`) : la couleur d'un bouton,
  d'un onglet ou de la croix passe du repos au survol au lieu de sauter ;
- **curseur de saisie clignotant** dans le champ en cours.

### QoL

- **Déplacer** le panneau par sa barre de titre ; un **double-clic** sur la
  barre le recentre (`DOUBLE_CLICK_MS` = 400 ms), comme la ligne *Panneau* ;
  la position reste en session ;
- **filtre** (`/`) : les lignes de l'onglet affiché sont filtrées par leur
  libellé, sans tenir compte de la casse ni des accents (`duree` trouve
  `Durée animaux`) ; le champ du filtre s'affiche dans la bande d'état,
  `Entrée` referme la saisie, `Échap` retire le filtre avant de fermer le
  panneau ; l'`?` de l'aide est sur `Maj+/` ;
- **pied contextuel** : puce + aide de la ligne survolée ou sélectionnée ;
- **bandeau d'état** compact et pastilles de couleur.

### Texte et police

- La **police monospace système** est cherchée dans une petite liste de
  chemins (`DEBUG_FONTS` : DejaVu Sans Mono, Liberation Mono, Noto Sans Mono,
  Adwaita Mono), chargée par `macroquad::text::load_ttf_font_from_bytes` **si
  et seulement si** `REBORN_DEBUG_MENU` est posé. Aucune police dans le dépôt.
- Sans elle, le panneau **retombe sur la police des dialogues** (`1_000`,
  tracée par `reborn_render`) : mêmes textes, mêmes rectangles, seule la
  police change (`BODY` = 0,8 et `TITLE_SCALE` gardent l'échelle du repli).
- Les largeurs sont mesurées avec la police réellement utilisée (closure
  `measure`) et majorées de `LABEL_FIT` (12 %). La ligne de base de chaque
  texte est posée à partir de `Metrics` (hauteur de ligne et montée **à la
  taille du corps**, plus `title_scale` / `section_scale`).
- **Textes sans glyphe absent** : un test relit tous les textes peints
  (`texts`), les capsules, l'aide contextuelle et les effets, et refuse un
  caractère hors police de jeu (ASCII, accents, `…`). Les textes du panneau
  restent donc dans cet alphabet : `x10`, `/10`, `oeufs`, `|`, et les capsules
  portent des mots (`Haut`, `Échap`) plutôt que des flèches.
- Aucun repli silencieux : si la police du jeu manque, `layout` rend `None`
  et le panneau ne s'affiche pas (pas de rectangle nu présenté comme le
  panneau).
- Les plaques du jeu (`19_051`) ont été retirées de ce panneau : la refonte
  n'en dépend plus, et `Sprite::plate` (`loading/intro.rs`) a été supprimée
  avec elles (plus aucun appelant).

## Fichiers

- `crates/reborn-app/src/debug_menu.rs` — état de session (`thread_local`),
  horloge de jeu (`clock`, `game_time`, `freeze_at`, `set_speed_at`,
  `advance_at`), mise en page pure (`Tab`, `Layout`, `Row`, `Button`),
  **palette** (`palette::*`), **textes peints** (`texts`, `TextRun`, `Tint`,
  `Level`, `TextAlign`), filtre (`query`, `filtered`, `normalize`), fondu et
  survol (`FADE_MS`, `hover_mix`, `alpha`), journal, tests.
- `crates/reborn-app/src/loading/p6_clock.rs` — `now_ms()` passe par
  `debug_menu::clock()`.
- `crates/reborn-app/src/loading.rs` — `LoadingScreen::debug_menu` (choix de la
  police, mesure, `debug_metrics`) et `debug_paint` (le dessin : cadre, barre de
  titre, onglets segmentés, bande d'état à pastilles, sections, lignes, champs
  en pilule, boutons icône, pied et aide), appui, glissement, molette,
  commandes ; appelée par `main.rs` avant `release_at`. Primitives ajoutées :
  `rounded_fill`, `rounded_top`, `rounded_gradient`, `rounded_outline` (côtés
  droits + `draw_arc`), `lerp_color`, `rgba` ; `debug_font()` charge la police
  monospace système, `debug_sizes` / `level_size` donnent les trois tailles. Elle garde aussi la molette du village
  (`!debug_menu::retains(p)`) pour que le panneau ne fasse pas zoomer la scène.
- `crates/reborn-app/src/main.rs` — une ligne : `Échap` ne quitte pas quand le
  panneau l'a consommé (`debug_menu::took_escape`).
- `crates/reborn-app/src/loading/hud.rs` — `debug_view`, `debug_command`,
  `stage_label`, addition des ressources dans `wallet`, multiplicateur des
  pièces dans `harvest`.
- `crates/reborn-app/src/loading/village_levels.rs` — multiplicateur d'XP dans
  `gain_xp`.
- `crates/reborn-app/src/loading/movement.rs` — `production_kind` et division
  de la durée dans `production_remaining`.
- `crates/reborn-app/examples/check_loading_font.rs` — déclare `debug_menu`
  (l'exemple compile `loading.rs` seul).
- `tools/check.sh` — `debug_menu.rs` entre dans la liste `rustfmt`.

## « Sauter le tuto » rejoue les étapes, il ne pose pas un libellé

Poser seulement `Stage::Exhausted` laissait le village sans famille, sans
habitat peuplé, sans niveau 2 : les étapes du tutoriel installent l'état qui
sert ensuite. `Habitat::debug_play_tutorial` (dans `hud.rs`) rejoue donc la
chaîne avec les fonctions du jeu, à une horloge synthétique et sans clic :

1. `FirstFamily` du profil neuf (`21_002`, `ani_sloth`) : `choose`,
   `confirm`, `update` jusqu'à `Stage::Animal`, `select_habitat`, `confirm`,
   `update` jusqu'à `Stage::Exhausted` (`006f9fc8`) ;
2. pose de l'habitat : le candidat du chargement (case (4, 7), `004c51dc`)
   arrive par `begin_arrival` (`0070bdd0`), l'empreinte occupe la grille ;
3. la quête de nurserie est acceptée avant l'adoption (`006c89b0`), puis
   `adopt_at_price` (prix P6, `008087d0`), `tick_nest` jusqu'à `GUIDE6_READY`,
   pose de l'œuf (`place_first_egg`), éclosion par `Hatch::advance` ;
4. `advance_arrival` : événement 10 puis 11 de `Breeding1`, **trois
   paresseux** (`members == 3`), récompense P9 (`breeding_reward`) et son XP ;
5. les répliques des soldes (`currency_hint_next`) vident `guide6` et posent
   `tutorial_over` ; le panneau du nom (`19_051`) s'ouvre comme à la fin du
   tutoriel, puis `004aca24` accorde l'XP de sortie : **niveau 2** et
   panneau `0xb` (montée de niveau).

Résultat mesuré sur le cache d'essai : niveau 2, 3 255 pièces, 22 glands,
`Paresseux` avec 3 pattes remplies dans P6, `Breeding1` terminée.

Après le saut, **rien n'attend le joueur** : le panneau 0xb (montée de niveau)
est refermé comme si « Continuer » avait été pressé (`004bcc38` → `004d1858`),
la file du second dialogue du niveau 2 (sept répliques) est déroulée jusqu'à
`Done`, la réplique de Sid « clique sur la bulle » est marquée lue, la file du
premier dialogue (P55) est refermée et le panneau du nom (`19_051`) est validé
avec le nom par défaut. On arrive directement dans le village, niveau 2,
habitat aux **trois paresseux**.

Le bouton ne rejoue rien si la famille est déjà installée (il rend faux et
journalise). Revenir au tutoriel demanderait un profil neuf : relancer le
client sans `REBORN_SAVE_ON`.

## Tests

```bash
cargo test --locked -p reborn-app                      # 282 tests, dont 32 du panneau
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  cargo test --locked -p reborn-app debug_grant_reaches_the_wallet -- --ignored --nocapture
```

- `debug_menu::tests` : état par défaut sans effet, ajouts par ressource,
  multiplicateurs de gains relus à chaque calcul, diviseurs par catégorie,
  durée courte jamais nulle, pas des boutons, remise à zéro, panneau fermé qui
  laisse passer les clics, appui seul qui applique.
- `debug_menu::tests` (**horloge**) : `frozen_clock_returns_the_frozen_instant_plus_advances`
  (gel + avance + dégel sans saut), `accelerated_clock_runs_ten_times_faster`
  (×10 puis retour à ×1 sans saut), `an_advance_shifts_the_clock_and_keeps_running`,
  `reset_clears_freeze_speed_and_advances`, `the_clock_state_reads_as_a_date_and_a_setting`
  (date UTC et état affichés).
- `debug_menu::tests` (**refonte du panneau, lot 3**) :
  `the_grid_never_overlaps` (aucun chevauchement entre lignes, champs, boutons
  et pied, sur tous les onglets), `the_title_bar_counts_the_badges_that_do_not_fit`
  (11 badges actifs → un `+N`, aucun débordement, aucun badge sur la version ou
  sur `?`), `the_help_button_lists_the_keys_and_the_settings` (aide ouverte,
  une ligne par touche puis une par réglage, tout dans le panneau),
  `the_keyboard_walks_rows_and_adjusts_values` (`Tab`/`Maj+Tab`, `Haut`/`Bas`,
  `Gauche`/`Droite`, `Entrée`, `Espace`), `a_field_starts_from_the_current_value_and_keeps_digits`
  et `a_typed_value_sets_the_exact_setting` (saisie chiffrée, bornes),
  `the_presets_use_the_existing_settings_only` (les trois préréglages ne
  touchent que des réglages du panneau), `reset_keeps_the_panel_state`
  (onglet, sélection, aide et position conservés),
  `the_wheel_changes_the_tab`, `a_held_button_repeats_its_action`,
  `copying_a_row_writes_its_label_and_value`, `the_footer_describes_the_selected_row`,
  `units_and_bounds_are_written_next_to_the_fields`,
  `every_panel_text_uses_the_font_glyphs`,
  `the_tab_under_the_pointer_is_marked_hovered` (survol de l'onglet, fenêtre
  d'aide avec bandeau de titre et croix).
- `debug_menu::tests` (**onglets**) : `every_tab_keeps_its_rows_inside_the_panel`
  (cinq onglets, tout dans 960 × 640, un rectangle par bouton et par champ),
  `each_tab_shows_its_own_settings`, `tabs_and_fields_answer_the_click`
  (onglet au clic, champ au clic), `a_closed_panel_lets_every_click_through`,
  `the_time_tab_buttons_move_freeze_and_speed_the_clock`, `tab_walks_the_fields_of_the_tab`.
- `loading::movement::tests` : `production_kind` suit `type_` ; le diviseur
  atteint le minuteur ; **`accelerated_clock_empties_the_production_timer`** :
  à ×10, 20 s réelles retirent 200 s au minuteur et 30 s le mettent à zéro ;
  gelé il ne bouge plus ; au repos 20 s n'en retirent que 20.
- `loading::hud::tests` : **`an_egg_becomes_ready_as_the_debug_clock_advances`** :
  un œuf passe à `NEST_READY` après une avance de 15 min ou 6 s réelles à ×10,
  et reste en incubation gelé.
- `debug_menu::tests` (**refonte visuelle, lot 4**) :
  `the_palette_keeps_every_reading_text_above_4_5_to_1` (contrastes WCAG de la
  palette, fond `#0E1116` à 92 %),
  `the_typography_and_the_grid_are_the_ones_of_the_refonte` (trois niveaux,
  grille de 4, bouton icône de 22, lignes de base des trois niveaux),
  `the_status_band_marks_the_active_settings_with_dots` (pastilles gel /
  vitesse / avance, dans la bande d'état),
  `the_filter_keeps_only_the_matching_rows` (filtre sans casse ni accent,
  intertitres gardés, champ de filtre, `normalize`),
  `a_double_click_on_the_title_bar_recenters_the_panel` (double-clic dans les
  400 ms, clic simple = glissement, deux clics espacés sans effet),
  `every_drawn_text_stays_inside_the_panel` (aucun texte peint hors du
  panneau, bouton d'un caractère = bouton icône),
  `the_fields_are_pills_and_the_buttons_keep_the_grid` (pilule du champ,
  colonnes libellé → champ → unité → boutons).
- `debug_grant_reaches_the_wallet` (ignoré, cache + écran) : les trois
  ressources entrent dans `wallet` et en ressortent à zéro ; `gain_xp` applique
  ×10 puis ×1.
- `debug_skip_tutorial_reaches_the_post_tutorial_village` (ignoré, cache +
  écran) : après le rejeu — famille `Exhausted`, `tutorial_over`, `guide6` à 0,
  trois membres, `Breeding1` terminée, récompense créditée, niveau 2, pièces
  d'éclosion et solde non nul.

## Vérifications faites à la main (écran virtuel)

Captures hors dépôt (`/tmp/…`, écran `:97` en 1280×720), client relancé à
chaque étape :

- `REBORN_DEBUG_MENU=open` : panneau visible sur P55, titre, cinq onglets et
  ligne d'état « Horloge 2027-01-01 16:10 UTC | en marche | x1 ».
- Onglet *Temps* : `Geler` → « gelé », bouton devenu `Dégeler` ; `x60` ;
  `+24 h` puis 90 min saisies au clavier (`Avance (minutes)`) → ligne d'état
  « gelé | x2 | +1 j 1 h 30 min » et la plaque s'élargit pour la contenir.
- `[réinitialiser]` (onglet *Session*) : horloge revenue à l'heure réelle,
  « en marche | x1 », plus d'avance, l'onglet affiché conservé.
- `F1` ferme puis rouvre ; `Échap` ferme le panneau **sans quitter** le
  client ; panneau fermé, un clic sur la flèche du dialogue P55 avance bien
  la réplique suivante (aucun clic volé).
- Onglet *Progression* : « Niveau 1 (XP 0/1) », champ `1`, `+1` `-1` `XP plein`,
  « Tutoriel : Outils » et `Sauter le tuto`.
- `Sauter le tuto` : « Tutoriel : Terminé », niveau 2, 3 255 pièces et
  22 glands dans le panneau et dans la barre du haut, panneau du nom du
  village (`19_051`) puis panneau de montée de niveau, P6 « Paresseux » avec
  trois pattes remplies, minuterie « 09 s », butin « +54 », légendes
  `Déplacer` / `Enlever`, puis badge de pièce au-dessus de l'habitat et
  récolte au clic (3 255 pièces).
- `[ capture PNG ]` écrit bien `/tmp/reborn-debug-1.png`.

### Refonte visuelle (lot 3), vérifiée à l'écran

Écran virtuel `:97` en 1280×720, captures `/tmp/menu-*.png` (hors dépôt) :

- Panneau sombre à barre de titre : `Menu debug`, `v0.2.0`, badges, `?` et `x`.
- Onglets : compteur `1/5`, onglet affiché souligné, point bleu sur *Ressources*
  après un ajout de pièces.
- Ligne d'état mise à jour en direct (`Horloge 2027-01-01 17:09 UTC | en marche | x1`).
- `?` (touche ou bouton) : aide-mémoire opaque, liste des touches puis l'effet
  d'une ligne par réglage ; `Échap` la referme sans fermer le panneau.
- Onglet *Session* : `Appliquer` sur `Profil jeu libre` → badges
  `pièces +50 000` et `glands +1 000` dans la barre de titre, journal
  `Menu debug : SetLevel(10).`, boutons `réinitialiser` et `Recentrer` qui
  passent de gris à clairs.
- Clavier : `3` → onglet *Temps*, `Espace` → `gelé` (badge et ligne d'état),
  `Bas` puis `Droite` ×2 → vitesse x10 ; `Tab` passe d'une ligne à l'autre.
- Bouton `+` tenu 1,6 s : 20 pas de +1 000, un seul journal par appui.
- Glissement de la barre de titre : le panneau suit le pointeur
  (`Panneau` → `16, 74` puis la nouvelle position).

### Refonte visuelle (lot 4), vérifiée à l'écran

Écran virtuel `:97`, captures hors dépôt (`/tmp/dbg4/r1280-*.png` et
`/tmp/dbg4/r1920-*.png`), client relancé à chaque étape :

- 1280×720, onglet *Ressources* : panneau sombre à coins arrondis (le village
  reste visible derrière à ~8 %), barre de titre à liseré d'accent, `?` et `x`
  en boutons icône ronds, barre d'onglets segmentée (`Ressources` en pilule
  d'accent soulignée, compteur `1/5`), bande d'état, intertitre `PORTE-MONNAIE`
  en capitales, trois lignes à champ pilule + unité + boutons icône `-` `+`
  `0`, pied encadré avec puce et capsules de touches.
- 1280×720, onglet *Temps* avec réglages actifs : `Espace` → gel, puis `x10` ;
  badges `gelé` et `x10` dans la barre de titre, **deux pastilles** (bleue et
  orange) dans la bande d'état, valeurs `gelé` et `x10` en orange, boutons
  `Dégeler` et `x10` en accent, pastille sur l'onglet *Temps*.
- 1920×1080 (fenêtre redimensionnée par `xdotool windowsize`) : mêmes deux
  onglets, mêmes proportions, texte net.
- Filtre : `/` puis `dure` → champ « Filtre : dure » dans la bande d'état,
  seules les trois lignes `Durée …` et leur intertitre restent ; `Échap`
  retire le filtre sans fermer le panneau (journal `Menu debug : filtre
  annulé`).
- Aide (`Maj+/`) : fenêtre opaque par-dessus le panneau, touches puis effets
  des lignes de l'onglet affiché, croix ronde ; les textes du panneau ne
  traversent plus la fenêtre.

## Correctif : l'habitat du paresseux après « Sauter le tuto »

Symptôme signalé par le propriétaire : après `Sauter le tuto`, la fiche P6 de
l'habitat était **incomplète** (ni minuterie, ni butin, ni légendes
`Déplacer` / `Enlever`) et son interface **ne marchait pas** (aucun badge de
production au-dessus de l'habitat, donc aucune récolte possible).

Cause : l'origine du temps de l'habitat (`p6_clock::note_placement_start`,
`004dcfd0` → `0073d19c`) n'était notée que dans `release_at`, le relâchement
de souris du tutoriel. Le rejeu appelait `scene.begin_arrival(7, t)` sans
passer par là : `habitat_start()` rendait `None`, la fiche 15 de P6 sortait
avant de dessiner la minuterie et les légendes, et `production_remaining`
n'avait pas d'origine (pas de badge, pas de récolte).

Correctif : `debug_play_tutorial` note l'origine au moment de la pose, comme
le chemin normal (`hud.rs`, une ligne après `begin_arrival`). Vérifié à
l'écran : minuterie « 09 s », « Prêt » à l'échéance, badge de pièce sur
l'habitat, récolte au clic, pièces 2 255 → 3 255.

Le test ignoré `debug_skip_tutorial_reaches_the_post_tutorial_village` porte
l'assertion `scene.habitat_start().is_some()`. **Attention** : ce test ignoré
ne démarre plus dans ce worktree — `LoadingScreen::load` rend `None` sous
`cargo test` depuis `main` (vérifié en remisant le lot), ce n'est pas une
régression de ce lot. La vérification ci-dessus est manuelle.

## Limites

- Le rejeu du tutoriel ne remet pas le village à neuf : repartir d'un profil
  vierge demande un relancement (aucune remise à zéro du profil n'est décodée).
- L'horloge de jeu gelée fige aussi la **graine du RNG de `harvest`**
  (`Random(now_ms as u32)`) : deux récoltes dans le même gel tirent la même
  suite. C'est l'effet attendu d'une horloge figée, pas une règle du jeu.
- Les multiplicateurs et diviseurs de temps ne touchent que le minuteur de
  production (`production_remaining`) ; l'accélération et le gel, eux, passent
  par `now_ms` et touchent tout ce qui lit l'horloge de jeu.
- Le troisième solde du porte-monnaie n'a pas de source : voir U084.
- Aucune ouverture directe de panneau (P6, P19, …), ni caméra, ni journal des
  événements : hors de ce lot.
- La police monospace est un **fichier système** : si aucune des polices de
  `DEBUG_FONTS` n'est installée, le panneau reprend celle du jeu (mêmes
  textes, largeurs recalculées) ; il n'y a donc pas de « police du panneau »
  garantie à l'identique d'une machine à l'autre.
- Les flèches `↑ ↓ ← → ⏎` ne sont pas utilisées dans les capsules : la police
  du jeu ne les a pas, et un texte doit rester lisible dans le repli. Les
  touches sont donc nommées (`Haut`, `Bas`, `Échap`, …).
- Aucune entrée `UNKNOWNS.md` ajoutée : les réglages, la palette et la
  typographie de ce panneau sont des choix d'outil de développement, aucune
  valeur ni règle du jeu n'est modifiée ni inventée.

## Note pour l'intégrateur

`crates/reborn-app/src/main.rs` porte **une seule ligne** de ce lot
(`if is_key_pressed(KeyCode::Escape) && !debug_menu::took_escape()`), sans
quoi `Échap` fermerait le client au lieu du panneau.

## Lot v5 HUD néon : non intégré

La branche `agent/codex-menu-debug-5` (`a94f4c4`, HUD néon v5) a été **rejetée**
par le propriétaire (« j'aime pas ») et n'est pas fusionnée. Le panneau reste
celui du lot 4 (`dcd0093`).
