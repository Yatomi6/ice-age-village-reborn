# Consigne · lot `tuto-avancement-3` — câbler les quêtes au client et faire avancer le tuto

Worktree `agent/tuto-avancement-3`, créé sur `main` = `12442c7`. Tranche 1
ouverte. **Un seul point : que la suite du tutoriel avance vraiment.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-avancement-2.md` (25 lignes, lot intégré) et
`research/178-tuto-avancement-2.md` (15 lignes). Ne relis pas 80 ni 148.

## Le retour du propriétaire

> « il faut que ça avance sur la suite du tuto, que ça **fasse les liens** etc. »

Le lot précédent a décodé les **tâches de reproduction** et la validation
(`QuestLog` : mode `f0`, seuil `c`, événements 10 et 11). Ce qui manque, ce sont
les **liens** : le client n'utilise pas `reborn_core::QuestLog`.

Vérifié ici :

```
grep -rn "QuestLog" crates/reborn-app/src/   → aucun résultat
```

`hud.rs` (l. 101, 304) et `quest.rs` (l. 39, 405) lisent les définitions avec
`reborn_formats::quests::parse_quests` / `parse_tasks` et **ne tiennent aucun
état** : P8 affiche ses valeurs initiales, aucune tâche ne se valide, rien ne
succède à la quête de la bulle.

## Ce qu'il faut faire — les liens, dans cet ordre

1. **Un `QuestLog` dans le client** : le construire depuis les mêmes tables
   (`21_003` / `21_004` déjà chargées) et le garder à côté de la couche P0
   (`hud.rs`) au lieu des `Vec<QuestDef>` nus.
2. **Accepter** : le bouton d'acceptation de P24 (`004e5064` → P8, établi au lot
   `suite-bulle-sid-2`) appelle `QuestLog::accept(nom, now)`.
3. **Émettre les événements réels** : achat du bébé, installation/placement de
   l'habitat, collecte — les points d'appel existent déjà dans le client
   (`village.rs` / `hud.rs`) ; branche-les sur `on_placed`, `on_collected`,
   `on_coins`, `on_entity_event`, `on_absolute_event`, `on_increment_event`,
   selon ce que la définition de la tâche demande (`21_004`, décode le champ
   d'événement avant de choisir la méthode).
4. **Relire les statuts** : P8, P24 et la liste d'objectifs lisent
   `is_task_done`, `remaining_tasks`, `active_def` au lieu de valeurs fixes.
5. **Passer à la suite** : quand la quête est complétée, `ensure_active_status`
   puis la quête suivante porte la bulle (`quest.rs`, `carrier`). Si la source
   ne dit pas quelle définition suit, **ne l'invente pas** : liste la question
   au propriétaire (ci-dessous).

⚠️ Fichiers partagés : d'autres lots écrivent `hud.rs` et `quest.rs`. Fais des
modifications **localisées**, commit par responsabilité, et signale dans ton
relais les zones touchées — l'intégrateur fusionnera.

## Questions au propriétaire (à recopier telles quelles dans ton relais)

Reprends les quatre du relais précédent, complétées si tu en trouves d'autres :

1. Après acceptation dans P24, quel bouton de P8 mène à l'achat du bébé ?
2. Après achat, où apparaît le premier compteur validé ?
3. Après installation, quel panneau apparaît en premier et après quel délai ?
4. Après la récompense, qui porte la prochaine bulle ?

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/180-tuto-avancement-3.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

- `crates/reborn-core/src/quests.rs` ;
- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/quest.rs` ;
- un **nouveau** `research/180-tuto-avancement-3.md` ;
- `docs/progress/relais-tuto-avancement-3.md`.

**Interdits** : `crates/reborn-app/src/loading/village.rs`, `walkers.rs`,
`intro.rs`, `level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`,
`ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/src/tutorial.rs`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.
Si un de ces fichiers doit changer, décris-le en trois lignes dans ton relais.

## Livrables

1. `cargo test --locked -p reborn-core quests` et
   `cargo test --locked -p reborn-app quest` pendant le travail.
2. Tests déterministes : acceptation → tâche validée par un achat → statut
   relu par P8 → quête suivante active.
3. Note `research/180-tuto-avancement-3.md` + `docs/progress/relais-tuto-avancement-3.md`.
4. **`./dev check`** une seule fois, à la fin.
5. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
