# Prompt FreeBuff — C22 « Socle UI 1:1 et références locales »

Tu es l'agent **FreeBuff** de la tâche C22 (worktree `agent/socle-ui`,
branche `agent/socle-ui`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. Cette tâche prépare la méthode UI 1:1 sans
Ghidra : **aucun changement visuel attendu**, le HUD C20 doit rester
identique à l'écran.

## Mise en place

Depuis le dépôt principal propre :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
bash tools/agent.sh start socle-ui $(git rev-parse main)
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/socle-ui
bash tools/agent.sh env git status -sb
```

Le worktree peut précéder le commit qui contient ce prompt : lis le prompt et
la fiche depuis le dépôt principal (`/home/yatomi/code/perso/ice-age-village-reborn/`).
Travaille uniquement dans ton worktree. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c22-socle-ui.md`,
`docs/progress/board.md`, `ROADMAP.md` (§ « Stratégie au 27 décembre 2026 »),
`research/30-interface-1to1.md`, `research/63-hud-code.md`,
`docs/progress/integration-hud.md`, `docs/design/ui-reborn.md`, et le code :
`crates/reborn-app/src/ui_reborn.rs`, `scene_ui.rs`, `main.rs`,
`textures.rs`, les autres `ui_*.rs`.

## Objectif

Préparer le terrain pour réimplémenter l'UI panneau par panneau à partir des
dossiers Ghidra de FreePi (C21), sans décoder de nouvelles fonctions et sans
changer le rendu actuel.

1. **Inventaire des écrans et modules UI** :
   - liste chaque écran/panneau du client (titre, village/HUD, boutique,
     quêtes, nurserie, collections, succès, VIP, événements, options, aide,
     mini-jeux, etc.) ;
   - indique le(s) fichier(s) et fonction(s) actuels, le câblage dans
     `main.rs`, les tests existants et les éléments encore approximatifs ;
   - associe, quand c'est possible, les identifiants de panneaux connus de
     C19/C21 (`P=0` HUD, `0x0d` boutique, `0x13` élevage, `0x1e` collection,
     `0x0c` menu, etc.) en marquant clairement les correspondances non
     confirmées.
2. **Module HUD dédié** : extrais le HUD de `ui_reborn.rs` vers un nouveau
   module `crates/reborn-app/src/ui_hud.rs` (layout `HudLayout`, `draw_hud`,
   helpers et tests HUD), sans modifier le comportement C20 ni les autres
   écrans. Le kit commun (`Bounds`, panneaux, boutons, styles, couleurs)
   reste dans `ui_reborn.rs`. Les imports/appels dans `main.rs` et
   `scene_ui.rs` sont ajustés au minimum. Ce module sert de gabarit pour les
   futurs modules de panneaux.
3. **Conventions UI 1:1** : documente dans `research/65-ui-socle.md` une règle
   simple pour les prochains panneaux : un panneau = un module Rust dédié ;
   constantes de layout avec adresse Ghidra et confiance en commentaire ;
   libellés uniquement via `.LANG` ; pas de pseudocode brut dans le dépôt ;
   tests ciblés ; le câblage `main.rs` reste à l'intégrateur ; les dossiers
   Ghidra vivent dans le cache local hors dépôt.
4. **Références locales avant/après** : construis et lance le client release
   sur un écran virtuel (Xvnc ou équivalent) avec `~/iav-cache` en lecture
   seule et un profil isolé, si l'environnement le permet. Prends des captures
   **hors dépôt**, par exemple `/home/yatomi/tmp/c22/`, à 1280×720 et 938×522
   pour le HUD et les principaux écrans accessibles sans Ghidra. Note les
   chemins dans la note de suivi. Ne copie aucune capture dans le dépôt.
   Si l'écran virtuel ou le lancement échoue, documente le blocage sans
   inventer de vérification.
5. **Livrables** :
   - `crates/reborn-app/src/ui_hud.rs` (nouveau) + ajustements limités dans
     `ui_reborn.rs`, `scene_ui.rs`, `main.rs` ;
   - `research/65-ui-socle.md` ;
   - `docs/progress/socle-ui.md` (commandes, tests, captures locales,
     limites, prochaine action).

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_hud.rs` (nouveau),
`crates/reborn-app/src/ui_reborn.rs`, `crates/reborn-app/src/scene_ui.rs`,
`crates/reborn-app/src/main.rs` (câblage minimal uniquement),
`research/65-ui-socle.md`, `docs/progress/socle-ui.md`.

Interdits : `tools/ghidra/**`, autre `research/**`, `docs/prompts/**`,
`docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
`PROGRESS.md`, `ROADMAP.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`,
`tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
`crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
strictement nécessaire et documenté, `ui_pause.rs`, `ui_tutorial.rs`,
autres modules UI, assets, captures, sauvegardes, secrets.

## Concurrence

- **FreePi C21** a l'exclusivité Ghidra : n'ouvre pas Ghidra, ne modifie pas
  `tools/ghidra/**`.
- Ne touche pas aux autres worktrees ni à `main`.
- Conserve C17, C6, C15, Q4 et C20 : `panel_shown`, `Nursery`, `quest_flow`,
  `ui_vip`, `ui_tutorial`, exclusion de `Vip`/`Events` du dessin `controls`.

## Tests et remise

- `bash tools/agent.sh env cargo test -p reborn-app --locked` (les 100 tests
  app existants restent verts, plus les tests HUD déplacés/adaptés).
- `bash tools/agent.sh env ./dev agent check`.
- Vérifie qu'aucun changement visuel n'est introduit : le code déplacé doit
  produire les mêmes dessins et les mêmes hitboxes C20.
- Commits courts par responsabilité (extraction HUD, docs, captures locales
  si nécessaire).
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les tests réellement exécutés et ce qui n'a pas pu être
  vérifié à l'écran.
