# Consigne · lot `tuto-achat-bebe` — l'achat du bébé après le recentrage sur l'habitat

Worktree `agent/tuto-achat-bebe`, créé sur `main` = `891a452`. Tranche 1
ouverte. **Un seul point : la suite du guidage, de l'habitat jusqu'à l'achat.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-guidage-niveau2.md` (49 lignes, lot **intégré**) et
`research/186-tuto-guidage-niveau2.md` (20 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `6f283af`)

> « La caméra bouge bien vers l'habitat des paresseux après l'appui sur le
> bouton GO. **Il faut faire la suite maintenant.** »

## Ce qui est acquis

`006faa3c` → `006fab0c` (première étape du tutoriel 6) : GO ou la croix ferme
P8 et recentre la caméra sur le pivot du premier habitat, remonté d'une hauteur
de module (`Projection::guide_to_habitat`, `Pan::guide_to_habitat`).
**Aucun achat, aucun compteur modifié.

## Ce que dit la source pour la suite (relais 186, `U038` et `U010`)

- **`006fad2c`** exige un **clic sur la cible** ; **`006fad40`** filtre **P6
  fiche 3**. À décoder : la **sélection `UI+710`** et le **P6 à deux adultes**
  (`companion.rs` impose aujourd'hui l'état 1 — à vérifier, pas à casser).
  ⚠️ « Ne pas rouvrir ce panneau pour l'achat du bébé » (note du lot
  précédent) : lis la condition avant de l'ouvrir.
- Gardes à vérifier : **`006704f8`**, **`00670738`**, et la confirmation de
  **`004e1838`**.
- **`004e2368`** mène à **P30 fiche 5** (choix du nid) → **le prix** →
  **`004e2fc8`** → **construction de `Baby`**. Il n'existe aujourd'hui
  **aucun appel client à `adopt`** et **aucune installation**.
- La notification qui fait avancer le compteur **de 0 à 1** est **`006f7114`** ;
  la flèche est **`006fab30`**. `006fa474`, `006fa7c4`, `006facac` sont absentes
  du dump mais lisibles dans le binaire ARM64.

## Ce qu'il faut faire — dans l'ordre, un pas à la fois

1. **Le clic sur la cible** (`006fad2c`) : à quoi correspond-il après le pan
   (l'habitat ? la case ? un bouton ?) et que fait-il (`006fad40` → P6 fiche 3) ?
   Donne l'écran, la fiche et la condition.
2. **Le parcours vers l'achat** : `004e2368` → P30 fiche 5 → prix →
   `004e2fc8`. Établis pour chaque étape : écran, condition d'entrée, ce qui
   est affiché, ce qui est validé.
3. **Implémente le prochain pas sourcé** (au minimum : le clic sur la cible et
   la transition qu'il déclenche), avec un test déterministe. Puis, si la chaîne
   jusqu'à la construction de `Baby` est établie, va jusqu'à l'`adopt` et
   l'installation — sinon arrête-toi au dernier pas sûr et liste en `UNKNOWNS`
   ce qui manque (adresse, fonction hors dump, appel indirect).
4. **Ne change pas** ce qui est validé : le pan de `guide_to_habitat`, la
   fermeture de P8 sur GO/croix, `focus_story_actor`, le dialogue de Sid, la
   marche des PNJ.

⚠️ Si un besoin existe côté `reborn-core` (exposer l'état de la famille
sélectionnée, les disponibilités de la nurserie, transmettre l'adoption au
journal), **décris-le dans ton relais** : `crates/reborn-core/**` est interdit
à ce lot.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/190-tuto-achat-bebe.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x6fad2c --show --lines 60
python3 tools/cases.py --addr 0x6fad40 --show --lines 40
python3 tools/cases.py --addr 0x6f7114 --show --lines 40
python3 tools/cases.py --addr 0x4e2368 --show --lines 60
python3 tools/cases.py --addr 0x4e2fc8 --show --lines 40
python3 tools/resumes.py --query nurserie | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/quest.rs` ;
- `crates/reborn-app/src/loading/companion.rs` ;
- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/190-tuto-achat-bebe.md` ;
- `docs/progress/relais-tuto-achat-bebe.md`.

**Interdits** : `intro.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**` (décris le besoin dans ton relais),
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ Ces fichiers sont partagés avec d'autres lots en cours : modifications
**localisées**, commits par responsabilité, zones touchées citées dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app loading::` pendant le travail.
2. Note `research/190-tuto-achat-bebe.md` + `docs/progress/relais-tuto-achat-bebe.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
