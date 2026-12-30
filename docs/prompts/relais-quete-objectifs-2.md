# Consigne · lot `quete-objectifs-2` — appliquer les objectifs dans `quest.rs` et dessiner le tiroir GOALS

Worktree `agent/quete-objectifs-2`, créé sur `main` = `2cb80f8`. Tranche 1
ouverte. **Un seul point : les objectifs de quête, là où c'est visible.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-objectifs.md` (51 lignes, lot intégré) et
`research/176-quete-objectifs.md` (72 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `99bd670`)

> « Je ne vois pas les changements. »

Exact, et le relais précédent l'explique : ses corrections ne portaient que sur
`hud.rs` (ancres des fiches 39–51 du tiroir GOALS, **non dessiné** par le
client). Tout ce qui est **visible** dort dans `quest.rs`, qui était interdit à
ce lot.

## Ce qu'il faut faire — deux livrables nets

### 1. P8 (`quest.rs`) — la liste d'objectifs à l'écran

Appliquer ce que `research/176` a déjà établi, chiffres fournis :

- **Coche accomplie** : fiche **14** (`24_004` frame **285**, bornes
  `−40, −35, 83 × 66`), position `relative + (1567, 262)` (`006ce860`,
  condition `cible ≤ compteur`). Inatteignable sur le profil neuf (0/1) : au
  moins dessinée quand la condition est vraie, testée en unitaire.
- **Zones de texte** : fiche **17** (527 × 86, en cours non sautable), fiche
  **16** (423 × 86, accomplie), fiche **15** (350 × 86, sautable) — `006ce860`,
  `uVar25` = `0x11 / 0x10 / 0xf`. Profil neuf : fiche 17.
- **Boutons** : GoTo (fiches 19/20, `Quest_GoToBTN`) bloqué par `0050d0e4`
  (U038) → ne rien dessiner sans source ; Skip (fiches 21/22, `MainSkip` /
  `Quest_SkipBTN`) = `006d03fc`, hors profil neuf → établis s'il est visible et
  dans quel cas.

### 2. Le tiroir GOALS de P0 (`hud.rs`) — aujourd'hui rien n'est dessiné

`19_000` fiches **39 à 51** : contenu et texte des six entrées (icônes sprite 4
frame 358, zones parallèles 62 × 64), décalage/animation de glissement
(`UI+0xa28`), sens de `word[7] = 1` sur les libellés. Sources attendues :
`004cfbf8`, `004e501c`–`004e5058`, `4d0208`, `6c89b0`.

**Si une partie n'est pas sourcée, ne la dessine pas** : liste-la en `UNKNOWNS`
dans ton relais. Mais tout ce qui est établi doit être dessiné, avec un test
déterministe par élément (positions, tailles, libellés).

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/185-quete-objectifs-2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x6ce860 --show --lines 60
python3 tools/cases.py --addr 0x4cfbf8 --show --lines 40
python3 tools/cases.py --addr 0x4e501c --show --lines 40
python3 tools/resumes.py --query objectif | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/quest.rs` ;
- `crates/reborn-app/src/loading/hud.rs` ;
- un **nouveau** `research/185-quete-objectifs-2.md` ;
- `docs/progress/relais-quete-objectifs-2.md`.

**Interdits** : `village.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ `quest.rs` et `hud.rs` sont partagés avec d'autres lots (quête, HUD) :
modifications **localisées**, commits par responsabilité, zones touchées citées
dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app quest` et `hud` pendant le travail.
2. Note `research/185-quete-objectifs-2.md` + `docs/progress/relais-quete-objectifs-2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
