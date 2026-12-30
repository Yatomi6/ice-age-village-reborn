# Consigne · lot `v2-ombres` — l'ombre des oiseaux

Worktree `agent/v2-ombres`. Tranche 1 ouverte. **Un seul écart : V4** (nouvelle
ligne de [`ecarts-tutoriel.md`](../progress/ecarts-tutoriel.md)).

Travaille en français. Lis `AGENTS.md` (règles absolues),
[V2-oiseaux](../evidence/V2-oiseaux.md), `research/112-v2-oiseaux.md`
(numéro à vérifier dans `research/`), puis `relais-v2-oiseaux.md` et
`crates/reborn-app/src/loading/birds.rs`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Il faut **ajouter l'ombre des oiseaux**. »

Aujourd'hui les oiseaux volent (lot V2, validé) mais **aucune ombre** ne les
suit au sol.

## Ce qui est établi pour V2

- **Critter** : vtable `01933f40`, RTTI `7Critter` ;
- `00713788` = déplacement, `00713e40` = clé, **`00713b44` = dessin** ;
- planche `602`, échelle `0,5`.

## Ce qu'il faut établir

1. **L'ombre existe-t-elle dans le binaire ?** Cherche dans `00713b44` (et son
   voisinage, `00713788`) un **second dessin** — souvent un sprite à plat posé
   sur la grille sous l'oiseau, à une hauteur fixes (`+0x240/+0x244` projeté
   puis décalé).
2. **La planche et la frame** de l'ombre (probablement une frame de la même
   planche 602, ou une planche d'ombre générique type `45_0xx`).
3. **Sa position** : la projection de la case de l'oiseau au sol, l'écart
   vertical avec l'oiseau (l'ombre ne bouge pas avec l'altitude du vol — ou
   si, à vérifier).
4. **Son ordre de dessin** : sous l'oiseau, mais au-dessus du terrain ; et son
   éventuel échelle / opacité.
5. Si le binaire **ne dessine aucune ombre** : le dis-le et rien n'est codé.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais
   plus de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier ; 40 lignes de la zone
   utile, ou 40 instructions de désassemblage par tranche.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/159-v2-ombres.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre (ou après 15 échanges) : arrête, écris, commite,
   rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x713b44 --show --lines 120
python3 tools/cases.py --addr 0x713788 --show --lines 120
python3 tools/resumes.py --query oiseau
python3 tools/correspondance.py --lookup 0x713b44
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/birds.rs`,
`research/159-v2-ombres.md`,
`docs/progress/relais-v2-ombres.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`market.rs`, `coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe (ombre sous l'oiseau, position liée à la case),
note `research/159-v2-ombres.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
