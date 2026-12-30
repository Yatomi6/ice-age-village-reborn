# Consigne · lot `marche-depart` — les marcheurs tardent à partir

Worktree `agent/marche-depart`, créé sur `main` = `84acc3d`. Tranche 1
ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-v1-manny.md`
(50 lignes) puis l'en-tête de `crates/reborn-app/src/loading/walkers.rs`
(lignes 1–60). Ne relis pas 106/108 en entier.

## Le retour du propriétaire (essai du 30 décembre)

> « Depuis le placement de Manny et Sid, j'ai l'impression qu'ils mettent du
> temps à se mettre à marcher. »

Depuis le lot `v1-manny` (grille `7 × 14`, Manny `(4,13)`, Sid `(10,7)`), les
deux acteurs restent un long moment immobiles avant leur premier pas.

## Ce qui est en place (à vérifier, pas à croire)

Dans `walkers.rs` : `IDLE_MS = 0xfa1` (4 001 ms), `CHECK_MS = 0x1389`,
`WALK_MS = 8000` + tirage `rand % 4000` (`0071b7fc`), et les horloges de
l'acteur :

| Champ | Rôle (note 108) |
|---|---|
| `+0x320` | départ / arrêt |
| `+0x328` | dernier test de voisin |
| `+0x2c8` | dernier test social |
| `+0x330` | durée de trajet |
| `+0x30c` | pas accomplis dans la case |
| `+0x308` | drapeau « case changée » |

## Ce qu'il faut établir

1. **L'état des horloges à la création** : `006cc45c` → `0071e1f8` (constructeur
   du QuestNPC) — que valent `+0x320`, `+0x330`, `+0x30c`, `+0x2b8` (direction)
   au moment où l'acteur est créé ? S'ils partent à **zéro** dans le binaire et
   que notre client les initialise à `now`, le premier `IDLE_MS` s'ajoute à
   tort → 4 s d'immobilité en plus.
2. **La condition de départ** dans `0071ee64` : le premier pas exige-t-il
   `now − +0x320 > 0xfa1`, ou cette attente ne s'applique-t-elle qu'**après un
   arrêt** (retour de marche) ? Lis la branche et cite l'adresse.
3. **Le rôle de `+0x2b8`** : une direction non nulle dès la création ferait
   partir l'acteur au premier tick.
4. **Chiffre l'écart** : délai mesuré dans notre client (journal ou test) contre
   délai du binaire, en ms.

Puis corrige l'initialisation fautive (une constante initiale, pas un
réglage arbitraire), avec un test déterministe : acteur créé à `t = 0`, premier
pas attendu à `t = …`.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier ; 40 lignes de la zone
   utile, ou 40 instructions de désassemblage par tranche.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule) :
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/174-marche-depart.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre (ou après 15 échanges) : arrête, écris, commite,
   rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x71ee64 --show --lines 60
python3 tools/cases.py --addr 0x71e1f8 --show --lines 60
python3 tools/cases.py --addr 0x71b7fc --show --lines 30
python3 tools/resumes.py --query marcheur | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/walkers.rs` ;
- un **nouveau** `research/174-marche-depart.md` ;
- `docs/progress/relais-marche-depart.md`.

**Interdits** : le reste de `crates/reborn-app/src/`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`, `main.rs`.

## Livrables

1. `cargo test --locked -p reborn-app walkers` pendant le travail.
2. Note `research/174-marche-depart.md` + `docs/progress/relais-marche-depart.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
