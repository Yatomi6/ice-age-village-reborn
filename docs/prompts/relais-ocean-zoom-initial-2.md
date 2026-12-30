# Consigne · lot `ocean-zoom-initial-2` — l'océan est toujours visible au début du tuto

Worktree `agent/ocean-zoom-initial-2`, créé sur `main` = `78d3ed7`. Tranche 1
ouverte. **Un seul écart : V3.**

Travaille en français. Lis `AGENTS.md` et
`docs/progress/relais-ocean-zoom-initial.md` (86 lignes, lot **intégré**).

## Le retour du propriétaire (essai du 30 décembre, après `041d223`)

> « **On voit toujours l'océan** au début du tuto, juste après les dialogues. »

L'écart **V3** est : « **aucun** océan visible au zoom initial du tutoriel ».
Donc l'eau ne doit **pas** être à l'écran pendant ce zoom — et elle y est
encore.

## Ce que le lot précédent a établi (le calcul)

- `ld_water` (entrée `start.data` en `(16, −24)`, modèle 5 × 5 de `21_001`,
  sprite **606**, animation 0) : coin projeté **(960, 24)**, case de grille
  `[21, −19]`.
- Rectangle écran aux cinq instants du zoom (canevas 960 × 640, ancre 480/320,
  centre −56,147, zoom `2,2 t + (1 − t)`) :
  `(986, 88, 1008, 252)` · `(1137,8 ; 18,4 ; …)` · `(1289,6 ; …)` ·
  `(1441,4 ; …)` · `(1593,2 ; −190,4 ; 2217,6 ; 554,4)`.
- **Donc, selon ce calcul, la nappe n'entre jamais dans l'écran** (bord gauche
  986 > 960 dès `t = 0`). La pièce `ld_water*` la plus proche,
  **`ld_water_b_l` (6, −9)**, est posée en (360, 84) : **131 px visibles au bord
  droit au zoom 1 seulement**, hors canevas entre 1,3 et 1,6.
- Les 76 pièces d'eau sont dans `Projection::objects` (priorité 1 pour les trois
  nappes, 2 pour les berges), dessinées après les tuiles et les parcelles ;
  l'échelle est cohérente.
- Le lot n'a **rien retiré ni masqué** : aucune valeur de la chaîne n'était
  démentie par la source.

## Le problème

Le calcul dit « invisible », l'écran dit « visible ». **Il faut donc trouver ce
que le client dessine vraiment** à cet instant, et pourquoi il diverge du calcul.

À établir, dans l'ordre :

1. **Quel élément d'eau est à l'écran** : instrumente le tirage (journal
   temporaire, retiré ensuite) pour lister, pendant le zoom de P55
   (`t = 0 … 1000 ms`), les entrées d'eau dessinées avec leur rectangle écran.
   Donne le nom de l'entrée, son rectangle, l'instant.
2. **Pourquoi il échappe au calcul** : `ld_water_b_l` est le suspect n° 1
   (131 px visibles au bord droit au zoom 1). Vérifie son rectangle réel, et si
   **le repère de zoom diffère** entre le calcul du lot (centre `−56,147`,
   `zoom = 2,2 t + (1 − t)`) et celui que la scène utilise réellement à ce
   moment-là ; vérifie aussi l'ancre et le canevas (960 × 640 contre 960 × 600).
3. **La condition de dessin dans le binaire** : le bord droit au zoom 1 doit-il
   montrer l'eau ? Si **non**, c'est le dessin (ou la projection) qu'il faut
   corriger — pas l'élément de carte. Si **oui**, alors c'est le cadrage
   (centre/zoom) du client qui ne correspond pas à l'original, et c'est lui
   qu'il faut corriger.
4. **Corrige la cause**, avec un test déterministe : au zoom initial du
   tutoriel, aucun élément d'eau dans le rectangle écran ; à la caméra du
   village (zoom normal), l'eau réapparaît comme aujourd'hui.

⚠️ **Interdit de masquer l'eau globalement** (règle de l'écart V3) : ne retire,
ne cache et ne redimensionne un élément que si la source le justifie — sinon
`UNKNOWNS` chiffré.

⚠️ Ne casse pas : la marche, la caméra, l'achat du bébé, le panneau, le fond de
la boutique (lot B4 en cours sur le même fichier), les oiseaux.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/199-ocean-zoom-initial-2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x73be98 --show --lines 40
python3 tools/cases.py --addr 0x7367f0 --show --lines 40
python3 tools/resumes.py --query caméra | head -20
grep -n "ld_water" -r crates/ | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/199-ocean-zoom-initial-2.md` ;
- `docs/progress/relais-ocean-zoom-initial-2.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/199-ocean-zoom-initial-2.md` + `docs/progress/relais-ocean-zoom-initial-2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
