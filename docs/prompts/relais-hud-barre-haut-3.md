# Consigne · lot `hud-barre-haut-3` — le HUD au niveau 2 : présent quand il faut, et ressemblant

Worktree `agent/hud-barre-haut-3`, créé sur `main` = `df801d0`. Tranche 1
ouverte. **Un seul point : le HUD de P0 (barre supérieure et ses éléments).**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut-2.md` (77 lignes, lot **intégré**) et
`research/188-hud-barre-haut-2.md` (88 lignes). Résumés de 183 et 183-bis :
`relais-hud-barre-haut.md`.

## Le retour du propriétaire (essai du 30 décembre, après `d51749c`)

> « C'est très mauvais là : **les HUD ne sont toujours pas présents quand il
> faut**, et **j'en ai vu un qui ne ressemble à rien**. »

Deux symptômes : (a) des éléments de HUD qui devraient être là ne le sont
toujours pas ; (b) un élément visible ne ressemble à rien.

## Ce qui vient d'être fait

La porte `draws_p0_layer` accepte maintenant `Stage::Exhausted` : la couche P0
est peinte après la file du tutoriel, et la **barre supérieure** (19_000 fiches
**0, 1, 3**) est atteinte au niveau 2 (`bar_visible(level)`, `FUN_004b4e48`).
Son contenu actuel : le **fond** `24_004` frame **539** en `(441, 0)` et **deux
champs** `28_001` frame **35** en `(619, 35)` et `(802, 35)` — **sans aucun
texte ni montant** (les lecteurs n'étaient pas identifiés) et sans
XP / niveau / nom / VIP / avatar.

**D'où le « ne ressemble à rien » probable** : un fond de barre et deux cadres
de champs vides. Vérifie-le et tranche.

## Ce qu'il faut établir, puis corriger

1. **La liste exacte des éléments de P0 visibles au niveau 2, selon la source** :
   `FUN_004b4ba0` (bits de `UI+0x8e0`, filtrés par `FUN_004b4e48`), le terme
   `UI+0xa33 == 0` **non modélisé**, et les fiches de `19_000` correspondantes.
   Donne la liste `fiche → élément`, et dis pour chacune si le client la dessine
   aujourd'hui.
2. **Le contenu de la barre** : identifie les **lecteurs de texte** des fiches 1
   et 3 (`28_001` frame 35) — qui écrit le tampon affiché, et remonte au
   portefeuille du profil (`0080834c` : 5000 / 20). C'est le point qui rend la
   barre « ressemblante ». Ajoute aussi ce qui est sourcé (niveau, XP) si une
   fiche de `19_000` les porte ; sinon `UNKNOWNS` chiffré.
3. **Les autres éléments manquants** du HUD au niveau 2 (colonne d'actions,
   badge de quête, avatar, VIP…) : pour chacun, la source et l'état du client.
   Dessine ce qui est sourcé, liste le reste.
4. **Zones tactiles** (fiches 2 et 4, 149 × 20) : aucun traitement aujourd'hui.
   Établis le gestionnaire d'appui si la source le donne ; sinon `UNKNOWNS`.

⚠️ Ne casse pas ce qui marche : P0 reste peinte **sous** le panneau 0xb, le
dialogue de quête, la marche, la caméra, la barre reste absente au niveau 1.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/192-hud-barre-haut-3.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4b4ba0 --show --lines 60
python3 tools/cases.py --addr 0x4b4e48 --show --lines 40
python3 tools/resumes.py --query HUD | head -20
python3 tools/resumes.py --query barre | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (tables `19_000.bin`, `lang/`, `blobs/`).

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- un **nouveau** `research/192-hud-barre-haut-3.md` ;
- `docs/progress/relais-hud-barre-haut-3.md`.

**Interdits** : `village.rs`, `quest.rs`, `intro.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ `hud.rs` est partagé avec d'autres lots (quête, objectifs) : modifications
**localisées**, commits par responsabilité, zones touchées citées dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app hud` pendant le travail.
2. Note `research/192-hud-barre-haut-3.md` + `docs/progress/relais-hud-barre-haut-3.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
