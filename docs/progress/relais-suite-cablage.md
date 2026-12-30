# Relais `suite-cablage` — la sortie du tutoriel est branchée au client

**Résultat : la machine à états de `tutorial.rs` est consommée par
l'écran.** Le parcours du tutoriel va maintenant de la file `Animal` vidée
jusqu'au second dialogue : XP de sortie, niveau 2, panneau `0xb`, attente
de 1000 ms, sept répliques. Aucune capture, aucun jugement visuel : le
propriétaire juge l'écran.

Détail et sources : [112-suite-cablage.md](../../research/112-suite-cablage.md).
Machine à états : [99-suite-niveau2.md](../../research/99-suite-niveau2.md).

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/hud.rs` | Après `Stage::Exhausted` : `TutorialExit::at_queue_exhausted(true, level)` (`006f6aac`, `004cc21c`) puis, à chaque image, `award_exit_xp(Some(0), cd1_bit1, &mut game)` (`004aca24`). Profil local `reborn_core::Game::new(start.data)` avec les seuils `tables/21_011`. Horloge `UI+0xcd0` (deltas bornés à 200 ms, `00492a4c`) dont le bit 9 donne `UI+0xcd1` bit 1. Sur fermeture du panneau `0xb` : `close_panel(0xb)` puis `after_level_panel_close(now, b34, 17f2)`. Second dialogue chargé sur P55 (`19_055`) avec `SECOND_STORY_LINES`. |
| `crates/reborn-app/src/loading/intro.rs` | `SECOND_LINES` supprimé au profit de `reborn_core::tutorial::SECOND_STORY_LINES`. `Dialogue::reopen(now)` réarme la file. `SecondScreen` : `SecondStory::update(now)` (attente 1000 ms), `activate_line()` à chaque relâchement, `calls_level_step_tail()` traité seulement à `done()`. L'ouverture ne dépend plus de `REBORN_HUD_PREVIEW=story2`, conservé comme diagnostic. |
| `crates/reborn-app/src/loading/village.rs` | `Projection::place_second_story` : acteur 0 en `(8, 7)` par la même projection que `0065bfd0`/`0065c000` (`0073cdfc`), directions `SECOND_STORY_DIRECTIONS` (`3` puis `2`) et arrêt sur leur animation (`0071ed54`, `0071ed8c(.., 1)`). |

`crates/reborn-core/src/simulation.rs` n'a **pas** été touché : le client
n'utilise pas `Simulation`, il pilote `reborn_core::Game` directement.

## Commandes exactes

```bash
cargo test --locked -p reborn-app exit_clock
cargo test --locked -p reborn-app intro::
cargo test --locked -p reborn-core --lib tutorial
# parcours complet, display privé Xvnc :121, 1280 × 720
DISPLAY=:121 REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 \
  ./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
./dev check
```

## Parcouru à l'écran (journaux du client)

Six répliques P55 → zoom → tiroir → boutique → carte → pose confirmée →
compagnon acheté → file vidée. Journaux, dans l'ordre :

```
Tutoriel Exhausted, solde local 3000.
Sortie du tutoriel : niveau 2 (00526f88), panneau 0xb ouvert (00497640).
Second dialogue ouvert (004e7784 cas 2), attente 1000 ms.
… huit relâchements …
Second dialogue terminé : 0050b734(UI, 2, 0) attendu (U038).
```

Les soldes suivent les achats (`5000 → 4000 → 3000`). Le premier
relâchement ferme le panneau `0xb`, les sept suivants avancent les
répliques. Aucune capture, aucune comparaison visuelle.

## Non vérifié et limites

- **Panneau `0xb` non dessiné** : sa composition n'est pas décodée, donc
  rien n'est dessiné pour lui ; il reste ouvert jusqu'au relâchement
  suivant. La commande native de fermeture (quel bouton) n'est pas établie.
- **`0050b734`** : seul le journal est produit ; `player+0x2e4/+0x2e8` et
  le bit 0 de `UI+0x8e0` ne sont pas modélisés.
- **Acteurs** : `village.rs` ne peut pas écrire `direction`, `target` ni
  `cell` de `walkers::Walker` (champs privés d'un fichier interdit à ce
  lot). La position monde et l'index d'animation sont posés ; la direction
  de marche de l'acteur 0 n'est pas inscrite dans son état.
- **Sauvegarde** : `004b5114` reste hors du client.
- Un démon `reborn-app` d'une session antérieure (display `:96`, depuis
  01:49) a été arrêté par le `pkill` de fin de parcours ; sans état ni
  fichier, seule sa fenêtre a disparu.

## Entrées `UNKNOWNS` proposées

- **U038 — Tutoriel / sortie** : `UI+0xb34`, `UI+0x17f2`, `UI+0x11ff7`,
  sens réel du battement `UI+0xcd1` bit 1 (bit 9 du compteur `UI+0xcd0`),
  composition et commande de fermeture du panneau `0xb`, effets de
  `0050b734`. Sources : `research/99` §6–7, `research/112` §2–4. Ouvert.
- **U030** : retirer « Relier la montée de niveau à 004e7784 » (câblage
  fait) ; conserver ouverts l'apparition des occupants, l'orientation, les
  effets de pose et le panneau `0xb`.

## État `./dev check`

Code de sortie **0** : `guard.py`, `links.py`, `cargo build --workspace
--locked`, `cargo test --workspace --locked`, `cargo clippy --workspace
--all-targets --locked` (avertissements existants seulement) et 85 tests
Python, tous OK. `rustfmt --check` ne signale plus rien dans `hud.rs`,
`intro.rs` et `village.rs` (le reste du dépôt garde sa dette).
