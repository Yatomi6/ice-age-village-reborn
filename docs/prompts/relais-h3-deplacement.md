# Consigne · lot `h3-deplacement` — déplacer l'habitat où l'on veut pendant le tutoriel

Worktree `agent/h3-deplacement`. Tranche 1 ouverte. **Un seul écart : H3**
(nouvelle ligne de [`ecarts-tutoriel.md`](../progress/ecarts-tutoriel.md)).

Travaille en français. Lis `AGENTS.md` (règles absolues),
[H1-pose](../evidence/H1-pose.md), [H2-croix](../evidence/H2-croix.md),
`research/128-h2-croix.md`, `research/127-h1-emplacement.md`, puis `relais-h1-emplacement-4.md` et
`relais-pose-habitat.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Il devrait être possible de **déplacer la position de l'habitat dans le
> tutoriel pour le mettre où l'on veut**. »

Aujourd'hui, en pose guidée (`UI+a30 == 0`), l'habitat n'est posable qu'à la
case imposée (`(4, 7)` depuis le lot `h1-emplacement-4`). Le propriétaire veut
pouvoir **choisir la case** — comme en pose libre.

## Ce qu'il faut établir

1. **Le geste** : dans la pose guidée, le binaire accepte-t-il un
   **glisser** (drag) ou un **clic** sur une autre case ? Cherche la boucle de
   la pose (`006e21f8`, `0073b768`, `0070f130`, `0070bdd0`) et la condition qui
   restreint la case.
2. **La restriction** : est-elle réellement dans le binaire, ou est-ce notre
   client qui l'a ajoutée ? Cherche le test qui compare la case à la case
   proposée. **Si le binaire ne restreint rien**, retire la restriction chez
   nous et documente-le.
3. **La confirmation** : la case proposée (`(4, 7)`) reste-t-elle l'emplacement
   **initial** (l'aperçu au centre de l'écran), et le joueur peut la déplacer
   ensuite ? Où se met l'aperçu (le fantôme / la croix) quand on bouge ?
4. **Le cas du tutoriel** : la quête attend une pose sur une case précise —
   que se passe-t-il si le joueur pose ailleurs ? (validation acceptée, quête
   avancée ?) Vérifie par le code.

## Ce qu'il faut livrer

Le déplacement possible pendant la pose guidée, avec la source qui le justifie
(ou la preuve que le binaire l'empêchait déjà — dans ce cas, dis-le et ne
change rien). Test déterministe : pose possible sur une case autre que
`(4, 7)`.

⚠️ Ne casse rien de validé : les acteurs (Sid / Manny), la croix H2 (H2 est
validée) et la case `(4, 7)` comme **emplacement initial**.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais
   plus de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier ; 40 lignes de la zone
   utile, ou 40 instructions de désassemblage par tranche.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/158-h3-deplacement.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre (ou après 15 échanges) : arrête, écris, commite,
   rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x70bdd0 --show --lines 120
python3 tools/cases.py --addr 0x73b768 --show
python3 tools/cases.py --addr 0x6e21f8 --show --lines 120
python3 tools/resumes.py --query pose
python3 tools/correspondance.py --lookup 0x70bdd0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`,
`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-core/src/tutorial.rs`,
`research/158-h3-deplacement.md`,
`docs/progress/relais-h3-deplacement.md`.

**Interdits** : `loading/intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `quest.rs`, `walkers.rs`, `birds.rs`,
`crates/reborn-core/src/{quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'à la pose de l'habitat dans le tutoriel.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes, note `research/158-h3-deplacement.md`, fichier
de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
