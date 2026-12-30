# Consigne · lot `tuto-avancement` — faire avancer le tutoriel après le niveau 2

Worktree `agent/tuto-avancement`, créé sur `main` = `84acc3d`. Tranche 1
ouverte. **Un seul point : la progression du tutoriel.**

Travaille en français. Lis `AGENTS.md`, `crates/reborn-core/src/tutorial.rs`
(le fichier entier fait ~130 lignes hors tests : lis les 70 premières) et
`docs/progress/relais-suite-bulle-sid-2.md` (54 lignes, lot intégré).

## Le retour du propriétaire (essai du 30 décembre)

Le tutoriel s'arrête après le niveau 2 : la bulle de quête apparaît sur Sid,
mais **rien n'avance plus** ensuite. Le propriétaire demande un lot qui
s'occupe de **l'avancement dans le tutoriel**.

## État exact

`crates/reborn-core/src/tutorial.rs` (file de première ouverture `006f9fc8`,
source `research/80`) :

| Étape | Événement attendu (`006faf2c`) | Suivante |
|---|---|---|
| `Tools` | 0 | `Shop` |
| `Shop` | 1 | `Market` |
| `Market` | 2 | `Placement` |
| `Placement` | 3 | `HabitatDelay` |
| `HabitatDelay` (> 1000 ms) | 22 | `Animal` |
| `Animal` | 4 | `AnimalPanel` |
| `AnimalPanel` | 5 | `AnimalUpdate` |
| `AnimalUpdate` | 7 | `AnimalDelay` |
| `AnimalDelay` (> 1000 ms) | 22 | `Exhausted` |
| `OutsideCases`, `Exhausted` | aucun | — |

`Exhausted` est un **cul-de-sac** : `expected()` rend `None`, plus aucun
événement n'est accepté, et le journal du client affiche `Exhausted`.

## Ce qu'il faut établir, puis implémenter

1. **Ce qui suit `Exhausted` dans le binaire** : relis la machine d'état réelle
   (`006f9fc8`, `006f7164`, `006faf54`, `006fb440`) et cherche l'étape
   suivante du gestionnaire — le compteur `UI+0xcd0` / `UI+0xcd1` (bit 1 =
   bit 9 du compteur), les drapeaux `UI+0xb34`, `UI+0x17f2`, `UI+0x11ff7`
   (voir `research/99` §6–7 et `research/112` §2–4, `UNKNOWNS` U038).
2. **Le déclencheur du niveau 2 → suite** : `004951e8`, `0050bf6c` cases
   `0x32/0x33`, `0062c6fc`, `005f1edc` (lot `suite-quete`) : lequel relance la
   file ? Donne adresse + condition.
3. **Les étapes visibles après la bulle** : P24 → P8 (lot `suite-bulle-sid-2`),
   puis quoi ? (nurserie, quête suivante, « vie de famille »…). Cite la table
   `21_003`/`21_004` et l'écran qui vient.
4. **Implémente** l'étape (ou la machine) trouvée avec un test déterministe,
   et mets à jour le journal pour qu'il ne s'arrête plus sur `Exhausted` quand
   l'événement de suite est reçu.

⚠️ Si l'étape suivante n'est **pas sourçable**, ne code rien : dis précisément
ce qui manque (adresse, fonction absente du dump, appel indirect) et liste
l'entrée `UNKNOWNS` à compléter. Un « je ne peux pas conclure » chiffré vaut
mieux qu'une étape inventée.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier ; 40 lignes de la zone
   utile, ou 40 instructions de désassemblage par tranche.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule) :
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/177-tuto-avancement.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre (ou après 15 échanges) : arrête, écris, commite,
   rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x6f9fc8 --show --lines 60
python3 tools/cases.py --addr 0x6f7164 --show --lines 60
python3 tools/cases.py --addr 0x50bf6c --show --lines 80
python3 tools/resumes.py --query tutoriel | head -20
python3 tools/resumes.py --query quête | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-core/src/tutorial.rs` ;
- un **nouveau** `research/177-tuto-avancement.md` ;
- `docs/progress/relais-tuto-avancement.md`.

**Interdits** (d'autres lots y écrivent en même temps) :
`crates/reborn-app/src/loading/hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`,
`village.rs`, `level_up.rs`, `market.rs`, `birds.rs`, `companion.rs`,
`ecran_demarrage.rs`, `loading.rs`, `crates/reborn-core/src/quests.rs`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`, `main.rs`.
Si le câblage exige un de ces fichiers, décris-le en trois lignes dans ton
relais : l'intégrateur l'appliquera.

## Livrables

1. `cargo test --locked -p reborn-core tutorial` pendant le travail.
2. Note `research/177-tuto-avancement.md` + `docs/progress/relais-tuto-avancement.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
