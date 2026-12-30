# Consigne · lot `tuto-guidage-niveau2` — après GO, la caméra va à l'habitat du paresseux

Worktree `agent/tuto-guidage-niveau2`, créé sur `main` = `64dc35c`. Tranche 1
ouverte. **Un seul point : le guidage après le bouton GO de P8.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-avancement-3.md` (70 lignes, lot **intégré**) et
`research/180-tuto-avancement-3.md` (46 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `88ea62a`)

> « Rien ne se passe à l'appui du bouton **GO**, ni quand on ferme l'interface
> de la quête, alors que **la caméra devrait se diriger sur l'habitat des
> paresseux** pour ensuite faire acheter le bébé. »

Le lot précédent a bien câblé P8 : accepter P24, lire les compteurs, fermer P8
sur le bouton. Mais il conclut lui-même : « P8 se ferme et les deux compteurs
restent à zéro **sans action de nurserie** », et « **Vérifier le guidage du
joueur après `004e6018`** ».

## Ce qu'il faut établir, puis implémenter

1. **Ce que fait `004e6018`** (branche particulière de `Breeding1` qui renvoie
   au village, fiches 19/20 de `006ce860`/`006cd734`) : écrit-il une **ancre de
   caméra** (pan) sur l'habitat du paresseux ? Quelle case / quel point ? Cite
   l'adresse et la valeur. Compare avec `Pan` de `village.rs` et
   `quest::FOCUS_LIFT` (V7, en cours dans un autre lot : ne touche pas au
   `focus_story_actor`).
2. **La fermeture de l'interface de quête** (croix de P8) : le binaire
   déclenche-t-il le même guidage ? Si oui, la même ancre doit être posée.
3. **La suite** : après le recentrage, quel écran/quelle étape suit pour
   **acheter le bébé** ? `U010` (sortie de nurserie) dit ce qui manque :
   construction de `Baby` depuis la sélection, validation du prix, transfert
   confirmé dans la famille — « aucun appel client à `adopt` ». Établis l'écran
   d'entrée (nurserie, `P13` ? `0080…` ?) et le point d'appel.
4. **Implémente le plus petit pas sourcé** : au minimum l'ancre de caméra vers
   l'habitat du paresseux sur GO **et** sur fermeture, testée en unitaire
   (centre attendu). Si la chaîne vers la nurserie est sourçable, va jusqu'au
   début de l'achat ; sinon liste précisément ce qui manque (adresse, fonction
   absente du dump) en `UNKNOWNS`.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/186-tuto-guidage-niveau2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4e6018 --show --lines 60
python3 tools/cases.py --addr 0x6cd734 --show --lines 40
python3 tools/resumes.py --query nurserie | head -20
python3 tools/resumes.py --query caméra | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/quest.rs` ;
- un **nouveau** `research/186-tuto-guidage-niveau2.md` ;
- `docs/progress/relais-tuto-guidage-niveau2.md`.

**Interdits** : `intro.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**` (décris le besoin en trois lignes dans ton relais),
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ Ces trois fichiers sont partagés avec d'autres lots (quête, HUD, caméra) :
modifications **localisées**, commits par responsabilité, zones touchées citées
dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app loading::` pendant le travail.
2. Note `research/186-tuto-guidage-niveau2.md` + `docs/progress/relais-tuto-guidage-niveau2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
