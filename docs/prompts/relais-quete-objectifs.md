# Consigne · lot `quete-objectifs` — le panneau des objectifs de quête

Worktree `agent/quete-objectifs`, créé sur `main` = `84acc3d`. Tranche 1
ouverte. **Un seul point : l'interface des objectifs.**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-suite-bulle-sid-2.md`
(54 lignes) et l'en-tête de `crates/reborn-app/src/loading/hud.rs` (lignes 1–60).

## Le retour du propriétaire (essai du 30 décembre)

> « l'interface où il y a les **objectifs de quête** n'est pas bien agencée et
> **il manque des éléments dessus**. »

C'est le panneau/liste d'objectifs de la couche P0 (le tiroir de quêtes ouvert
depuis le HUD), pas la présentation P24 (lot `suite-bulle-sid-2`).

## Ce qu'il faut établir

1. **Quelle table le dessine** : la couche P0 est `19_000` (`hud.rs`). Repère
   les fiches du tiroir de quête (titre, ligne d'objectif, coche, compteur,
   séparateurs) et leurs `word[7]` d'animation.
2. **La géométrie** : ancre (`anchor`), `delta`, largeur de ligne, interligne,
   marge — la source `00553a9c` (layout des cases) et `0055e500` (fiche par
   fiche) donnent les rectangles ; compare-les à ce que le client pose
   aujourd'hui (`hud.rs`, `origin` / `anchor`).
3. **Les éléments manquants** : liste ce que la source dessine et que le client
   ne dessine pas (icône de type d'objectif, coche d'objectif accompli,
   compteur `x/y`, numéro d'étape, soulignement…). Pour chacun : fiche, planche,
   frame, rectangle. **S'ils ne sont pas sourcés, ne les ajoute pas** : liste-les
   en `UNKNOWNS` avec l'adresse où la source devrait se trouver.
4. **Le contenu textuel** : clés `.LANG` utilisées (`21_004` pour les libellés
   vus au lot 148) et leur ordre.

## Ce qu'il faut livrer

- l'agencement corrigé (ancres / deltas sourcés) et les éléments sourcés
  ajoutés, avec des tests déterministes sur des positions calculées ;
- la liste chiffrée de ce qui manque **sans source** (entrées `UNKNOWNS`).

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier ; 40 lignes de la zone
   utile, ou 40 instructions de désassemblage par tranche.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule) :
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/176-quete-objectifs.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre (ou après 15 échanges) : arrête, écris, commite,
   rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x55e500 --show --lines 60
python3 tools/cases.py --addr 0x553a9c --show --lines 40
python3 tools/resumes.py --query objectif | head -20
python3 tools/resumes.py --query quête | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (tables `19_000.bin`, `blobs/`, `lang/`).
Ghidra seulement s'il ne répond pas — `-noanalysis` obligatoire, `-readOnly`
sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-core/src/quests.rs` (si le calcul des objectifs y vit) ;
- un **nouveau** `research/176-quete-objectifs.md` ;
- `docs/progress/relais-quete-objectifs.md`.

**Interdits** : `crates/reborn-app/src/loading/quest.rs`, `intro.rs`,
`walkers.rs`, `village.rs`, `level_up.rs`, `market.rs`, `companion.rs`,
`ecran_demarrage.rs`, `loading.rs`, `crates/reborn-core/src/tutorial.rs`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`, `main.rs`.

## Livrables

1. `cargo test --locked -p reborn-app hud` pendant le travail.
2. Note `research/176-quete-objectifs.md` + `docs/progress/relais-quete-objectifs.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
