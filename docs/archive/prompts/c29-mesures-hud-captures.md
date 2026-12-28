# Prompt FreeBuff — C29 « Mesures exactes du HUD original sur les captures de référence (sans Ghidra) »

Tu es l'agent **FreeBuff** de la tâche C29 (worktree
`agent/mesures-hud-captures`, branche `agent/mesures-hud-captures`), sous la
coordination de l'orchestrateur. N'intègre pas dans `main`. Tâche
**documentaire et mesures**, sans modification de code Rust. **N'utilise pas
Ghidra** : FreePi garde l'exclusivité Ghidra pour C27 (HUD 1:1) en cours.

## Pourquoi cette tâche

Le propriétaire a constaté que le HUD actuel n'est pas conforme au jeu
original. C27 (FreePi) fournit le dossier de code ; il n'est pas encore
intégré. En attendant, FreeBuff produit les **mesures pixel exactes du HUD
original** à partir des 28 captures locales hors dépôt (`screenshots/`,
lecture seule) et la **liste précise des écarts** avec le HUD actuel du
client. Ces mesures serviront de vérité visuelle pour C28 (intégration du
HUD 1:1) et de contrôle pour le propriétaire.

## Précondition et mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant (après C26). Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/mesures-hud-captures
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c29-mesures-hud-captures.md`, `docs/progress/board.md`,
`research/63-hud-code.md` (faits C19 et « Ce qui reste à confirmer »),
`research/64-ui-panneaux.md` (P=0), `research/67-p12-preparation.md` (méthode
documentaire), `docs/design/ui-reborn-controle-captures.md` (matrice R20,
captures #1, #3, #5, #21, #26), `docs/design/inventaire-captures.md`, et le
code actuel `crates/reborn-app/src/ui_hud.rs`, `scene_ui.rs` (`HUD_ACTIONS`),
`main.rs` (`HudLayout`/`draw_hud`).

## Outils locaux

- Images de référence : `screenshots/*.png` dans le dépôt principal
  (`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`, **hors
  Git**, 28 PNG 1168×730, lecture seule). Ne les modifie pas, n'en copie
  aucune dans Git.
- Captures du client actuel (hors dépôt) : `/home/yatomi/tmp/c20/apres.png`,
  `apres938.png`, `/home/yatomi/tmp/c22/hud-1280x720.png`,
  `hud-938x522.png`, `/home/yatomi/tmp/c25/village.png` ; prendre d'autres
  captures si nécessaire dans `/home/yatomi/tmp/c29/`.
- Mesure : `magick`/`convert`/`identify` (ImageMagick) et Python 3 standard
  (`zlib`/`struct` pour lire les PNG si besoin). `PIL` et `numpy` ne sont pas
  installés. Écris tes sorties brutes et recadrages dans
  `/home/yatomi/tmp/c29/` (hors dépôt), jamais dans Git.
- Aucun fichier `tools/` nouveau : tâche documentaire.

## Objectif

Produire `research/69-hud-mesures-captures.md` (et la note
`docs/progress/mesures-hud-captures.md`) avec :

1. **Captures retenues** : quelles captures montrent le HUD du village
   (#1, #3, #5, #21, #26…) et pourquoi ; résolution et état (neige, jungle,
   tiroir ouvert, popup).
2. **Boîtes pixel des éléments visibles** dans chaque capture retenue :
   barre haute (avatar, nom, niveau, VIP, pièces, glands, boutons `+`),
   GOALS et son badge, STUFF, colonne d'actions latérale (5 icônes),
   bouton menu, zoom ±, plein écran, pied XP, pastilles de collecte,
   tiroir de filtre (#3) et toute autre surcouche. Pour chaque élément :
   `x, y, largeur, hauteur` en pixels de la capture (1168×730), centre,
   couleur dominante, confirmation visuelle/mesure. Indique la méthode
   (seuil de couleur, détection de bord, recadrage comparé) et le niveau de
   confiance ; marque **M/B** ce qui est ambigu (neige, décor, fonds
   translucides).
3. **Coordonnées normalisées et logiques** : pourcentage de l'écran 1168×730
   et valeurs reportées à l'échelle logique 938×522 et 1280×720 (simple
   homothétie, formule écrite). Aucune autre constante inventée.
4. **Écarts avec le HUD actuel** : pour chaque élément, comparer à
   `HudLayout::new`/`draw_hud` (`ui_hud.rs`) et aux captures du client
   actuel (`/home/yatomi/tmp/c20/`, `c22/`, `c25/`) : manquant, mauvaise
   position, mauvaise taille, mauvais sprite/couleur, mauvais ordre de
   dessin. Cite le fichier et la ligne quand c'est possible.
5. **Rapprochement avec C19** : lier chaque élément à sa fiche/branche C19
   (ex. nom fiche 10, XP 9/8, GOALS 58, STUFF 82, actions 84/86/90/98/100,
   badge 56, boutons 6/11, fiche 57) avec confiance. Ne présenter aucune
   hypothèse comme un fait.
6. **Ce que C27/C28 doivent trancher** : ressources/frames non appariées,
   éléments non observables sur les captures, points à vérifier à l'écran
   par le propriétaire (liste courte).

## Règles de contenu

- **Jamais** de texte `.LANG` recopié dans le dépôt (aucun libellé affiché
  dans les captures) : cite uniquement les **noms de clés** (`MessageHUD_*`,
  `MainCollectButton*`, etc.).
- Aucune image, recadrage, capture, empreinte d'asset ou sauvegarde dans le
  dépôt. Vérifie `git status --short` avant chaque commit.
- Toute valeur mesurée porte sa provenance (fichier de capture local + boîte)
  et sa confiance (élevée/M/B).
- Ne touche pas au code Rust ni aux autres worktrees.

## Périmètre fichiers

Autorisés : `research/69-hud-mesures-captures.md`,
`docs/progress/mesures-hud-captures.md`.

Interdits : tout le reste (code `crates/**`, `tools/**`, `docs/prompts/**`,
`docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
`PROGRESS.md`, `ROADMAP.md`, `Cargo.*`, `.github/`, `research/**` existants,
`docs/**` existants, assets, captures, sauvegardes, secrets).

## Concurrence

- **FreePi** peut ouvrir Ghidra pour C27 ; tu n'ouvres pas Ghidra et ne
  touches pas `tools/ghidra/**` ni le worktree `hud-1to1`.
- Ne touche pas aux autres worktrees ni à `main`.

## Remise

- Commits courts par responsabilité (mesures, écarts, note).
- Vérifie `bash tools/agent.sh env ./dev agent check` (doit rester vert ; si
  `agent finish` refuse pour un chevauchement historique de `main.rs` avec
  `agent/menu-pause`, signale-le comme C22/C25/C26).
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les mesures produites et ce qui reste non vérifié.
