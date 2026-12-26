# I1 — Interface 1:1 : remise du 26 décembre 2026

Branche `agent/interface-1to1`. Base `ac1a0a8` (Intègre E1, attribue I1).

## Résultat

- `research/30-interface-1to1.md` : écrans, clés `.LANG`, positions/tailles
  mesurées, transitions et sons, avec provenance et confiance :
  - gestionnaire de panneaux `FUN_004bcc38` (IDs numériques, pile d'actifs,
    `sfx_ui_back`/`sfx_ui_snap`, `m_title` sur les IDs `0xc`/`0x12`) ;
  - bouton retour `FUN_0049e844` (pile 6/0x6d/7/0x2f/0x67/0x55/0x56,
    `sfx_ui_denied` si bloqué) ;
  - table des familles de clés `.LANG` par écran (menu, HUD, boutique,
    quêtes, nurserie, collections, succès, tutoriels, aide, IAP, événements,
    VIP, crédits/contact, chargement, statut village, mini-jeux) avec exemples
    et numéros de section ;
  - mesures par pixels de la capture HUD 938×522 (barre supérieure, VIP,
    GOALS, STUFF, badge, bulles de collecte) ;
  - sons UI : 46 chaînes UI repérées dans le binaire, 39 recherchées par
    `FindStr` avec xréfs Ghidra ; déclencheurs interprétés (nom + fonction
    appelante) et limites explicites ;
  - rôles des tables `21_0xx` liées à l'interface (`21_026` = lignes d'aide,
    pas une table de layout ; `21_002`, `21_012`, `21_005`, `21_001`,
    `21_004`, etc.) ;
  - limite majeure : tout le code UI est fusionné dans une seule FDE
    `0x45e820..0x4de9fc` (ELF) = Ghidra `0x55e820..0x5de9fc` (524 764 o),
    non découpée par Ghidra ; en `-readOnly` elle n'est pas décompilable.
    Les positions/tailles exactes du code et les timings de transition
    restent ouverts.
- Complément polices intégré dans `research/30-interface-1to1.md` §8
  (dimensions exactes des atlas depuis `~/iav-cache/index.json`, couverture
  du mapping, taille HUD sur capture). `research/09-fonts.md` n'est pas
  modifié : le hook `./dev agent finish` refuse tout chemin partagé avec
  `main` et d'autres branches.
- Aucun fichier de code ni asset modifié ; dépôt hors assets.

## Commandes exécutées

- `git status -sb`, `./dev agent status` (avant travaux).
- Copie privée : `mkdir -p /home/yatomi/tmp && cp -a /tmp/ghidra_proj
  /home/yatomi/tmp/ghidra_proj_i1` (743 Mo). `/tmp/ghidra_proj` non touché ;
  cache `~/iav-cache` en lecture seule.
- Ghidra headless lecture seule :
  `analyzeHeadless /home/yatomi/tmp/ghidra_proj_i1 iav -process -noanalysis
  -readOnly -scriptPath "$PWD/tools/ghidra" -postScript <script>`
  avec `FindStr.java`, `DecompAt.java`, `DecompXrefs.java`, `Info.java`,
  `ListFns.java`, `NearFn.java`.
- Désassemblage : `llvm-objdump -d --start-address=… --stop-address=…`
  sur `libiceage.so` ; bornes de fonctions via `readelf -wf`.
- Lecture des tables `21_0xx` et `.LANG` par scripts Python locaux
  (non conservés dans le dépôt) ; lecture des métadonnées par
  `~/iav-cache/index.json`, `fonts/glyph-map.json`, `audio/manifest.tsv`.
- Mesures de capture : décodage PNG en Python (zlib + filtres) sur
  `~/apks/iav_screen.png` (seuils de couleurs, boîtes englobantes).

## Tests

- `./dev agent check` : OK (exit 0) — tests Rust et Python locaux verts,
  build/Clippy avec avertissements préexistants hors lot (`reborn-app`,
  `reborn-formats`). Conflit signalé par `./dev agent conflicts --mine` sur
  `research/09-fonts.md` a été évité en reportant le complément dans
  `research/30-interface-1to1.md`.

## Limites

- Bloc UI fusionné (0,5 Mo) non décompilé : pas de coordonnées natives, pas
  de durées d'animation, pas de correspondance ID de panneau ↔ nom d'écran.
- Les positions/tailles fournies sont des mesures de capture 938×522
  (±2 px), pas les constantes du jeu.
- Les déclencheurs de sons sont déduits du nom et de la fonction appelante ;
  quelques sons du manifeste `UI` n'ont pas de xréf direct.
- `21_026` : schéma des champs numériques non validé ; rôle de lignes d'aide
  établi par le contenu et l'appelant `FUN_007ba018`.
- Aucune capture d'écran des écrans boutique/quêtes/nurserie/collections
  n'est disponible ; seules les captures du HUD village sont exploitées.
- Aucun test en jeu.

## Prochaine action

Obtenir l'autorisation de créer des fonctions dans une copie privée du
projet Ghidra (ou découper la FDE `0x45e820..0x4de9fc` par `eh_frame`),
décompiler le gestionnaire d'écrans et associer les IDs de panneaux aux
écrans et aux clés `.LANG` ; confirmer les coordonnées natives par capture
pleine résolution.
