# Consigne · lot `suite-cablage` — brancher la sortie du tutoriel dans le client

Worktree `agent/suite-cablage`. Tranche 1 ouverte. **Un seul écart : la suite
du tutoriel.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-niveau2.md` (§ « Changements souhaités ailleurs »),
`research/99-suite-niveau2.md`, et
[le digest F](../evidence/F-suite-niveau2.md).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le point de départ

La **machine à états de la sortie du tutoriel est déjà écrite et testée** dans
`crates/reborn-core/src/tutorial.rs` (lot `suite-niveau2`, fusionné) :
`TutorialExit::at_queue_exhausted`, `award_exit_xp`, `SecondStory`,
`SECOND_STORY_LINES`, `calls_level_step_tail`, `LEVEL_UP_PANEL`,
`SECOND_STORY_WAIT_MS`, `SECOND_STORY_DIRECTIONS`.

**Elle n'est consommée par aucun écran.** Le travail de ce lot est ce
câblage — rien de plus.

## Ce qu'il faut brancher (dans cet ordre)

1. **`loading/hud.rs`** — après `Stage::Exhausted` : créer
   `TutorialExit::at_queue_exhausted`, puis à chaque image tenter
   `award_exit_xp(Some(0), cd1_bit1, game)` (panneau P0 au sommet, état de
   `UI+0xcd1`). Sur retour vrai : afficher le panneau `0xb` (montée de niveau).
   Sur fermeture : `close_panel(0xb)` puis
   `after_level_panel_close(now, ui_b34, ui_17f2)`.
2. **`loading/intro.rs`** — réutiliser `tutorial::SECOND_STORY_LINES` à la
   place de `SECOND_LINES`, autoriser l'ouverture hors
   `REBORN_HUD_PREVIEW=story2` quand `TutorialExit` passe à `SecondStory`,
   appeler `SecondStory::update(now)` (attente de 1000 ms), avancer sur
   `activate_line()` à chaque relâchement, et n'exécuter
   `calls_level_step_tail()` qu'à `done()`.
3. **`loading/village.rs`** — à l'entrée dans `SecondStory` : premier acteur
   en grille `(8, 7)` (projection `0065bfd0`/`0065c000`, `0073cdfc`), directions
   `SECOND_STORY_DIRECTIONS[0] = 3` et `[1] = 2` par `0071ed54`, puis
   `0071b24c` et `0071ed8c(.., 1)`.
4. Si `Simulation` doit exposer un accès mutable pour piloter la montée de
   niveau, ajoute-le **dans `crates/reborn-core/src/simulation.rs`**
   (personne d'autre n'y touche).

⚠️ Un autre lot (`v1-placement`) touche `loading/village.rs` : garde ton diff
sur ce fichier **minimal** (les trois lignes du point 3).

## Outils

```bash
python3 tools/correspondance.py --lookup 0x4aca24
python3 tools/resumes.py --query niveau
python3 tools/cases.py --addr 0x526f88 --show
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `loading/intro.rs`,
`loading/village.rs` (minimal), `crates/reborn-core/src/simulation.rs`,
`research/112-suite-cablage.md`, `docs/progress/relais-suite-cablage.md`.

**Interdits** : `loading/market.rs`, `coin_price.rs`, `companion.rs`,
`loading/walkers.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
depuis le logo : six répliques → zoom → menu → boutique → pose → les deux
achats → la file se vide → **le panneau de niveau 2 puis le second dialogue**.

Pendant le travail : `cargo test --locked -p reborn-core <filtre>` et
`cargo test --locked -p reborn-app <filtre>`. **`./dev check` seulement à la
fin.**

Les valeurs non établies (`UI+0xcd1` bit 1, `UI+0xb34`, `UI+0x17f2`,
`UI+0x11ff7`) ne doivent **pas** être inventées : si tu ne peux pas les
sourcer, passe-les en paramètre et propose l'entrée `UNKNOWNS`.

Note `research/112-suite-cablage.md`, fichier de progression (résultat,
commandes, ce qui reste non vérifié, inconnues). Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
