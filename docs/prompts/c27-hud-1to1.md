# Prompt FreePi — C27 « HUD du village 1:1 : dossier Ghidra complet (P=0) »

Tu es l'agent **FreePi** de la tâche C27 (worktree `agent/hud-1to1`, branche
`agent/hud-1to1`), sous la coordination de l'orchestrateur. Tu es
l'**opérateur Ghidra exclusif**. N'intègre pas dans `main`. Ne modifie aucun
fichier Rust.

## Pourquoi cette tâche

Le propriétaire a testé le HUD actuel : il n'est **pas du tout conforme** au
jeu original. C19 a décodé une partie du HUD (`research/63-hud-code.md`) et
C20 l'a intégrée (`ui_hud.rs`), mais la mise en page reste en pourcentages
non validés, certaines ressources/textures ne sont pas appariées et des
éléments manquent (barre haute, identité des boutons, états, tiroirs,
animations, zoom/plein écran, pied XP). C27 doit fournir le dossier complet
pour corriger le HUD pour de vrai.

## Précondition et mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant. Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/hud-1to1
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.
**Aucun autre agent n'utilise Ghidra pendant cette tâche** : C23 est
suspendue. Ne modifie pas le worktree `dossier-panneau-ui`.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c27-hud-1to1.md`, `docs/progress/board.md`,
`research/63-hud-code.md` (décodage C19 et section « Ce qui reste à
confirmer »), `docs/progress/decodage-hud.md` (commandes C19),
`docs/progress/integration-hud.md` (C20), `research/64-ui-panneaux.md`
(fiche P=0 et callbacks HUD), `research/30-interface-1to1.md` (§5 mesures),
`docs/design/ui-reborn-controle-captures.md`, et le code actuel :
`crates/reborn-app/src/ui_hud.rs`, `scene_ui.rs` (`HUD_ACTIONS`),
`main.rs` (`HudLayout`, `draw_hud`), `textures.rs`.

Captures originales disponibles **localement hors dépôt** : `screenshots/`
(28 PNG, ne rien y copier ni committer) et `/home/yatomi/tmp/c20/`,
`/home/yatomi/tmp/c22/` (captures du client). Tu peux t'en servir pour
vérifier des rectangles ; ne commite aucune capture.

## Objectif

Produire un **dossier Ghidra complet du HUD `P=0`** dans
`research/68-hud-1to1.md`, qui complète `research/63-hud-code.md` et donne
tout ce qu'il faut pour une réimplémentation 1:1 dans `ui_hud.rs` /
`scene_ui.rs`.

1. **Copie Ghidra privée** : ne modifie jamais les projets d'origine dans
   `/home/yatomi/tmp/ghidra_proj_*`. Copie `~/tmp/ghidra_proj_e7` vers une
   copie privée neuve, par exemple `/home/yatomi/tmp/ghidra_proj_c27` :
   ```sh
   mkdir -p /home/yatomi/tmp/ghidra_proj_c27
   cp -a /home/yatomi/tmp/ghidra_proj_e7/iav.{gpr,rep} /home/yatomi/tmp/ghidra_proj_c27/
   ```
   Vérifie la base `0x100000` et le binaire
   `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`. Traitements
   sérialisés.
2. **Lire les fiches chargées après `5e0850`** (priorité n°1 de C19) :
   - relève les champs des fiches de `P=0` (types 1 et 7, tables `UI+1190`,
     `UI+11a0`, `UI+11b0`), en particulier les rectangles, les frames
     (`+a`, `+c`, `+e`, `+28`), les animations, les polices résolues
     (`UI+1cf8`) et les rectangles des boutons (`+8…+14`, `+4/+6`) ;
   - détermine comment ces fiches sont chargées/initialisées (table de
     panneau, données statiques, `5e0850`, `55e1c8`) et donne les formules
     absolues à 938×522 (référence) et 1280×720 ;
   - remplace les pourcentages non validés de `HudLayout::new` par les
     valeurs décodées (ou indique la formule exacte, ex. centres/tailles
     en coordonnées logiques et échelle écran).
3. **Apparier les ressources au cache local** : pour chaque sprite/frame
   visible (barre haute, avatar, pièces, glands, deux `+`, bouton menu
   supérieur, badge de quêtes, GOALS, STUFF, colonne collection/élevage/
   boutique/menu/social, icône plein écran/zoom si présents), donne l'ID
   interne et, **seulement si c'est prouvé** (nom de fichier, table, atlas,
   capture), le fichier du cache local (`~/iav-cache`, lecture seule) ou
   `à confirmer`. Ne devine pas un nom de fichier. Vérifie les textures
   BSPRITE/atlas et les clés `.LANG` (noms seulement, aucun texte recopié).
4. **Éléments complets, boîte, visibilité et états** :
   - barre haute : nom du village, niveau, VIP, avatar, soldes pièces et
     glands, boutons `+` (identifier les modes 0/1 et le callback 6/11),
     bouton menu supérieur, badge de quêtes, tout élément restant ;
   - barre XP : position, largeur, découpage, pourcentage, couleurs,
     intensités/fondu (`UI[a00]`, `UI+a04`, -500), cas niveau 1/2 ;
   - tiroirs GOALS et STUFF : fermés/ouverts, positions, largeurs, fonds,
     titres, fermeture, transition ;
   - colonne d'actions droite : 5 entrées (Collection, Breeding, Shop,
     Menu, Social), icône, libellé, clip, position exacte, états
     survol/appui/focus/relâchement, hitbox exacte (marges incluses) et
     callback/cible de panneau ;
   - zoom ±, plein écran, infobulle, pied XP distinct : soit décodés et
     localisés, soit explicitement « non trouvés dans P=0 » avec la preuve ;
   - ordre de dessin et pile, fondus/transitions, sons UI éventuels.
5. **Écarts par rapport au client actuel** : section finale listant, élément
   par élément, ce que fait `ui_hud.rs`/`scene_ui.rs` aujourd'hui (positions
   en pourcentage, sprites de remplacement, clés, états) et ce que le code
   original fait, pour guider C28. Indique les inconnues restantes et ce que
   le propriétaire doit vérifier à l'écran.
6. **Sorties brutes hors dépôt** : pseudocode, listings, logs, captures et
   scripts temporaires restent dans `/home/yatomi/tmp/c27/`. Seuls la
   synthèse `research/68-hud-1to1.md`, la note de suivi et un éventuel
   script Ghidra dans `tools/ghidra/` entrent dans Git. Chaque valeur porte
   son adresse/provenance et un niveau de confiance (élevée/moyenne/basse).
   `adresse Ghidra = vaddr ELF + 0x100000`.

## Périmètre fichiers

Autorisés : `research/68-hud-1to1.md`, `docs/progress/hud-1to1.md`,
`tools/ghidra/**` (nouveau script seulement si nécessaire).

Interdits : `crates/**`, `docs/prompts/**`, `docs/progress/tasks/**`,
`docs/progress/board.md`, `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`,
`Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
`crates/*/AGENTS.md`, autres `research/**`, assets, captures, sauvegardes,
secrets, projets Ghidra, textes `.LANG` propriétaires.

## Concurrence

- Aucun autre agent n'utilise Ghidra (C23 suspendue) ; FreeBuff peut
  travailler sans Ghidra en parallèle (C26 puis C28 si C27 est intégrée).
- Ne touche pas aux autres worktrees ni à `main`.

## Tests et remise

- `bash tools/agent.sh env ./dev agent check` doit rester vert (docs/tools
  seulement, aucun Rust modifié).
- `git status -sb` propre : aucun pseudocode, PNG, projet Ghidra, `.LANG` ni
  fichier propriétaire dans le dépôt.
- Commits courts par responsabilité (script, dossier, note).
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les commandes Ghidra exécutées, les limites et les points
  à vérifier à l'écran.
