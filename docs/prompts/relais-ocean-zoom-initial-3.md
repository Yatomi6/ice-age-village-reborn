# Consigne · lot `ocean-zoom-initial-3` — l'océan est encore là après le correctif du zoom

Worktree `agent/ocean-zoom-initial-3`, créé sur `main` = `d13d2e9`. Tranche 1
ouverte. **Un seul écart : V3.**

Travaille en français. Lis `AGENTS.md` et
`docs/progress/relais-ocean-zoom-initial-2.md` (101 lignes, lot **intégré**).

## Le retour du propriétaire (essai du 30 décembre, après `0ffc5f7`)

> « Je vois **toujours l'océan**. »

Le lot précédent a corrigé le **zoom de départ** du passage : `Passage::begin`
part désormais de `VILLAGE_ZOOM = 1.884` (zoom courant du village, mesuré en
research/166) au lieu de `1.0`, et ses tests montrent que la nappe
`ld_water` (sprite 606) et la berge `ld_water_b_l` restent **hors canevas** à
tous les instants du zoom sur la fenêtre 1280 × 720 (canevas 1137 × 640, ancre
568,5 / 320).

Ça n'a pas suffi : tu vois encore de l'eau.

## Ce qu'il faut établir

1. **Reproduis à la taille de fenêtre du propriétaire.** Le lot précédent n'a
   pas pu ouvrir 1280 × 720 (Hyprland refuse la redimension ; sa fenêtre
   faisait 475 × 522 et son canevas 582 × 640, où la bande n'était pas
   visible). **La largeur du canevas suit le rapport d'aspect**
   (`FUN_00743f98`) : c'est de là que vient la bande. Trouve le moyen de faire
   une session en 16:9 (Xvfb plein écran, ou capture à la taille réelle) et
   mesure.
2. **Instrumente** (journal temporaire, sous une variable d'environnement,
   retiré ensuite) : à chaque image du passage, `elapsed`, `zoom`, `canvas`,
   `anchor`, et pour chaque élément d'eau son **rectangle écran**. Dis **quel**
   élément est à l'écran (`ld_water` ? `ld_water_b_l` ? une autre pièce ?) et à
   quel instant.
3. **Cherche les autres chemins de zoom** : `Passage::begin` n'est peut-être pas
   le seul à remettre le zoom à 1,0 (retour au village après le niveau 2,
   réouverture de P55, `passage` rejoué, `update_camera` avec une autre étape).
   Vérifie que **le zoom au moment « juste après les dialogues »** est bien
   1,884 et non 1,0 — c'est le point exact que le propriétaire décrit.
4. **Corrige la cause réelle**, avec un test déterministe. Si c'est bien le zoom
   qui repart de 1,0, dis où et pourquoi.
5. Si l'écart est ailleurs (étirement du sprite, échelle `+0x254`, ordre de
   dessin) : corrige de même, sans masquer l'eau globalement (règle de V3).

⚠️ Ne casse pas : le cadrage final (2,2) validé, la marche, la caméra,
l'achat du bébé, le fond de la boutique, les oiseaux.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/202-ocean-zoom-initial-3.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x869948 --show --lines 40
python3 tools/cases.py --addr 0x7367f0 --show --lines 40
grep -n "Passage::begin\|VILLAGE_ZOOM\|passage.begin" -r crates/ | head
xvfb-run -a -s "-screen 0 1280x720x24" ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/202-ocean-zoom-initial-3.md` ;
- `docs/progress/relais-ocean-zoom-initial-3.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/202-ocean-zoom-initial-3.md` + `docs/progress/relais-ocean-zoom-initial-3.md`
   (avec les lignes de journal qui ont servi de preuve).
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
