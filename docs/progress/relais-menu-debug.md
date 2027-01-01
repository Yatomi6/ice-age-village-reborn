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
| sans `REBORN_DEBUG_MENU` | aucun panneau, `F1` sans effet, aucun clic détourné |

Commande d'essai :

```bash
REBORN_DEBUG_MENU=open REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Le panneau s'affiche en surimpression en haut à gauche, dans l'espace de
référence 640 du HUD. **Fermé, il ne vole aucun clic** : `debug_menu::retains`
répond faux hors du panneau, et le relâchement continue vers le jeu.
Un bouton ne s'applique qu'à l'**appui** (`press`) ; le survol ne change rien.

`REBORN_DEBUG_MENU=open` n'ouvre le panneau qu'à la première image : avant,
il le ré-ouvrait à chaque tour et `F1` semblait ne pas fermer.

## Saisie au clavier

Chaque ligne réglable porte un **champ** (la plaque verte à gauche des
boutons) qui affiche la valeur courante :

1. clic sur le champ : la saisie s'ouvre, le champ s'éclaire ;
2. chiffres au clavier (le premier remplace la valeur affichée), `Retour
   arrière` efface ;
3. `Entrée` valide, `Échap` annule.

Aucune touche n'est lue quand aucun champ n'est ouvert : la file de
caractères reste au jeu. Ce que la validation déclenche (`debug_menu::parse`) :

| Champ | Valeur saisie | Effet |
|---|---|---|
| Pièces / Glands / Cœurs | solde voulu | la différence est ajoutée au porte-monnaie (`Effect::Grant`) |
| XP gagnée / Pièces récoltées | multiplicateur | posé tel quel, borné à 1…10 000 (0 serait absurde) |
| Durée animaux / attractions / décors | diviseur | posé tel quel, borné à 1…10 000 |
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
| XP gagnée | champ, `−` `+` (×1 ×2 ×5 ×10 ×100) | ×1 | `Habitat::gain_xp` (`village_levels.rs`), après le facteur `--xp` |
| Pièces récoltées | champ, `−` `+` (×1 ×2 ×5 ×10 ×100) | ×1 | `Habitat::harvest` (`hud.rs`), branche `Collect`/`Attraction` |
| Durée animaux / attractions / décors | champ, `−` `+` (÷1 ÷2 ÷10 ÷100) | ÷1 | `Projection::production_remaining` (`movement.rs`) : divise `production_ms` selon `type_` (`0` habitat, `1` attraction, `2`/`3` décor) |
| Tutoriel | `Sauter le tuto` | — | `Habitat::debug_play_tutorial` : rejoue toutes les étapes (voir ci-dessous) ; sans effet si la famille est déjà installée |
| Niveau | champ, `+1` `-1` `XP plein` | — | `Habitat::debug_command` : `game.level`/`game.xp` ; `+1` passe par le vrai chemin `gain_xp` (`00526f88`) |
| `[ capture PNG ]` | — | — | `get_screen_data().export_png` dans `/tmp/reborn-debug-<n>.png` |
| `[ réinitialiser ]` | — | — | remet tous les réglages de session à zéro |

Deux garde-fous : une durée de production non nulle reste non nulle après
division (le minuteur existe encore), et une durée nulle reste nulle (l'objet
ne produit toujours pas).

## Habillage

Le panneau n'a pas d'assets propres : il réutilise ceux du panneau du nom
(`19_051`, panneau `0x33`), donc l'aspect du jeu.

| Élément | Source |
|---|---|
| Correction de `layout` dans l'espace de référence 640 de haut | `Viewport::new([w, 640], size)` de `loading.rs` |
| Corps bleu du panneau | `19_051` fiche 2 (sprite 202, frame 6), étiré |
| Bouton vert | `19_051` fiche 6 (sprite 200, frame 4), étiré |
| Police | `font_header` et `intro::hud::metrics` : la police des dialogues |
| Textes | `Item`/`Content::Text` + `compose`, `Align::Left` |

- `Sprite::plate` (`loading/intro.rs`) étire une frame à la taille voulue en
  compensant son cadre ; c'est le geste de la barre du haut (`0055e500`).
- La plaque du panneau du nom commence par des nuages : `debug_paint` l'étire
  (24,7 % à 96 % de sa hauteur) pour que le bleu couvre le cadre du menu.
- Sans cache ou sans plaque, repli sur un rectangle sombre : le panneau reste
  lisible et cliquable.

## Fichiers

- `crates/reborn-app/src/debug_menu.rs` — état de session (`thread_local`),
  mise en page pure (`Layout`, `Row`, `Button`), journal, tests.
- `crates/reborn-app/src/loading.rs` — `LoadingScreen::debug_menu` (mesure avec
  la police du jeu) et `debug_paint` (plaques + textes), appui, commandes ;
  appelée par `main.rs` avant `release_at`.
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
cargo test --locked -p reborn-app                      # 247 tests, dont 9 du panneau
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  cargo test --locked -p reborn-app debug_grant_reaches_the_wallet -- --ignored --nocapture
```

- `debug_menu::tests` : état par défaut sans effet, ajouts par ressource,
  multiplicateurs de gains relus à chaque calcul, diviseurs par catégorie,
  durée courte jamais nulle, pas des boutons, remise à zéro, panneau fermé qui
  laisse passer les clics, appui seul qui applique.
- `loading::movement::tests` : `production_kind` suit `type_` ; le diviseur
  atteint le minuteur (`remaining(production_ms(…)`)).
- `debug_grant_reaches_the_wallet` (ignoré, cache + écran) : les trois
  ressources entrent dans `wallet` et en ressortent à zéro ; `gain_xp` applique
  ×10 puis ×1.
- `debug_skip_tutorial_reaches_the_post_tutorial_village` (ignoré, cache +
  écran) : après le rejeu — famille `Exhausted`, `tutorial_over`, `guide6` à 0,
  trois membres, `Breeding1` terminée, récompense créditée, niveau 2, pièces
  d'éclosion et solde non nul.

## Vérifications faites à la main (écran virtuel)

- `REBORN_DEBUG_MENU=open` : panneau visible sur P55 puis sur le village.
- `REBORN_DEBUG_MENU=1` : panneau fermé, `F1` l'ouvre.
- Sans la variable : aucun panneau, `F1` sans effet, clic à (310,146) sans
  conséquence.
- `Sauter le tuto` : « Tutoriel : Terminé », niveau 2, 3 255 pièces et
  22 glands dans le panneau et dans la barre du haut, panneau du nom du
  village (`19_051`) puis panneau de montée de niveau, P6 « Paresseux » avec
  trois pattes remplies.
- `+1k` deux fois : « Pièces 2 000 » ; `0` remet à zéro ; `÷` fait passer
  « Durée attractions » à ÷100.
- `[ capture PNG ]` écrit bien `/tmp/reborn-debug-1.png`.

## Limites

- Le rejeu ne remet pas le village à neuf : repartir d'un profil vierge
  demande un relancement (aucune remise à zéro du profil n'est décodée).
- Les multiplicateurs de temps ne touchent que le minuteur de production
  (`production_remaining`) : les délais du tutoriel et de l'éclosion gardent
  leurs valeurs d'origine.
- Le troisième solde du porte-monnaie n'a pas de source : voir U084.
- Aucune ouverture directe de panneau (P6, P19, …), ni caméra, ni journal des
  événements : hors de ce lot.
