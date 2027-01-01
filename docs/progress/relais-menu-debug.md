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
défilement (hauteur maximale mesurée : onglet *Temps*, 390 unités de
référence sur 640) :

| Onglet | Lignes |
|---|---|
| **Ressources** | Pièces, Glands, Coeurs (champ du solde visé, `−` `+` `0`) |
| **Gains** | XP gagnée x, Pièces récoltées x (champ, `−` `+`) |
| **Temps** | Gel, Vitesse, avances, puis les trois diviseurs de durée |
| **Progression** | Niveau (champ, `+1` `-1` `XP plein`), Tutoriel (`Sauter le tuto`) |
| **Session** | `capture`, `réinitialiser` |

Sous la barre d'onglets, une **ligne d'état** toujours visible donne l'horloge
de jeu et les réglages actifs, par exemple :

```
Horloge 2027-01-02 16:09 UTC | gelé | x2 | +1 j 1 h
```

La plaque s'élargit pour contenir cette ligne (600 unités au minimum, 900 au
plus, l'espace de référence du HUD) ; les onglets et les colonnes de boutons
sont fixes, seule la plaque du fond suit.

### Raccourcis clavier

| Touche | Effet |
|---|---|
| `F1` | ouvre / ferme le panneau (déjà en place) |
| `1` … `5` | affiche l'onglet correspondant (dans l'ordre ci-dessus) |
| `Tab` | onglet suivant ; **pendant une saisie**, valide la valeur et ouvre le champ suivant du même onglet |
| `Échap` | annule la saisie en cours ; sinon **ferme le panneau** |
| `Entrée` | valide la valeur saisie |
| `Retour arrière` | efface le dernier chiffre du champ |

`Échap` est traité par le panneau **avant** le client : une ligne de `main.rs`
(`!debug_menu::took_escape()`) empêche la fermeture de l'application quand le
panneau a consommé la touche. Panneau fermé, `Échap` quitte comme avant.

Les touches `1`…`5` et `Tab` sont lues par `is_key_pressed`, sans vider la file
de caractères : elles ne prennent rien au jeu quand aucun champ n'est ouvert.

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

## Habillage

Le panneau n'a pas d'assets propres : il réutilise ceux du panneau du nom
(`19_051`, panneau `0x33`), donc l'aspect du jeu.

| Élément | Source |
|---|---|
| Correction de `layout` dans l'espace de référence 640 de haut | `Viewport::new([w, 640], size)` de `loading.rs` |
| Corps bleu du panneau | `19_051` fiche 2 (sprite 202, frame 6), étiré |
| Bouton vert (boutons, champs, onglets) | `19_051` fiche 6 (sprite 200, frame 4), étiré |
| Police | `font_header` et `intro::hud::metrics` : la police des dialogues |
| Textes | `Item`/`Content::Text` + `compose`, `Align::Left` |

- `Sprite::plate` (`loading/intro.rs`) étire une frame à la taille voulue en
  compensant son cadre ; c'est le geste de la barre du haut (`0055e500`).
- La plaque du panneau du nom commence par des nuages : `debug_paint` l'étire
  (24,7 % à 96 % de sa hauteur) pour que le bleu couvre le cadre du menu.
- Les onglets inactifs et les champs non saisis sont peints à 45 % / 55 %
  d'opacité : l'onglet affiché et le champ en cours de saisie ressortent.
- **Textes en ASCII seulement** : la police du jeu (`1_000`, `fonts/glyph-map.json`)
  n'a ni `×` ni `÷` ni `·` ; ces caractères sont silencieusement sautés. Les
  réglages s'écrivent donc `x10`, `/10` et `|`.
- Sans cache ou sans plaque, repli sur un rectangle sombre : le panneau reste
  lisible et cliquable.

## Fichiers

- `crates/reborn-app/src/debug_menu.rs` — état de session (`thread_local`),
  horloge de jeu (`clock`, `game_time`, `freeze_at`, `set_speed_at`,
  `advance_at`), mise en page pure (`Tab`, `Layout`, `Row`, `Button`), journal,
  tests.
- `crates/reborn-app/src/loading/p6_clock.rs` — `now_ms()` passe par
  `debug_menu::clock()`.
- `crates/reborn-app/src/loading.rs` — `LoadingScreen::debug_menu` (mesure avec
  la police du jeu) et `debug_paint` (plaques + textes des onglets, de la ligne
  d'état et des lignes), appui, commandes ; appelée par `main.rs` avant
  `release_at`.
- `crates/reborn-app/src/main.rs` — une ligne : `Échap` ne quitte pas quand le
  panneau l'a consommé (`debug_menu::took_escape`).
- `crates/reborn-app/src/loading/intro.rs` — `Sprite::plate`.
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
cargo test --locked -p reborn-app                      # 266 tests, dont 21 du panneau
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
- Aucune entrée `UNKNOWNS.md` ajoutée : les réglages de ce panneau sont des
  outils de session, aucune règle du jeu n'est modifiée ni inventée.

## Note pour l'intégrateur

`crates/reborn-app/src/main.rs` porte **une seule ligne** de ce lot
(`if is_key_pressed(KeyCode::Escape) && !debug_menu::took_escape()`), sans
quoi `Échap` fermerait le client au lieu du panneau.
