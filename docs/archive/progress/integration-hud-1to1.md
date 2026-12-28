# C28 — Intégration du HUD du village 1:1 décodé (P=0)

Branche `agent/integration-hud-1to1`, base `f57d8c6` (C27/C30 intégrés).
Sources : `research/68-hud-1to1.md` (C27), `research/63-hud-code.md`,
`research/64-ui-panneaux.md`, `research/69-hud-mesures-captures.md`.
Aucun fichier Ghidra, `research/**`, `tools/ghidra/**` ou asset modifié.

## Changements

- **Repère logique (C27 §1)** : `HudLayout::new(W, H)` calcule `s = H / 640`
  (`743f98`, `74409c`, élevée), `largeur_logique = tronc(W × 640 / H)`
  (`74409c`, élevée ; 1150 à 938×522, 1137 à 1280×720 — C27 §4 écrit 1138,
  arrondi) et `Δ = largeur_logique − 960` (`4c135c`, M) pour les éléments
  ancrés à droite (STUFF, fiche 57, 5 actions, 5 libellés). Chaque boîte
  logique porte en commentaire l'adresse/fiche et le niveau de confiance.
  `HudLayout::new` ne contient plus de pourcentages pour les éléments P=0.
- **Ressources** : sprite `4` = `24_004` (`research/68 §10`, élevée) via
  `textures::Skin::hud_frame` (frames multi-modules, index emballé
  `module + (flags>>6)<<8`, placement `module_placement`, parent 0, modules
  image et `FillRect` ARGB 0xFE — fonds bleus des barres/boutons).
  - Barre haute : fiches 0 (fr 539), 5 (fr 3), 7 (fr 269), pastille 93
    (fr 464), plaque VIP 61 (fr 110) + 68 (fr 473) + couronne 71 (fr 106).
    Fiche 94 = sprite 903 non rapproché du cache → `skin.bar` actuel conservé
    sur sa boîte (467,28 254×57), documenté.
  - Nom (fiche 10), barre XP (fiches 8 fr 64 + 9), niveau (12 fr 1 + 16),
    VIP (fiche 67 fr 159 / var 162 + texte 69), médaillon (95 fr 187/189),
    soldes (59/60, icônes de monnaie du sprite non décodé → skin actuel),
    `+` (6/11 fr 45/var 312), menu (74 fr 271/272).
  - GOALS (52 fr 20/var 21, label 58, badge 55 fr 489 + 56), STUFF (79
    fr 6/var 5, label 82) ; les frames ancrées à droite (79, 87/85/83/99/91)
    reçoivent `Δ` dans leur origine de fiche (899+Δ), pas seulement dans la
    boîte de clic.
  - Colonne d'actions : clip 57, frames 51/50/49/48/47 et variantes
    318/317/316/315/314 dans l'ordre Shop, Breeding, Collection, Social,
    Menu ; libellés 90/86/84/100/98 (`MessageHUD_Tools_*`, ordre C27 §8).
  - Héritage hors P=0 dessiné AVANT la colonne d'actions pour que les
    contrôles décodés restent au-dessus.
