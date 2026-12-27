# Prompt FreeBuff — C28 « Intégrer le HUD du village 1:1 décodé (P=0) »

Tu es l'agent **FreeBuff** de la tâche C28 (worktree
`agent/integration-hud-1to1`, branche `agent/integration-hud-1to1`), sous la
coordination de l'orchestrateur. N'intègre pas dans `main`. Tu implémentes
en Rust le HUD décrit par le dossier C27. **N'utilise pas Ghidra** : FreePi
garde l'exclusivité Ghidra pour le panneau suivant.

## Précondition

Le dossier `research/68-hud-1to1.md` (C27) doit être intégré dans `main`.
Lis-le depuis le worktree. S'il manque, arrête-toi et note le blocage :
n'invente aucune constante de layout ni de logique.

## Mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant (après intégration C27). Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/integration-hud-1to1
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c28-integration-hud-1to1.md`,
`docs/progress/board.md`, `research/68-hud-1to1.md` (dossier C27 du HUD),
`research/63-hud-code.md`, `research/64-ui-panneaux.md` (P=0),
`research/65-ui-socle.md`, `docs/progress/integration-hud.md`,
`docs/progress/socle-ui.md`, et le code actuel : `ui_hud.rs`, `scene_ui.rs`
(`HUD_ACTIONS`, hitboxes), `main.rs` (`HudLayout`, `draw_hud`),
`textures.rs`, `ui_reborn.rs`.

## Objectif

Remplacer le HUD actuel par le HUD 1:1 décrit par C27.

1. **Layout exact** : reprends les boîtes, positions, tailles, ancrages,
   clips et formules de C27 (coordonnées logiques, échelle écran, cas
   938×522 et 1280×720). Supprime les pourcentages non validés de
   `HudLayout::new` remplacés par les valeurs décodées. Chaque constante
   porte en commentaire l'adresse Ghidra et le niveau de confiance.
2. **Ressources et dessin** : utilise les sprites/frames/atlas du cache
   local établis par C27 et l'ordre de dessin décodé. Si une ressource reste
   « à confirmer » dans C27, conserve le skin actuel à cet endroit précis et
   note la limite ; ne devine aucun nom de fichier.
3. **Textes et états** : clés `.LANG` uniquement (aucune chaîne visible en
   dur), polices/échelles/couleurs/ombres/clips de C27, visibilité, fondus
   (`UI[a00]`, `UI[a04]`, -500, niveaux 1/2). Boutons : états
   survol/appui/focus/relâchement, hitboxes exactes (marges incluses),
   callbacks et cibles de panneaux décodés.
4. **Tiroirs et interactions** : GOALS et STUFF (fermés/ouverts, largeur,
   fermeture), colonne d'actions, boutons `+` (modes 0/1), bouton menu
   supérieur, badge, zoom/plein écran/pied XP si C27 les a décodés ; sinon
   laisse l'existant et documente-le.
5. **Câblage minimal** : dans `main.rs` et `scene_ui.rs`, branche le HUD
   décodé sans casser les autres écrans (`panel_shown`, `Nursery`,
   `quest_flow`, `ui_vip`, `ui_tutorial`, exclusion `Vip`/`Events` du dessin
   `controls`, pile de retour, raccourcis clavier).
6. **Tests et vérification** :
   - adapte/ajoute des tests ciblés dans `ui_hud.rs`/`scene_ui.rs` : boîtes
     et hitboxes aux résolutions de référence, clés `.LANG`, états, cas
     niveau 1/2, absence de texte brut/marqueur `[...]`, bornes ;
   - `bash tools/agent.sh env cargo test -p reborn-app --locked` ;
   - `bash tools/agent.sh env ./dev agent check` ;
   - si l'environnement le permet, construis la release et lance le client
     sur un écran virtuel avec `~/iav-cache` en lecture seule et un profil
     isolé ; prends des captures **hors dépôt** (`/home/yatomi/tmp/c28/`),
     avant/après, et compare-les aux captures locales de référence
     (`screenshots/`, `/home/yatomi/tmp/c20/`). Ne commite aucune capture.
     Si c'est impossible, dis-le clairement.
7. **Note de suivi** : `docs/progress/integration-hud-1to1.md` avec les
   changements, fichiers, tests exécutés, captures locales, écarts/limites
   et ce que le propriétaire doit vérifier à l'écran.

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_hud.rs`,
`crates/reborn-app/src/scene_ui.rs`,
`crates/reborn-app/src/main.rs` (câblage minimal),
`crates/reborn-app/src/ui_reborn.rs` (helpers strictement nécessaires),
`crates/reborn-app/src/textures.rs` (accès sprites/frames strictement
nécessaire), `docs/progress/integration-hud-1to1.md`, tests dans ces
fichiers.

Interdits : `tools/ghidra/**`, `research/**` (sauf lecture),
`docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
`AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
`crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
strictement nécessaire et documenté, autres modules UI, assets, captures,
sauvegardes, secrets.

## Concurrence

- **FreePi** peut préparer un dossier Ghidra suivant ; tu n'ouvres pas
  Ghidra et ne modifies pas `tools/ghidra/**`.
- Ne touche pas aux autres worktrees ni à `main`.
- Un seul écrivain sur `main.rs` : toi dans ce worktree, l'intégrateur sur
  `main`.

## Remise

- Commits courts par responsabilité (layout, dessin, interaction, tests,
  note).
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les tests exécutés et ce qui n'a pas pu être vérifié à
  l'écran.
