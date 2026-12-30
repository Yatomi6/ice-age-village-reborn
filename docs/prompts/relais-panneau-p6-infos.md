# Consigne · lot `panneau-p6-infos` — P6 : vignette, rendement, temps de production

Worktree `agent/panneau-p6-infos`, créé sur `main` = `86b8efb`. Tranche 1
ouverte. **Un seul panneau : P6 (recherche d'un compagnon).** Trois écarts d'un
coup : **P1**, **P2**, **P3**.

Travaille en français. Lis `AGENTS.md`, `docs/evidence/P1-vignette.md`,
`P2-rendement.md`, `P3-temps.md` (chacun ~15 lignes) puis `research/88-p6.md`
seulement pour la chaîne d'appels de P6.

## Le retour du propriétaire (essai du 30 décembre)

> 1. « Le panneau de recherche d'un compagnon doit afficher la **vignette de
>    l'animal** » (P1).
> 2. « Le **rendement** de l'habitat doit être affiché » (P2).
> 3. « Le **temps de production** doit être affiché » (P3).

## Ce qui est déjà établi (ne pas refaire)

- P6 est ouvert par le clic sur l'habitat ; la sélection écrit `UI+0x1140`
  (`3` à l'appui, `−1` à l'initiative de `004db9fc`).
- `004951e8` lit le mot modèle `+30` ; `0049535c` / `004953fc` prennent
  l'entrée 0 de la table relative `01658824` sur le profil accepté par le
  tutoriel ; le renvoi vers la boutique (`004951e8` → `0062c6fc`) trouve
  `ani_sloth` dans `UI+0xff0..+0xff8`.
- Le format des durées existe déjà dans `coin_price.rs` : réutilise-le, ne
  duplique pas un format inventé.

## Ce qu'il faut établir, puis dessiner

1. **P1 — la vignette** : le modèle et la frame dans le contexte de la
   sélection. Piste : `004c0630`, `004c077c`, `004c080c` et le champ modèle déjà
   lu par `004951e8`.
2. **P2 — le rendement** : la source du nombre (champ du modèle d'animal, de
   l'habitat, ou calcul), son **unité** réelle (par heure ? par cycle ?) et la
   **clé `.LANG`** du libellé. Aucun repli anglais ni texte inventé (U017).
3. **P3 — le temps de production** : origine du temps, **unité** (s / ms / min),
   format localisé (celui de `coin_price.rs`) et **fréquence de rafraîchissement**
   — un temps figé à l'ouverture n'est pas conforme : établis comment l'original
   met à jour P6 et teste les deux états (compagnon sélectionné, puis autre
   sélection).

Livre chaque point séparément : source (adresse, table, clé), puis dessin +
test déterministe. **Ce qui n'est pas sourçable reste en `UNKNOWNS`** —
n'affiche aucune valeur par défaut.

⚠️ Ne casse pas : l'ouverture de P6, la sélection (`UI+0x1140`), le renvoi vers
la boutique, l'achat, la pose, la famille.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/194-panneau-p6-infos.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4c0630 --show --lines 40
python3 tools/cases.py --addr 0x4c077c --show --lines 40
python3 tools/cases.py --addr 0x4951e8 --show --lines 40
python3 tools/resumes.py --query compagnon | head -20
python3 tools/resumes.py --query rendement | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (tables `19_*.bin`, `lang/`).

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/companion.rs` ;
- `crates/reborn-core/src/breeding.rs` (si le calcul du rendement y vit) ;
- un **nouveau** `research/194-panneau-p6-infos.md` ;
- `docs/progress/relais-panneau-p6-infos.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/src/{tutorial,quests,village,anim,progression,shop,audio}.rs`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app companion` pendant le travail.
2. Note `research/194-panneau-p6-infos.md` + `docs/progress/relais-panneau-p6-infos.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
