# Consigne · lot `quete-dialogue-sid-3` — la fenêtre de dialogue de Sid, avec la capture de l'original

Worktree `agent/quete-dialogue-sid-3`, créé sur `main` = `5d91102`. Tranche 1
ouverte. **Un seul point : la fenêtre de dialogue qui dit de cliquer sur la quête.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-2.md` (lot **intégré**) et
`research/189-quete-dialogue-sid-2.md`.

## Le retour du propriétaire (essai du 30 décembre, après `d4adc16`)

> « Il manque toujours la **fenêtre de dialogue avec Sid**. Ça ressemble à ça
> en anglais : `/tmp/pi-clipboard-43fe059d-0fa9-4b43-8de6-4e1aedcdd643.png` »

**La capture est la source.** Elle est **hors dépôt** (chemin `/tmp`, à recopier
tel quel dans ta note, jamais dans Git). Mesures faites ici, à confirmer par toi :

| Grandeur | Mesure |
|---|---|
| capture | 1305 × 662 (écran de jeu complet) |
| panneau | bleu **`#29acff`** (41, 172, 255) — le même bleu que P24 (`28_002` frame 48) |
| position | bande horizontale au **milieu** de l'écran, pleine largeur utile |
| gauche | **portrait** de Sid (grand, à gauche du panneau) |
| texte | à droite du portrait, blanc, sur le bleu |

## État du client

Le lot `quete-dialogue-sid-2` a établi qu'**aucun dialogue sourcé** n'existe
pour ce moment : il a retiré l'ouverture automatique de P24 et n'ouvre plus
P24 qu'au **clic sur la bulle**, dans la phase de présentation. Donc aujourd'hui
il n'y a **rien** au retour au village. C'est ce vide qu'il faut combler.

## Ce qu'il faut faire

1. **Mesurer la capture** : rectangle du panneau (x, y, w, h) ramené au canevas
   960 × 640, boîte du portrait, boîte du texte, éventuel bouton. Précision ± n px.
2. **Identifier les fiches** : cherche dans les tables du cache du propriétaire
   (hors dépôt) le panneau bleu `#29acff` et le portrait de Sid — le panneau de
   P24 (`28_002` frame 48) est déjà connu ; dis si c'est **le même** et quel
   portrait (planche, frame) correspond à la capture. Compare aussi les tailles.
3. **Le texte** : la clé `.LANG` de cette réplique (langue du profil). Si la
   valeur anglaise de la capture ne se retrouve pas dans `22.pak_*`, dis-le et
   cite le texte verbatim avec la provenance « capture propriétaire ».
4. **Implémente** la fenêtre : dessinée au retour au village (après le niveau 2,
   Sid immobile, avant tout clic), fermée par le clic (ou le bouton visible),
   **sans** ouvrir P24 — P24 reste réservé au clic sur la bulle.
5. Test déterministe : panneau présent au retour au village (rectangle mesuré),
   absent après fermeture, et P24 toujours ouvert par le clic sur la bulle.

⚠️ Ne casse pas : la porte de P0 (`draws_p0_layer`), la barre du HUD, le pan de
`guide_to_habitat`, la fermeture de P8 (GO/croix), `focus_story_actor`, la
marche des PNJ.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/193-quete-dialogue-sid-3.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
magick identify /tmp/pi-clipboard-43fe059d-0fa9-4b43-8de6-4e1aedcdd643.png
magick /tmp/pi-clipboard-43fe059d-0fa9-4b43-8de6-4e1aedcdd643.png \
  -fuzz 5% -fill black -opaque "#29acff" -format "%wx%h+%X+%Y\n" info:
python3 tools/cases.py --addr 0x6c89b0 --show --lines 40
python3 tools/resumes.py --query dialogue | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/quest.rs` ;
- `crates/reborn-app/src/loading/intro.rs` ;
- un **nouveau** `research/193-quete-dialogue-sid-3.md` ;
- `docs/progress/relais-quete-dialogue-sid-3.md`.

**Interdits** : `village.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml` / `Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`
(liste les entrées dans ton relais), `docs/progress/board.md`,
`docs/prompts/**`.

⚠️ `hud.rs` est partagé avec le lot `hud-barre-haut-3` : modifications
**localisées**, commits par responsabilité, zones touchées citées dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app quest` et `hud` pendant le travail.
2. Note `research/193-quete-dialogue-sid-3.md` + `docs/progress/relais-quete-dialogue-sid-3.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
