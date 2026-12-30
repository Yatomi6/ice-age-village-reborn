# Relais · lot `sid-marche-dialogue` — Sid glisse sans animation

Preuve : [research/187](../../research/187-sid-marche-dialogue.md) (dump
`~/tmp/reborn-exports/all.txt` + `libiceage.so` ARM64 dans
`/tmp/reborn-cam`, hors dépôt, `llvm-objdump -d`, base Ghidra = 0x100000).
Worktree `agent/sid-marche-dialogue`, base `main` = `d18046f`.

## Établi

1. **Aucun trajet dans le binaire.** `004e7784` ne se décompile pas (timeout
   du dump) ; son cas 2 est lu en assembleur, ELF `0x3e77c0` → `0x3e7870` :
   `0065bfd0`/`0065c000` projettent la case (8, 7), `0073cdfc` écrit **en
   clair** `+0xe0`/`+0xe2` (case) et `+0x240`/`+0x244` (monde) de l'acteur 0,
   puis `0071ed54(acteur 0, 3)`, `0071b24c`, `0071ed8c(acteur 0, 1)`, et la
   même chose pour l'acteur 1 avec la direction 2. Rien à chiffrer : ni durée
   ni vitesse (UNKNOWNS ci-dessous pour la seule inconnue restante).
2. **L'index posé est celui de l'arrêt** (`animation(0, 3, 0) = 6` pour Sid,
   `5` pour Manny). La frame de marche (`1` / `0`) n'existe que le temps de
   `0071ed54`, dans la même image : elle n'est jamais dessinée.
3. **La cause du slide est le client** : il écrivait `walker.world` seul, en
   laissant la direction `+0x2b8` en marche, la case `+0xe0`, la cible
   `+0x2f8` et l'horloge d'arrêt `+0x320` périmées. `0071b508` (`advance`)
   continuait donc ses pas à chaque image sous une frame d'arrêt.
4. `008699d4` (copie de l'ancre) est appelée par `00499958`, au pas de file
   `006f3dfc` : elle ne touche que la caméra. `Pan::glide` et
   `focus_story_actor` n'ont pas été touchés.

## Modification (localisée)

- `crates/reborn-app/src/loading/walkers.rs`, trois méthodes voisines de
  `snap` (aucune autre zone du fichier) :
  - `Herd::place` (privée) = `0073cdfc` + `0071b24c` : case, monde, cible
    (`world_of(cell)`, demi-pas de `0065c044`), clé de tri ;
  - `Herd::story_walk(actor, direction, at)` = `0071ed54` : position si
    fournie, `set_direction` (index de **marche**), `set_target` ;
  - `Herd::story_stop(actor, now)` = `0071ed8c` : `set_direction(0)` (index
    d'arrêt de la direction quittée), `+0x320 = now`, `+0x330 = 8000 + rand`.
- `crates/reborn-app/src/loading/village.rs`, `place_second_story` seule
  (l. ~1150) : appelle `story_walk` puis `story_stop` pour les acteurs 0 et 1,
  avec `now = get_time() * 1000` (même horloge que `Herd::stamp`). Signature
  inchangée (`hud.rs` hors périmètre). Positions finales
  (`SECOND_STORY_POSITION_ACTOR0`), directions (`SECOND_STORY_DIRECTIONS`) et
  caméra inchangées.

## Vérifications

- `cargo test --locked -p reborn-app loading::` : **125 réussis**, dont le
  nouveau `the_second_story_places_sid_without_sliding` (index `1` de marche
  après `story_walk`, `6` d'arrêt et position `(24, 180)` après `story_stop`,
  puis 4 s d'images sans aucun déplacement).
- `cargo clippy -p reborn-app --all-targets` : aucun avertissement nouveau.
- `./dev check` : voir le rapport de fin de lot (une seule exécution).
- Aucun essai graphique ici (`xvfb-run` absent) : le propriétaire juge à
  l'écran, entre CONTINUE du niveau 2 et le dialogue Manny / Sid.

## Entrées `UNKNOWNS` à ajouter (fichier hors périmètre)

- U045 — `004e7784` cas 2 : la décompilation échoue (timeout) et la séquence
  n'est lue qu'en assembleur ARM64 (ELF `0x3e77c0`→`0x3e7870`). Le rôle exact
  de `0071b24c` juste après `0071ed54` (recalcul de `+0x2f8`/`+0x2fc` depuis
  `+0xe0`) est déduit de son corps, pas d'un appel éclairé par la source.
- U046 — le tirage `0071b7fc` consommé par `0071ed8c` pour l'acteur 0 puis
  l'acteur 1 décale l'état `DAT_019b4ad0` d'un tirage de plus dans le client ;
  aucune capture ne permet de vérifier que l'ordre des tirages suit exactement
  celui du binaire à cet instant.

## Commandes

```bash
cargo test --locked -p reborn-app loading::village
./dev check
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
