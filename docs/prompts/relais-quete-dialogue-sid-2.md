# Consigne · lot `quete-dialogue-sid-2` — le dialogue de Sid manque, P24 s'ouvre trop tôt

Worktree `agent/quete-dialogue-sid-2`, créé sur `main` = `f5184ec`. Tranche 1
ouverte. **Un seul bloc : ce qui se passe entre le niveau 2 et le clic sur la
bulle.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid.md` (75 lignes, lot **intégré**) et
`docs/progress/relais-suite-bulle-sid-2.md` (54 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `c4e8df8`)

> « Ça ne va pas : il manque la **fenêtre de dialogue avec Sid qui dit de
> cliquer**. Actuellement il y a directement **l'interface de commencement de
> quête** alors qu'elle doit apparaître **uniquement quand on clique sur la
> bulle** de quête. »

## État exact dans `main`

`crates/reborn-app/src/loading/hud.rs` :

- l. ~562 : au retour au village (`second.actor() == Some(0)` et une offre
  posée), le lot précédent ouvre **`self.show_quest(quest::OFFER_PHASE)`** —
  `OFFER_PHASE = Phase::Intro`, c'est-à-dire le **panneau P24** (nom de quête,
  texte, bouton). D'où « l'interface de commencement de quête » qui s'affiche
  toute seule ;
- l. ~1214 : le clic sur la bulle appelle `show_quest(quest::CLICK_PHASE)`
  (`Phase::Tasks`).

**Ce qu'il faut, d'après le propriétaire** :

1. au retour au village : une **fenêtre de dialogue** (Sid parle, dit de
   cliquer sur la quête) — pas le panneau P24 ;
2. le panneau P24 ne s'ouvre **que** sur le clic de la bulle ;
3. Sid reste immobile pendant ce temps (déjà en place : `resumed_actor`,
   ne pas y toucher).

## Ce qu'il faut établir

1. **Quel dialogue, quelle clé** : quelle est la réplique de Sid à ce moment
   (`006c7be0` → `006c89b0` ? une file de `SecondScreen` ? `Quest_Intro_*` de
   `21_003` ? un texte de `22.pak_*` ?). Cherche dans le cache du propriétaire
   (hors dépôt) une clé dont le texte parle de cliquer sur la quête, et remonte
   à l'adresse qui l'affiche. Donne la clé et la source.
2. **Quel écran la dessine** : `intro::Dialogue` (P55), `SecondScreen`
   (`shows_lines`, `second.draw`), ou un panneau. Dis lequel, avec l'adresse.
3. **La phase de P24 au clic** : `Phase::Intro` ou `Phase::Tasks` ? Le lot
   précédent avait mis `Intro` à l'ouverture automatique et `Tasks` au clic ;
   maintenant que l'ouverture automatique disparaît, rétablis la phase que le
   binaire utilise **au clic sur la bulle** (`0071f160` → `006c89b0(…, 1, 0)`),
   et cite l'adresse.

## Ce qu'il faut livrer

- le **dialogue** au retour au village (texte sourcé, portrait de Sid comme
  dans le rendu de dialogue existant), sans ouvrir P24 ;
- P24 ouvert **seulement** au clic de la bulle ;
- Sid immobile pendant le dialogue ;
- tests déterministes : retour au village → dialogue ouvert et **pas** de
  panneau ; clic sur la bulle → panneau ouvert dans la bonne phase ;
- si le texte ou l'écran n'est pas sourçable : ne rien inventer, `UNKNOWNS`
  chiffré.

⚠️ `hud.rs`, `quest.rs`, `intro.rs` sont partagés avec d'autres lots (barre du
HUD, objectifs) : modifications **localisées**, commits par responsabilité,
zones touchées citées dans le relais.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/189-quete-dialogue-sid-2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x6c7be0 --show --lines 40
python3 tools/cases.py --addr 0x6c89b0 --show --lines 40
python3 tools/cases.py --addr 0x71f160 --show --lines 40
python3 tools/resumes.py --query dialogue | head -20
ls /var/tmp/reborn-p55.qVWSpREh/lang/
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/quest.rs` ;
- `crates/reborn-app/src/loading/intro.rs` ;
- un **nouveau** `research/189-quete-dialogue-sid-2.md` ;
- `docs/progress/relais-quete-dialogue-sid-2.md`.

**Interdits** : `village.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml` / `Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`
(liste les entrées dans ton relais), `docs/progress/board.md`,
`docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app quest` et `story` pendant le travail.
2. Note `research/189-quete-dialogue-sid-2.md` + `docs/progress/relais-quete-dialogue-sid-2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
