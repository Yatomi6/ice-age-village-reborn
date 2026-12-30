# Consigne · lot `v1-positions` — position et direction de départ de Manny et Sid

Worktree `agent/v1-positions`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-placement.md`, `relais-v1-superposition.md` et
`research/111-v1-placement.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Pour le placement initial des **Manny et Sid** dans le village avant qu'ils
> marchent, **ce n'est pas les bonnes positions initiales**, et le **mammouth
> va vers le haut à droite**, **Sid vers le bas à gauche**. »

Trois choses à corriger, toutes au démarrage des acteurs :

1. **La case de départ** de chaque acteur (Manny, Sid) n'est pas celle de
   l'original.
2. **La direction initiale** — mammouth vers le haut à droite, Sid vers le bas
   à gauche — donc le mappage direction ↔ décalage de marche est à revérifier.
3. Le **sens du déplacement** qui en découle.

## Ce qui est déjà en place

- Origines de recherche par acteur : `(10,7)`, `(4,13)`, `(7,9)` pour 0, 1, 2
  (`006cc798`, acteur `+0x340`), masque `0x801`.
- Directions posées au chargement : acteur 0 → `3`, les autres → `2`
  (`0071ed54`, `0071ed8c`), et `0071b45c` associe aux directions 1 à 4 les
  décalages de marche `3, 0, 1, 2` et d'arrêt `8, 5, 6, 7` (voir
  [92-marcheurs](../../research/92-marcheurs.md)).
- `0071bbb4` choisit une direction par tirages (dix) sur deux cases libres de
  l'axe testé.

## À établir

1. **Les vraies cases de départ après le repositionnement** (`0065d4f0`,
   masque `0x6f0`, surcharge `0x6f4`) : quel acteur finit sur quelle case, et
   **lequel est Manny, lequel est Sid** (associer les deux noms des `46_00x`
   aux indices).
2. **La table direction → décalage d'écran** : `0071b45c` donne
   `3, 0, 1, 2` pour les directions 1..4 — vérifie que notre mapping
   `dx/dy` correspond au **repère de l'écran** (l'iso est incliné : « haut à
   droite » ≠ `y + 1`).
3. **Le sens de marche** du mammouth (haut-droite) et de Sid (bas-gauche) dans
   l'original : est-ce la direction initiale, ou le premier tirage ?

## Outils

```bash
python3 tools/cases.py --addr 0x71b45c --show
python3 tools/cases.py --addr 0x71bbb4 --show
python3 tools/cases.py --addr 0x71ed54 --show
python3 tools/resumes.py --query direction
python3 tools/correspondance.py --lookup 0x71b45c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-core/src/village.rs`,
`research/125-v1-positions.md`, `docs/progress/relais-v1-positions.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`,
`crates/reborn-core/src/{tutorial,quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (case de départ et direction de chaque acteur),
note `research/125-v1-positions.md`, fichier de progression. One valeur sans
source = pas de code + entrée `UNKNOWNS`. Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
