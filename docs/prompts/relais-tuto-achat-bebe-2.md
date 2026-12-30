# Consigne · lot `tuto-achat-bebe-2` — après le clic sur l'habitat, ouvrir P6 dans le bon état

Worktree `agent/tuto-achat-bebe-2`, créé sur `main` = `802bec6`. Tranche 1
ouverte. **Un seul point : le tutoriel 6, de l'état 1 à l'état 2.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-achat-bebe.md` (79 lignes, lot **intégré**) et
`research/190-tuto-achat-bebe.md` (81 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `7407de9`)

> « Je n'ai pas vu de changement : **le clic sur l'habitat après le mouvement
> de caméra n'a rien fait**. »

Exact : le lot précédent a bien reconnu le clic (journal + passage de l'état 1
à l'état 2) mais **aucun écran ne suit** — il s'est arrêté là, faute d'avoir
décodé l'affichage.

## Ce qui est acquis

- Cible = habitat retenu par `006fa474`/`006faa3c` ; empreinte écran
  `0073c548`/`007399fc`, polygone dans `village::guide_target_polygon`.
- Transition **état 1 → 2** = `006fa8d4` : masque la bulle, flèche sur **P6
  fiche 3** (écran 6, fiche 3, décalage 232×36, animation 51), `UI+964/968 =
  (6, 3)`. Implémenté dans `hud.rs` (`guide6`, `guide_polygon`, `release_at`).

## Ce que le lot précédent n'a pas pu faire (le blocage exact)

- **P6** (écran 6) n'est aujourd'hui rendu que dans l'étape `AnimalPanel` du
  tutoriel 1, avec `FRESH_SELECTION_STATE = 1` (libellé `Buy`). Or le
  tutoriel 6 arrive **après deux adultes** : `00709b84` incrémente `+0xec`
  (max 4) à la fin de chaque effet d'arrivée, soit **3 (ou 2)**. Le libellé de
  la **fiche 12** pour `+0xec` 2/3 (`00573104` → `0x589bd4`) et le rendu P6
  associé ne sont pas décodés — ouvrir P6 avec l'état 1 afficherait un contenu
  faux.
- Le **clic P6/3** (`005e0850` cas 6 → `006f7e3c(…, 6, 3)` → `004e1838` →
  `004e2368`), le panneau **P30** (`0x1e`, fiche 5), la confirmation
  `004e2fc8` et l'appel à l'adoption `00670858` ne sont pas branchés.

## Ce qu'il faut faire, dans l'ordre

1. **Décoder `+0xec`** : sa lecture par `00573104` → `0x589bd4` (libellé de la
   fiche 12 de P6) pour les valeurs 2 et 3, et le rendu P6 correspondant
   (état de sélection, libellé, prix éventuel). Donne la table
   `+0xec → libellé/état`.
2. **Ouvrir P6 avec le bon état** au clic sur l'habitat cible (aujourd'hui
   `FRESH_SELECTION_STATE = 1` en dur pour le profil market) — sans casser le
   tutoriel 1 qui utilise l'état 1.
3. **Le clic P6/3** : `006f7e3c(…, 6, 3)` → `004e1838` → `004e2368` — puis
   **P30** (fiche 5, choix du nid), le **prix**, la confirmation `004e2fc8` et
   l'**adoption** `00670858`. Implémente ce qui est sourçable, étape par étape,
   avec un test par étape.
4. **Test déterministe** : clic dans l'empreinte → état 2 → P6 s'ouvre avec le
   libellé de `+0xec` correspondant ; puis le clic P6/3 ouvre la suite.
5. Ce qui ne peut pas être établi : `UNKNOWNS` chiffré (adresse, fonction
   absente du dump, appel indirect), aucune valeur inventée.

⚠️ Ne casse pas : P8 et sa fermeture (GO/croix), le pan `guide_to_habitat`,
`focus_story_actor`, la réplique de Sid, la barre du HUD, la marche.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/204-tuto-achat-bebe-2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x573104 --show --lines 40
python3 tools/cases.py --addr 0x6f7e3c --show --lines 40
python3 tools/cases.py --addr 0x4e1838 --show --lines 40
python3 tools/cases.py --addr 0x709b84 --show --lines 40
python3 tools/resumes.py --query nurserie | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/companion.rs` ;
- `crates/reborn-app/src/loading/quest.rs` ;
- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/204-tuto-achat-bebe-2.md` ;
- `docs/progress/relais-tuto-achat-bebe-2.md`.

**Interdits** : `intro.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**` (décris le besoin dans ton relais),
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ Ces fichiers sont partagés (HUD, quête, barre) : modifications
**localisées**, commits par responsabilité, zones touchées citées dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app` pendant le travail.
2. Note `research/204-tuto-achat-bebe-2.md` + `docs/progress/relais-tuto-achat-bebe-2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
