# Consigne · lot `pose-croix-annulation` — H2 : la croix d'annulation de la pose guidée

Worktree `agent/pose-croix-annulation`, créé sur `main` = `e420347`. Tranche 1
ouverte. **Un seul écart : H2.**

Travaille en français. Lis `AGENTS.md` et `docs/evidence/H2-croix.md` (30
lignes). Détail si besoin : `research/81-marche-placement.md`, `85-effets.md`,
`97-pose-habitat.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « La **croix d'annulation** est indisponible pendant la pose guidée. »

## Point de départ (rien n'est encore établi)

- La **fiche**, la **condition de visibilité** et la **zone cliquable** de cette
  croix ne sont pas connues.
- `81-marche-placement.md` note seulement que `004d1394` annule `UI+11ff5` — ce
  qui ne prouve pas le solde.
- Le circuit de pose complet : `004d68c0`, `00498d84`, `004da8c4`, `00531dc4`,
  `0065d4f0`. Commence par là.

## Ce qu'il faut établir, séparément

1. **Visibilité** : quelle condition masque la croix pendant la pose guidée
   (cherche l'écriture du champ — `python3 tools/cases.py --dossier 0x…` — puis
   ses appelants).
2. **Zone cliquable** : **indépendante** de la visibilité — une croix invisible
   mais cliquable reste un défaut. Donne le test d'appui et son rectangle.
3. **L'état inverse** : la **pose libre**, où la croix doit être disponible.
4. **Le dessin** : fiche, planche, frame, position (déborde-t-elle du panneau ?)
   et ordre de dessin.

## Ce qu'il faut livrer

Le correctif sourcé (visibilité et/ou zone cliquable), avec un test déterministe
pour les deux états (pose guidée, pose libre). Ce qui n'est pas établi reste en
`UNKNOWNS` — aucune valeur inventée.

⚠️ Ne casse pas : la pose guidée et son aperçu, la pose libre, la croix de la
boutique (écart B7, autre fichier), les acteurs et la grille.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/197-pose-croix-annulation.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4d1394 --show --lines 40
python3 tools/cases.py --addr 0x498d84 --show --lines 40
python3 tools/--help 2>/dev/null | head
python3 tools/resumes.py --query annulation | head -20
python3 tools/resumes.py --query pose | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/197-pose-croix-annulation.md` ;
- `docs/progress/relais-pose-croix-annulation.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**` (décris le besoin dans ton relais),
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ `village.rs` est partagé avec plusieurs lots (marche, caméra, océan) :
modification **localisée**, commits par responsabilité, zones touchées citées
dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/197-pose-croix-annulation.md` + `docs/progress/relais-pose-croix-annulation.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
