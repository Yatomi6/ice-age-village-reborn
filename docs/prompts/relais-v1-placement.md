# Consigne · lot `v1-placement` — V1, placer les deux occupants comme l'original

Worktree `agent/v1-placement`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-marche.md` et `research/108-v1-marche.md`
(le lot précédent, fusionné — la marche fonctionne).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Les deux personnages étaient **sur la même case**, alors que ce n'est pas
> le cas dans le vrai jeu, et **un seul** semblait marcher. »

Deux symptômes, un même suspect : **le placement**. La marche elle-même est
acquise (le lot précédent l'a contrôlée en marche : acteur 0 de `(10,7)` vers
`(10,6)` puis `(9,6)`, `(9,5)`, `(9,3)`, `(9,0)`, `(9,1)`, `(10,2)`, `(11,3)` ;
acteur 1 depuis `(4,13)`).

## À établir

1. **Pourquoi les deux acteurs se retrouvent sur la même case.** Les cellules
   de départ `(10,7)` et `(4,13)` portent le masque `0x401` : `0071f2d8` les
   juge non franchissables, donc `LAB_0071f0bc` de `0071ee64` appelle
   `0065d4f0` (surcharge `0x6f4`, limite 100) + `0073c23c` pour déposer
   l'acteur sur la première case libre. Vérifie que la recherche part bien de
   **la case de l'acteur** et non d'une origine commune, et que le résultat de
   l'acteur 0 est **occupé** avant que l'acteur 1 ne cherche (l'original tient
   une grille d'occupation : deux acteurs ne peuvent pas partager une case).
2. **Pourquoi un seul semble marcher.** Le même déplacement peut bloquer le
   second (case rendue non franchissable, ou `idle_since`/`walk_ms` mal
   initialisés). Vérifie l'état des deux acteurs dans le journal et la
   condition d'entrée de la marche (`+0xfa1` = 4001 ms d'arrêt).
3. **Le nombre d'acteurs visibles** : `006cc45c` en construit trois, deux sont
   activés (`+0x354`) — confirme que l'acteur 2 n'apparaît pas.

Note : la **taille** a été corrigée par le lot `v1-taille`, fusionné depuis
(`SCALE = 0.75`, `SHEET_FACTOR = 1`) — si l'essai a été fait avant, c'est
normal que les acteurs paraissent trop grands. Revérifie l'échelle sur `main`
avant de la remettre en cause.

## Outils

```bash
python3 tools/cases.py --addr 0x71f0bc --show
python3 tools/cases.py --addr 0x65d4f0 --show --lines 80
python3 tools/cases.py --addr 0x73c23c --show
python3 tools/resumes.py --query occupation
python3 tools/correspondance.py --lookup 0x65d4f0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-core/src/village.rs`,
`research/111-v1-placement.md`, `docs/progress/relais-v1-placement.md`.

**Interdits** : `loading/hud.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `intro.rs`, `crates/reborn-core/src/{tutorial,quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(le journal donne les cases et les déplacements des deux acteurs).
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Une valeur sans source = pas de code + entrée `UNKNOWNS` proposée.
Correctif + tests déterministes (deux acteurs, cases distinctes, marche des
deux), note `research/111-v1-placement.md`, fichier de progression.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
