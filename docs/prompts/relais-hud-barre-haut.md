# Consigne · lot `hud-barre-haut` — la barre supérieure du HUD (XP, ressources)

Worktree `agent/hud-barre-haut`, créé sur `main` = `2cfb9fde`. Tranche 1
ouverte. **Un seul écart : V5.**

Travaille en français. Lis `AGENTS.md`, `docs/evidence/B3-soldes.md` (30 lignes)
et l'en-tête de `crates/reborn-app/src/loading/hud.rs` (lignes 1–60).
`UNKNOWNS` U029 décrit le trou.

## Le retour du propriétaire (essai du 30 décembre)

> « le HUD de la **barre du haut** avec XP, ressources etc. doit être visible à
> un moment dans le tuto : **après l'achat du paresseux**, **après la montée au
> niveau deux**. »

Aujourd'hui la barre supérieure n'apparaît **jamais** : `Habitat` ne charge que
8 fiches de `19_000` (P0), et `hud.rs` ne dessine pas la barre complète.

## Ce qui est déjà établi

- La barre est la **fiche 134** (`24_004`, frame **444**) et les fiches
  **135..137** (`docs/evidence/B3-soldes.md`) ; `UI+848 = 50` ;
  `004db9fc` initialise `UI+0x1140` à `−1`, l'appui y écrit `3`.
- Le portefeuille du profil neuf est initialisé par `0080834c` : `5000` et `20`.
- Les conditions d'affichage sont recalculées par `FUN_005e0850` et
  `FUN_005540c4` ; les drapeaux `UI+0xa33`, `UI+0xa36`, `UI+0xa34` sont posés
  par `FUN_0048c6b4` (recherche 79 §, `UNKNOWNS` U029).

## Ce qu'il faut établir

1. **Qui allume la barre** : la condition exacte qui fait apparaître les fiches
   `134..137` — champ du profil (niveau ? achat effectué ?), drapeau `UI+0xa33`
   / `UI+0xa36`, ou étape de quête. Donne l'adresse et la comparaison.
2. **Quand** : le propriétaire dit « après l'achat du paresseux » et « après la
   montée au niveau 2 » — recoupe cette observation avec la condition trouvée
   (elles ne sont pas contradictoires si la barre apparaît avec le passage au
   niveau 2 qui suit l'achat).
3. **Ce qu'elle contient** : fiches, frames, champs (niveau, XP, pièces,
   gemmes, VIP, avatar…), et les clés `.LANG` / formats (`00730534` pour les
   montants). Ne dessine que ce qui est sourcé ; liste le reste en `UNKNOWNS`.

## Ce qu'il faut livrer

La barre dessinée **au bon moment**, avec la source de la condition, un test
déterministe (profil avant/après la condition : barre absente / présente ;
fiches et positions calculées) — et **aucun** élément ajouté sans source.

⚠️ D'autres lots écrivent `hud.rs` (quête, objectifs) : reste **localisé**, un
commit par responsabilité, et signale les zones touchées dans ton relais.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/183-hud-barre-haut.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x5e0850 --show --lines 60
python3 tools/cases.py --addr 0x5540c4 --show --lines 60
python3 tools/resumes.py --query HUD | head -20
python3 tools/resumes.py --query niveau | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- un **nouveau** `research/183-hud-barre-haut.md` ;
- `docs/progress/relais-hud-barre-haut.md`.

**Interdits** : `village.rs`, `quest.rs`, `intro.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app hud` pendant le travail.
2. Note `research/183-hud-barre-haut.md` + `docs/progress/relais-hud-barre-haut.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
