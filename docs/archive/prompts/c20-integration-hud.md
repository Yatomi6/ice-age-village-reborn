# Prompt Codex — C20 « Intégrer le HUD décodé C19 dans le client »

Tu es l'agent **Codex** de la tâche C20 (worktree
`agent/integration-hud`, branche `agent/integration-hud`), sous la
coordination de l'orchestrateur. N'intègre pas dans `main`. Le but est
**visible** : au lancement du client, le HUD du village doit montrer les
changements issus de C19. Ne livre pas seulement une note.

## Mise en place

Depuis le dépôt principal propre (base `main` =
`79e9ae5abed1af6eee773434da209ed38fae5fe2`) :

```bash
bash tools/agent.sh start integration-hud 79e9ae5abed1af6eee773434da209ed38fae5fe2
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/integration-hud
bash tools/agent.sh env git status -sb
```

Travaille uniquement dans ce worktree. Préfixe les lancements par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, ta fiche `docs/progress/tasks/c20-integration-hud.md`,
`docs/progress/board.md`, `research/63-hud-code.md` (toute la spécification
C19, en particulier « Synthèse pour HudLayout », « Colonne d'actions et
boutons », « Zones d'entrée et états », « Ce qui reste à confirmer »),
`docs/progress/decodage-hud.md`, `research/30-interface-1to1.md` (§2 et §5),
`docs/design/ui-reborn.md` (§4.1), et le code actuel :
`crates/reborn-app/src/ui_reborn.rs`, `scene_ui.rs`, `main.rs`
(autour de `draw_hud`, `HudLayout`, `hud_viewport`, `hud_rect`,
`hud_footer`, `scene_ui::layout` et `panel_target`).

Aucune session Ghidra n'est nécessaire : travaille depuis `research/63-hud-code.md`.
Les captures originales ne sont pas garanties présentes ; si
`screenshots/` est vide, ne bloque pas et ne prétends pas les avoir vues.
Le cache `~/iav-cache` est en lecture seule.

## Ce que tu dois intégrer

Applique les résultats **confirmés** de C19 au HUD du village. Chaque
constante de layout reprise porte en commentaire son origine
(`research/63-hud-code.md`, adresse Ghidra) et sa confiance. Les libellés
viennent uniquement des clés `.LANG` via le cache.

### 1. Style de texte du HUD (haute priorité, visible)

- Centralise le dessin des textes HUD dans un helper qui applique le style
  décodé : **ombre noire à (+1, +1) d'intensité 1/3** (85/255 pour une
  intensité de 255), puis texte à la position demandée
  (`542f48`/`5e0300`/`5e0050`, `research/63` § « Repère commun et rendu du
  texte »).
- Utilise un alignement centré pour les textes centrés par C19 (alignement 3).
- Si la table de polices `0x51b`/`0x51f`/`0x51d`/`0x51e` n'est pas
  résolue dans notre chargeur de polices, ne crée pas de faux fichier :
  mappe vers la police client existante et note la limite.

### 2. Nom du joueur

- Tronque le nom à **7 unités de 4 octets** puis ajoute `...` quand il
  dépasse (`5a9cb0`, `646818`, `4663ec`). Repli `.LANG` `MessageHUD_Name`
  si le nom est vide.
- Conserve la boîte actuelle du nom (position non validée par C19) et
  applique le style de texte ci-dessus.
- N'invente pas le fondu `UI[a00]` si l'état d'animation n'existe pas dans
  le client ; note-le « non câblé » si tu ne peux pas le dériver.

### 3. Barre XP et pourcentage

- Pour le rectangle XP **déjà utilisé par le client**, applique le
  découpage horizontal décodé : remplissage limité à
  `x + tronc(L × R)` (`59abd4–59ac0c`, `5c3d6c–5c3dc8`), puis texte de
  pourcentage à `x + tronc(L/2) + 5, Y + 2` (`5c48e4–5c4978`).
- Pourcentage = `tronc(100 × R)`. Masque le texte si le niveau vaut 1, ou
  si le niveau vaut 2 avec un pourcentage nul
  (`5c48e4–5c4978`). Conserve le calcul actuel du seuil XP par niveau
  s'il est déjà data-driven ; ne code aucune valeur de niveau en dur.
