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
| `REBORN_DEBUG_MENU=open` | autorise le menu et l'ouvre dès le lancement |
| sans `REBORN_DEBUG_MENU` | aucun panneau, `F1` sans effet, aucun clic détourné |

Commande d'essai :

```bash
REBORN_DEBUG_MENU=open REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Le panneau s'affiche en surimpression à gauche (12 px du bord, 96 px du haut,
470 px de large). **Fermé, il ne vole aucun clic** : `debug_menu::retains`
répond faux hors du panneau, et le relâchement continue vers le jeu.
Un bouton ne s'applique qu'à l'**appui** (`press`) ; le survol ne change rien.

## Réglages

Chaque réglage est relu **au moment du calcul**, sans cache, et journalisé sur
la sortie d'erreurs (`Menu debug : …`).

| Ligne | Boutons | Défaut | Appliqué dans |
|---|---|---|---|
| Pièces / Glands / Cœurs | `−` `+` `0` (±1 000 / ±10 / ±1) | 0 | `Habitat::wallet` (`hud.rs`) : ajoutés au porte-monnaie, sous le plafond `WALLET_MAX` pour les pièces |
| XP gagnée | `−` `+` (×1 ×2 ×5 ×10 ×100) | ×1 | `Habitat::gain_xp` (`village_levels.rs`), après le facteur `--xp` |
| Pièces récoltées | `−` `+` (×1 ×2 ×5 ×10 ×100) | ×1 | `Habitat::harvest` (`hud.rs`), branche `Collect`/`Attraction` |
| Durée animaux / attractions / décors | `−` `+` (÷1 ÷2 ÷10 ÷100) | ÷1 | `Projection::production_remaining` (`movement.rs`) : divise `production_ms` selon `type_` (`0` habitat, `1` attraction, `2`/`3` décor) |
| Tutoriel | `Sauter` `Suiv.` `Rejouer` | — | `Habitat::debug_command` : `Stage::Exhausted` (fin), étape suivante par `Stage::notify`, retour à `Stage::Tools` |
| Niveau | `+1` `-1` `XP plein` | — | `Habitat::debug_command` : `game.level`/`game.xp` ; `+1` passe par le vrai chemin `gain_xp` (`00526f88`) |
| `[ capture PNG ]` | — | — | `get_screen_data().export_png` dans `/tmp/reborn-debug-<n>.png` |
| `[ réinitialiser ]` | — | — | remet tous les réglages de session à zéro |

Deux garde-fous : une durée de production non nulle reste non nulle après
division (le minuteur existe encore), et une durée nulle reste nulle (l'objet
ne produit toujours pas).

## Fichiers

- `crates/reborn-app/src/debug_menu.rs` — état de session (`thread_local`),
  panneau, journal, tests.
- `crates/reborn-app/src/loading.rs` — `LoadingScreen::debug_menu` : dessin,
  appui, commandes ; appelée par `main.rs` avant `release_at`.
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

## Vérifications faites à la main (écran virtuel)

- `REBORN_DEBUG_MENU=open` : panneau visible sur P55 puis sur le village.
- `REBORN_DEBUG_MENU=1` : panneau fermé, `F1` l'ouvre.
- Sans la variable : aucun panneau, `F1` sans effet, clic à (310,146) sans
  conséquence.
- `Sauter` : « Tutoriel : Terminé », le panneau du nom du village (`19_051`)
  s'ouvre comme à la fin du tutoriel.
- `+1k` deux fois : « Pièces 2 000 » ; `0` remet à zéro ; `÷` fait passer
  « Durée attractions » à ÷100.
- `[ capture PNG ]` écrit bien `/tmp/reborn-debug-1.png`.

## Limites

- `Rejouer` remet l'étape du tutoriel à `Tools` ; il ne remet pas le village à
  neuf (aucune remise à zéro du profil n'est décodée).
- Les multiplicateurs de temps ne touchent que le minuteur de production
  (`production_remaining`) : les délais du tutoriel et de l'éclosion gardent
  leurs valeurs d'origine.
- Le troisième solde du porte-monnaie n'a pas de source : voir U077.
- Aucune ouverture directe de panneau (P6, P19, …), ni caméra, ni journal des
  événements : hors de ce lot.
