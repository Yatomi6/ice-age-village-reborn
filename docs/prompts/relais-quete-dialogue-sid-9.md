# Consigne · lot `quete-dialogue-sid-9` — la réplique de Sid : agencement et flèche

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-8.md` (33 lignes, lot **intégré**) et
`research/213-quete-dialogue-sid-8.md` (47 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `c293847`)

> « C'est le **bon dialogue**, mais il est **mal agencé** et **la flèche n'est
> pas comme il faut**. »

Référence de l'original (hors dépôt, 1305 × 662) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`

## Ce qui est acquis

- La clé est bien `TutorialsTutorial_Quest_QuestGiver` (aucune des 31 clés
  `TutorialsTutorial_Quest_*` ne dit « clique sur la quête » — la valeur est
  exactement celle de la capture).
- Le widget est le panneau **P55** (`19_055`), et la flèche actuelle est
  `28_000` animation 0 posée au-dessus de la bulle (`Dialogue::draw_quest_arrow`,
  `QUEST_ARROW_GAP = 0`, issu de la capture à ±8 px).
- ⚠️ Le lot -8 signale que `loading.rs` dessine la **file P55 après**
  `hud.draw` : quand la file P55 affiche encore des lignes, elle recouvre la
  réplique. L'ordre exact de la bascule P55 → réplique n'est pas sourcé.

## Ce qu'il faut faire

1. **Mesurer l'agencement sur la référence** (1305 × 662, zone de jeu) et le
   comparer au client : panneau (x, y, w, h), portrait (boîte, cadrage), bulle,
   ligne de texte (position, taille, interligne), **flèche** (position, taille,
   animation, à quelle distance de la bulle). Tableau ± n px.
2. **Corriger l'agencement** : positions et tailles issues de la mesure
   (provenance « mesure, ± n px »), test déterministe à l'appui.
3. **Corriger la flèche** : planche, animation et **ancrage** réels —
   aujourd'hui `QUEST_ARROW_GAP = 0` est une mesure, pas une source : cherche
   l'adresse qui la pose et sa cible exacte (le bord haut de la bulle ? le centre
   de l'icône de quête ?) et le point d'animation (frame 36 de `28_000` ? une
   autre animation ?).
4. **Vérifier l'ordre** : la réplique doit être **visible** (non recouverte par
   la file P55) au moment où elle est armée. Si `loading.rs` la recouvre,
   remonte-la (ou signale le besoin dans ton relais si le fichier est interdit).
5. Ce qui reste non établi : `UNKNOWNS` chiffré, **rien d'inventé**.

⚠️ Ne casse pas : P24 au clic sur la bulle, le panneau 0xb, la barre du HUD, le
pan `guide_to_habitat`, la marche après la réplique, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/216-quete-dialogue-sid-9.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `intro.rs`, `research/216-quete-dialogue-sid-9.md`,
`docs/progress/relais-quete-dialogue-sid-9.md`.

**Interdits** : le reste (`quest.rs`, `village.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`). `loading.rs` : décris le besoin
dans ton relais.

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