- La **position absolue** de la fiche 9/8 n'est pas confirmée par C19.
  Ne déplace donc pas le pied/barre XP vers une position inventée :
  garde la boîte actuelle, applique le découpage et le texte, et note la
  position comme « à confirmer ».

### 4. GOALS, STUFF et badge

- GOALS : clé `.LANG` `MessageHUD_Quest`, police `0x51f` à l'échelle
  `0,7`, largeur `L − 2` si le mode `C` vaut `12` sinon `L`
  (`59b140–59b260`).
- STUFF : clé `.LANG` `MessageHUD_Tools`, même traitement, échelle
  maximale `0,9` si `C` vaut `6` (`599cb0–599e08`).
- Garde le compteur de badge actuel ; n'invente pas la sémantique de
  `642de4`/`6c7e48` au-delà de ce que dit C19 (association probable M).
  Applique le style de texte et la boîte actuelle.
- Aucun libellé en dur : tout passe par `.LANG`.

### 5. Colonne d'actions droite (visible et cliquable)

C19 identifie cinq outils, leurs clés et leurs callbacks
(`research/63` § « Colonne d'actions et boutons ») :

| Outil | Clé `.LANG` | Callback |
|---|---|---|
| Shop | `MessageHUD_Tools_Shop` | panneau `0x0d` |
| Breeding | `MessageHUD_Tools_Breeding` | panneau `0x13` |
| Collection | `MessageHUD_Tools_Collection` | panneau `0x1e` |
| Menu | `MessageHUD_Tools_Menu` | panneau `0x0c` |
| Social | `MessageHUD_Tools_Social` | fermeture des tiroirs puis `4e590c` |

- Remplace les cinq clés/libellés actuels (notamment
  `MessageBreedingMenu_Title`, `MessageCollection_Title`,
  `Achievement_Popup_Complete`, `MainOptions`) par les cinq clés décodées
  ci-dessus pour les tooltips/libellés des cinq boutons de la colonne.
- Aligne les destinations sur les écrans/panneaux existants du client :
  Shop→`Shop`, Breeding→`Nursery`, Collection→`Collections`,
  Menu→l'écran menu/pause existant (`Help`/`Options` selon le câblage
  actuel). **Le client n'a pas d'écran Social** : ne crée pas C12 ni un
  faux écran ; conserve la destination actuelle de ce slot et note
  l'écart « Social non implémenté (C12) ».
- Si `screenshots/` est vide, conserve l'ordre vertical actuel des cinq
  boutons et note que l'ordre visuel original n'a pas pu être rejoué ;
  sinon, vérifie l'ordre sur les captures #1/#5/#21 en lecture seule.
- Applique le clip de chaque bouton à sa boîte (fiche 57 : x+4, Y3,
  L+0xa, H+0xc) et le style de texte C19 par défaut (`0x51e` standard).
  Les variantes de police selon le mode `C` sont documentées mais le
  sens de `C` n'est pas confirmé : ne les câble pas à une valeur inventée.
- Zones d'entrée : mêmes boîtes pour le dessin et les clics
  (`HudLayout` + `scene_ui`). Marge décodée ±2 px autour du rectangle
  bouton (`[a−2, a+largeur+2] × [b−2, b+hauteur+2]`). Pour la colonne
  droite (`83, 85, 87, 91, 99`), applique l'extension +10 px en X de la
  branche par défaut de C19 sans dépasser l'écran ni chevaucher un autre
  contrôle ; documente-la comme branche statique non vérifiée à
  l'exécution. Conserve la priorité d'entrée (visite en ordre inverse) et
  les états survol/appui/focus/relâchement existants.
- Les cinq boutons doivent rester cliquables et accessibles au clavier
  comme aujourd'hui (`Hud::controls`, `scene_ui`, focus).

### 6. Boutons `+` et autres éléments

- Les boutons `6` et `11` sont des candidats M pour les deux `+`, tous
  deux vers la boutique (`research/63`). Continue d'ouvrir la boutique
  pour les deux. Ne code pas « pièces = mode 0 / glands = mode 1 » sans
  preuve ; si la boutique propose déjà deux modes équivalents, câble-les
  seulement si cela ne crée aucune nouvelle règle de jeu, et note la
  confiance M.