- **Textes** : clés `.LANG` uniquement (`MessageHUD_Name`, `VIP_Title_VIP`,
  `MessageHUD_Quest`, `MessageHUD_Tools`, `MessageHUD_Tools_*`), ombre
  noire (+1,+1) à 1/3, nom tronqué à 7 scalaires + `...`, repli `.LANG`.
  XP : zone fiche 9 (31,9 200×36), clip horizontal `(0,0,x+tronc(L×R),h)`
  puis frame 64, texte `x+tronc(L/2)+5, Y+2`, échelle 1, niveau 1 et
  niveau 2 à 0 % omis. Fondus décodés `name_alpha`/`xp_alpha` (bornes
  `49a844–4a9cac`, `4c3df0–4c3e30`, `4c4568`, élevée) ; `HudState.a00`
  initialisé à −500 (`5e0850`, élevée). Le pas `UI[cc0]` n'est pas décodé :
  le compteur reste statique (nom plein, XP masquée à l'état par défaut).
- **États/hitboxes** : `[a−2, a+w+2] × [b−2, b+h+2]` bornes incluses
  (`6642c0`/`663d7c`, élevée) ; +10 en X pour 52, 79 et les 5 actions
  (branche statique `*1982e88 = 0`, élevée sur le code, non vérifiée à
  l'exécution), borné à la zone logique. Les marges verticales des actions
  se recouvrent (91…186 / 181…273) : priorité aux fiches les plus élevées
  (83 < 85 < 87 < 91 < 99, visite inverse `5e05ac`). Variante de frame
  utilisée au survol/appui/focus (`5def8c` reconnaît 3 et 4) et contour
  de focus client. Plus de partage à mi-distance ni d'étirement d'infobulle.
- **Tiroirs** : `HudState { goals_open (UI+a28), tools_open (UI+a27) }`.
  GOALS bascule le tiroir gauche, STUFF le tiroir droit ; la colonne
  d'actions et ses libellés ne sont dessinés/cliquables que tiroir droit
  ouvert (`619cb0` refuse si UI+a27 nul). Callbacks décodés : 83/85/87/91
  → Collections/Nursery/Shop/Menu (fiches 83↔Collection, 85↔Breeding,
  87↔Shop), 99 → Social (client : Achievements, C12 non implémenté),
  6/11 → Shop (attribution par devise M, client Shop pour les deux),
  74 → Help (P=12), 95 → VillageStatus (cible client, M). Fiches 7 (P=51
  nom du village) et 17 (masquée) sans cible client : ignorées.
- **Héritage hors P=0 (C27 §9)** : zoom ±, plein écran et pied XP ne sont
  pas dans P=0. Conservés tels quels (pourcentages 938×522 historiques),
  placés sous les contrôles décodés pour ne pas bloquer la colonne
  d'actions ; documentés comme limite.
- **Câblage** : `scene_ui::village_hit` teste les hitboxes physiques
  (`s = H/640`, sans letterbox) et pilote clic/curseur ; la scène 938×522
  est reconstruite par `Controls::sync_hud` pour le focus clavier (F6/Entrée)
  et la pile de retour ; `main.rs` construit `HudLayout(S(screen))`, passe
  `HudState`, gère les commandes `hud_goals`/`hud_tools` (sons
  `sfx_ui_expand`/`sfx_ui_retract`) et exclut les clics monde sur les
  hitboxes décodées. Les autres écrans, `panel_shown`, `Nursery`,
  `quest_flow`, `ui_vip`, `ui_tutorial` et les raccourcis clavier restent
  inchangés.

## Fichiers touchés

- `crates/reborn-app/src/ui_hud.rs`
- `crates/reborn-app/src/scene_ui.rs`
- `crates/reborn-app/src/main.rs` (câblage minimal + un test adapté)
- `crates/reborn-app/src/textures.rs` (`hud_frame` + test)
- `crates/reborn-app/src/ui_reborn.rs` (`#[allow(dead_code)]` sur 3 helpers
  du kit commun devenus sans appelant)
- `docs/progress/integration-hud-1to1.md`

## Tests exécutés

- `bash tools/agent.sh env cargo test -p reborn-app --locked` : 117 réussis,
  0 échec (dont 6 tests `ui_hud` et 3 `scene_ui` adaptés/ajoutés : boîtes aux
  deux résolutions, hitboxes décodées, priorité des recouvrements, tiroirs
  fermé/ouvert, clés `.LANG`, fondus, `scene_rect` inverse du letterbox,
  frame HUD multi-modules et `FillRect`).
- `bash tools/agent.sh env ./dev agent check` : sortie 0 (build, tests
  workspace, Clippy, 142 tests Python OK).
- **Client release sur écran virtuel Xvnc** (`:121`, rendu logiciel,
  `REBORN_MODE=2`, `REBORN_NO_AUDIO=1`, cache `~/iav-cache` en lecture seule,
  profil isolé `/home/yatomi/tmp/c28/profile`), captures **hors dépôt** dans
  `/home/yatomi/tmp/c28/shots/` :
  - 1280×720 : `hud2-1280.png`, `stuff2-1280.png` — barre haute décodée
    (étoile/niveau, nom tronqué « L'Âge d... », plaque VIP, monnaies,
    `+`, menu, avatar), GOALS + badge, STUFF à droite, colonne d'actions
    ouverte par clic sur STUFF avec les 5 boutons (BOUTIQUE, NURSERIE,
    COLLECTION, AMIS, OPTIONS) et leurs libellés `.LANG`.
  - 938×522 : `hud-938.png`, `goals-938.png`, `stuff-938.png` — GOALS
    ouvre le tiroir gauche (6 entrées, placeholder orange frame 351) ;
    STUFF ouvre la colonne à droite (hitbox cliquée à x=889, y=475) ;
    clic sur BOUTIQUE (878,112) ouvre le panneau boutique
    (`shop-938.png`). Fermeture de la colonne revérifiée par clic STUFF.
  - Écarts constatés à l'écran : plaque VIP blanche/rim or au lieu du
    dégradé or (teinte/couleur d'origine non décodée) et disque couronne
    magenta (#A327A3) au lieu de marron ; bandeau central = `skin.bar`
    (sprite 903 absent) ; fond de colonne = `skin.plate` bleu (sprite 500
    absent) ; tiroir GOALS orange plein ; bouton `−` hérité visible à
    gauche de la colonne ; bande bleue du pied XP hérité visible en bas.
    Aucune de ces ressources n'est rapprochée dans C27.

## Limites / non vérifié

- Validation visuelle **partielle** : une seule session Xvnc, clics
  STUFF/GOALS/BOUTIQUE et resize 1280×720 → 938×522. Non testés à l'écran :
  les 4 autres actions (NURSERIE, COLLECTION, AMIS, OPTIONS), le clic VIP /
  avatar / `+` / menu / badge, le focus clavier F6/Entrée, le survol et les
  variantes appuyées, la barre XP à niveau > 1 (fondu et pourcentage),
  et 1168×730.
- Ressources non rapprochées dans C27 : 903 (bandeau central), 501 (tiroir
  GOALS), 500/200/201/202 (absentes du cache) → skin actuel conservé aux
  emplacements décodés. Teinte de la plaque/couronne VIP inconnue.
  Icônes de monnaie et fond du tiroir droit idem.
- Amplitude du glissement du tiroir gauche (`UI+a28`) non décodée : 297
  logique (M) pour amener la première entrée à x = 0 ; entrées 40…50 en
  frame 351 (frame 358 vide) ; libellés du tiroir inconnus.
- Ancrage à droite `Δ = largeur_logique − 960` : confiance M (C27 §1).
  C27 §4 donne 1003 px à 1280×720 pour STUFF/clip alors que la formule
  donne 1155 px ; la formule est appliquée (à trancher à l'écran).
- Pas `UI[cc0]` du fondu inconnu : pas d'animation de fondu (état static).
- `UI+11e84` (polices 0x51b…0x51f, échelles 0,7/0,9) non décodé en jeu :
  police client 1_000 et échelles préférées existantes conservées.
- `zoom ±` / plein écran / pied XP hors P=0 conservés, à retirer ou
  rattacher à une autre surcouche après vérification à l'écran.
- Appariement icône ↔ panneau (83/85/87) et appartenance VIP/avatar à
  confirmer par clic et capture.

## Points à contrôler à l'écran

1. 938×522 et 1280×720 : barre haute, nom, XP, niveau, VIP, médaillon,
   soldes/`+`, menu, GOALS/badge, STUFF alignés sur les captures #1/#5.
2. STUFF ouvre la colonne d'actions à droite (Shop, Breeding, Collection,
   Social, Menu) ; chaque clic ouvre le panneau attendu ; STUFF la referme.
3. GOALS ouvre/ferme le tiroir gauche et joue les sons expand/retract.
4. Marge de clic des actions (±12 en X, ±2 en Y), priorité dans le
   recouvrement vertical, curseur pointeur, focus clavier F6/Entrée.
5. Nom/XP : nom visible à l'état initial ; vérifier le fondu si le pas
   `UI[cc0]` est décodé plus tard.
6. Coins bas-droit : la colonne d'actions recouvre l'ancien zoom/plein
   écran ; vérifier qu'aucun clic parasite ne part vers `zoom_*`.
