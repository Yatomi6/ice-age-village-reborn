# Consigne · lot `quete-dialogue-sid` — Sid immobile et sa fenêtre « clique sur la quête »

Worktree `agent/quete-dialogue-sid`, créé sur `main` = `ec41aab`. Tranche 1
ouverte. **Un seul bloc : le dialogue de quête du niveau 2.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-bulle-sid-3.md` (62 lignes, lot intégré) et
`docs/progress/relais-suite-bulle-sid-2.md` (54 lignes). Ne relis pas 148/175.

## Le retour du propriétaire (essai du 30 décembre)

> 1. « **Sid est immobile** quand il faut cliquer sur la quête, après le
>    niveau 2. »
> 2. « il manque la **fenêtre de dialogue de Sid** pour dire de **cliquer sur
>    cette quête**. »

Écarts correspondants : **V6** et le point 2 de `ecarts-tutoriel.md`.

## Ce qui est déjà en place (à vérifier, pas à croire)

- `crates/reborn-app/src/loading/hud.rs` : `show_quest(quest::Phase::Intro)`
  existe (l. ~924) et construit le dialogue `Quest_Intro_*` (`006c89b0`,
  texte dans `21_003`), mais il n'est appelé **que sur clic** sur la bulle
  (l. ~1073).
- `crates/reborn-app/src/loading/village.rs` (l. ~1525) : chaque image,
  `herd.activate(offer.actor, now)` réactive le porteur quand une offre est
  posée — c'est ce qui **fait repartir Sid** alors qu'il vient d'être arrêté
  par `006f611c` → `00499958`.
- Le relais `quete-bulle-sid-3` §« À appliquer » le dit déjà : le porteur doit
  **rester arrêté pendant la fenêtre de dialogue**, et le dialogue de la quête
  doit s'ouvrir **au moment de l'offre** (`006c7be0` → `006c89b0`, branche
  `006c750c`), pas seulement au clic.

## Ce qu'il faut faire

1. **Ouvrir le dialogue à l'offre** : dans `hud.rs`, appeler
   `show_quest(quest::Phase::Intro)` au moment où l'offre de quête est posée
   (là où `quest_offer` est écrit), avec la source qui le justifie
   (`006c7be0`/`006c750c`/`006c89b0`). Le clic sur la bulle doit continuer de
   fonctionner comme aujourd'hui (`0071f160`).
2. **Sid reste arrêté** : dans `village.rs`, ne plus réactiver le porteur tant
   que la fenêtre de dialogue est ouverte (ou tant que l'offre est "à cliquer").
   Cite l'adresse qui arrête le porteur (`00499958`) et la condition de reprise
   du binaire. Ne casse pas la marche après le dialogue.
3. **Le texte** : confirme que le libellé affiché dans le dialogue est bien la
   clé `Quest_Intro_*` de `21_003` (langue du profil), et non un texte en dur.
4. **Ordre** : dialogue → clic/bouton → P24/P8 (déjà en place). Vérifie que
   l'ordre reste celui du binaire.

Tests déterministes attendus :
- offre posée → dialogue ouvert sans clic ;
- pendant le dialogue, le porteur ne bouge pas (position et direction
  inchangées après `update`) ;
- après fermeture, la marche reprend.

⚠️ Fichiers partagés (`hud.rs`, `village.rs`) : d'autres lots y écrivent aussi.
Modifications **localisées**, commits par responsabilité, et signale les zones
touchées dans ton relais.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/182-quete-dialogue-sid.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x6c7be0 --show --lines 40
python3 tools/cases.py --addr 0x6c89b0 --show --lines 40
python3 tools/cases.py --addr 0x6f611c --show --lines 40
python3 tools/resumes.py --query quête | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/village.rs` ;
- `crates/reborn-app/src/loading/quest.rs` ;
- `crates/reborn-app/src/loading/intro.rs` (si le dialogue y vit) ;
- un **nouveau** `research/182-quete-dialogue-sid.md` ;
- `docs/progress/relais-quete-dialogue-sid.md`.

**Interdits** : `walkers.rs`, `level_up.rs`, `market.rs`, `companion.rs`,
`birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml` / `Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`
(liste les entrées dans ton relais), `docs/progress/board.md`,
`docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app quest` et `story` pendant le travail.
2. Note `research/182-quete-dialogue-sid.md` + `docs/progress/relais-quete-dialogue-sid.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