- Ne touche pas aux positions du zoom ±, du plein écran, de l'avatar, des
  ancrages de soldes ni au pied XP « distinct » : C19 ne les attribue pas.
  Ils gardent leur layout actuel, avec le style de texte commun.
- Ne remplace pas les textures par des IDs non résolus (`0x51b`, `0x51d`,
  `0x51e`, `0x51f` sont des indices internes, pas des noms de fichiers).
  Utilise le skin/les composants actuels et signale les ressources non
  appariées.

## Contraintes

- Aucun contenu propriétaire dans Git : pas d'images, textes `.LANG`,
  assets, sauvegardes, captures ni logs dans le dépôt.
- Aucune valeur de gameplay en dur. Les constantes visuelles issues de C19
  sont autorisées avec provenance et confiance.
- Ne casse pas C17, C6, C15, Q4 : conserve les blocs `panel_shown`,
  `Nursery`, `quest_flow`, `ui_vip`, `ui_tutorial` et l'exclusion de
  `Vip`/`Events` du dessin `controls`.
- Reste dans le périmètre fichiers ci-dessous. Ne touche pas `ui_pause.rs`
  ni `ui_tutorial.rs` (travaux C5/C15), ni les autres crates.

## Périmètre fichiers

Autorisés : `crates/reborn-app/src/ui_reborn.rs`,
`crates/reborn-app/src/scene_ui.rs`, `crates/reborn-app/src/main.rs`
(câblage minimal nécessaire au HUD uniquement), tests dans ces fichiers,
`docs/progress/integration-hud.md`, `research/63-hud-code.md` (corrections
factuelles sourcées uniquement).

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
`docs/progress/board.md`, `docs/prompts/**`, `docs/progress/tasks/**`,
`research/**` autre que 63, `crates/reborn-core/**`,
`crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
strictement nécessaire et documenté, `ui_pause.rs`, `ui_tutorial.rs`,
autres modules UI, assets, captures, sauvegardes, secrets.

## Tests et vérification visible

1. Ajoute ou adapte des tests ciblés dans `ui_reborn.rs`/`scene_ui.rs` :
   - ombre `(+1, +1)` et intensité `1/3` appliquées avant le texte ;
   - nom > 7 unités tronqué avec `...`, nom court inchangé ;
   - XP : pourcentage et conditions de masquage (niveau 1, niveau 2 à 0 %) ;
   - clés `.LANG` GOALS/STUFF et cinq clés d'actions sans libellé en dur ;
   - hitboxes des cinq actions dans l'écran, sans chevauchement avec les
     autres contrôles du HUD ;
   - les tests existants `hud_text_projects_once_into_its_plate`,
     `hud_layout_stays_in_bounds_at_reference_and_window_sizes`,
     `hud_footer_and_long_labels_fit_both_windows` et les tests de focus
     restent verts.
2. Lance :
   ```bash
   bash tools/agent.sh env cargo test -p reborn-app --locked
   bash tools/agent.sh env ./dev agent check
   ```
3. Vérifie **à l'écran** si l'environnement graphique le permet :
   - construis `bash tools/agent.sh env ./dev build --release` ;
   - lance le client avec `$HOME/iav-cache` et le profil isolé ;
   - prends des captures locales **hors dépôt** (ex.
     `/home/yatomi/tmp/c20/avant.png`, `apres.png`) en 1280×720 et, si
     possible, 938×522 ;
   - compare village avant/après : ombre des textes, nom tronqué, XP et
     pourcentage, GOALS/STUFF, cinq tooltips/actions, zones cliquables.
   Si tu ne peux pas lancer l'application ou capturer, dis-le clairement
   dans la note et dans ta remise : « non vérifié à l'écran ».

## Remise

- Commits courts par responsabilité (helper de texte, nom/XP, actions,
  tests, docs).
- Consigne dans `docs/progress/integration-hud.md` : fichiers touchés,
  éléments C19 implémentés, éléments laissés à confirmer, commandes et
  tests réellement exécutés, captures locales produites (chemins hors
  dépôt) et limites.
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les tests exécutés et ce qui n'a pas pu être vérifié à
  l'écran.
