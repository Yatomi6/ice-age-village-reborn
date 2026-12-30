# Consigne · lot `tuto-avancement-2` — la suite du tuto, par la quête et non par la file

Worktree `agent/tuto-avancement-2`, créé sur `main` = `341c05d`. Tranche 1
ouverte. **Un seul point, mais une autre porte d'entrée.**

Travaille en français. Lis `AGENTS.md`, puis
`crates/reborn-core/src/tutorial.rs` (lignes 1–70) et
`docs/progress/relais-suite-bulle-sid-2.md` (54 lignes).

## Le constat du lot précédent (à ne pas refaire)

`tuto-avancement` a conclu, sans rien commiter : `Stage::Exhausted` refuse tout
événement (`expected()` rend `None`) et **la suite ne se lit pas dans la file
`006f9fc8`**. Cette file est donc close : ne l'étends pas, ne la renomme pas.

## Le retour du propriétaire

> Le tutoriel s'arrête après le niveau 2 : la bulle de quête apparaît sur Sid,
> P24 s'ouvre, P8 affiche ses deux tâches — **et plus rien n'avance ensuite.**

Le propriétaire demande que le tutoriel **avance**.

## Nouvelle porte d'entrée : le côté quête

`006f9fc8` est la file de **première ouverture** (Tools → Shop → Market →
Placement → Habitat → Animal). Ce qui se joue **après** (niveau 2, bulle,
P24, P8, tâches de quête) n'est pas cette file : c'est le **système de quêtes**.

À instruire, dans cet ordre :

1. **La définition des quêtes** : tables `21_003` (titres/corps) et `21_004`
   (libellés de tâches), déjà lues au lot `suite-bulle-sid-2` ; le champ `+0x52`
   de la définition (quête en attente) et `+0x104` (porteur) que `0071eae8`
   utilise. Quelle quête suit celle de la bulle ? Quel champ la marque
   « donnée / acceptée / terminée » ?
2. **Qui fait avancer** : `004951e8` (après Shop), `0062c6fc` (trouve l'offre
   `UI+0xff0..+0xff8`), `0050bf6c` cases `0x32/0x33`, `005f1edc` (page/curseur),
   `004e7784` (file après P11). Cite l'adresse qui passe une tâche à « faite »
   et celle qui ouvre la quête suivante.
3. **L'état sauvegardé** : `IceAgeMap` / le profil porte-t-il le compteur de
   quête (champ d'en-tête) ? Si oui, le client peut-il déjà le lire ?
4. **Implémente le plus petit pas suivant sourcé** (une transition, une
   ouverture d'écran) avec un test déterministe. Un pas vaut mieux que zéro.

**Si aucune source ne donne la suite** : ne code rien, mais rends un livrable
utile — la **liste numérotée des questions à poser au propriétaire** sur ce que
montre l'original, dans l'ordre exact (par exemple : « après avoir cliqué le
bouton d'acceptation de P8, quel écran apparaît et dans quel délai ? », « les
deux tâches s'affichent-elles dans la liste d'objectifs du HUD ? »). Trois à six
questions max, formulées pour qu'une réponse courte suffise. C'est ce que
l'intégrateur transmettra.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier ; 40 lignes de la zone
   utile, ou 40 instructions de désassemblage par tranche.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule) :
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/178-tuto-avancement-2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre (ou après 15 échanges) : arrête, écris, commite,
   rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x6f9fc8 --show --lines 40
python3 tools/cases.py --addr 0x4951e8 --show --lines 60
python3 tools/cases.py --addr 0x62c6fc --show --lines 60
python3 tools/cases.py --addr 0x50bf6c --show --lines 60
python3 tools/resumes.py --query quête | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-core/src/tutorial.rs` ;
- `crates/reborn-core/src/quests.rs` ;
- un **nouveau** `research/178-tuto-avancement-2.md` ;
- `docs/progress/relais-tuto-avancement-2.md`.

**Interdits** (d'autres lots y écrivent en même temps) :
`crates/reborn-app/src/loading/*.rs` et `loading.rs`, `main.rs`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-core` pendant le travail.
2. Note `research/178-tuto-avancement-2.md` + `docs/progress/relais-tuto-avancement-2.md`
   (avec les questions au propriétaire s'il y a lieu).
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
