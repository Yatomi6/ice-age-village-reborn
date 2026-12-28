# 45 — Première passe de validation des écrans (V5)

Note V5 du 26 décembre 2026, branche `agent/validation-ecrans`, base
`52de9a960cb59da842a73621e9b37bcf09f34a4d` (intègre R3/N4/V4/P3). Elle exécute
la checklist V4 ([docs/validation/README.md](../docs/archive/validation/README.md),
[44-checklist-ecrans.md](44-checklist-ecrans.md)) sur le client courant et
compare les captures avec les seules références originales disponibles via le
harnais H2 ([35-validation-1to1.md](35-validation-1to1.md),
`tools/playthrough_scenarios.py`).

Aucune capture, sauvegarde, table ni texte `.LANG` n'entre dans le dépôt : les
images et journaux restent dans `~/iav-validation/`, les valeurs de table sont
citées par fichier et ligne de table.

## 1. Protocole exécuté

- **Binaire** : `bash tools/agent.sh env cargo build --locked -p reborn-app`,
  puis `bash tools/agent.sh env target/debug/reborn-app ~/iav-cache`.
- **Données** : cache partagé `~/iav-cache` en lecture seule, extraction
  `~/iav-extracted` (défaut). Profil isolé
  `~/.local/state/reborn/agent/validation-ecrans/saves/` vidé avant la passe
  (aucune sauvegarde : 0 quête dans `IceAgeQuestStatuses`, quête active
  `Decoration1`, 32 collections, 0/37 succès, niveau 1, 500 pièces, 0 glands).
- **Langue** : français (`.LANG` `22.pak_001.bin`, 13 784 entrées).
- **Affichage** : Hyprland 0.56.2 (Wayland), écran 1920×1080, espace 9 isolé,
  fenêtre `miniquad-application` « Ice Age Village: Reborn — atlas viewer »
  flottante en `0,26`, capturée par `grim -g` à :
  - **1280×720** (taille native de `window_conf`), 13 états ;
  - **938×522** (résolution des références Android), 5 états, après
    redimensionnement de la même instance.
- **Touches** : injection `hyprctl eval` /
  `hl.dispatch(hl.dsp.send_key_state({mods="", key="...", state="down|up",
  window=w}))`. Particularités vérifiées :
  - `focus({window=w})` est nécessaire avant chaque envoi, sinon la touche n'est
    pas reçue par la fenêtre XWayland ;
  - `key="Return"` (et non `KEY_RETURN`) déclenche la sortie du titre ;
  - le nom court `w` doit être réattaché dans chaque appel `hyprctl eval`.
- **Instant de capture** : au moins 0,5 s après l'action (0,8 s après un appui
  clavier), animations stabilisées.
- **Harnais H2** :

```bash
python3 tools/playthrough_scenarios.py ~/iav-validation/suite.json \
  --report ~/iav-validation/rapport-v5.json --diff-dir ~/iav-validation/diffs
# code de sortie 1
```

- Les captures V3 ont été archivées dans `~/iav-validation/archive-v3/` avant
  la passe ; les captures V5 sont dans `~/iav-validation/client/`.

## 2. Captures locales produites (hors Git)

| Fichier local (`~/iav-validation/client/`) | État / action | Résolution | Constat |
|---|---|---|---|
| `01-titre.png` | Écran titre, avant `Return` | 1280×720 | Titre `SNS_Game_Title` et invite `MainContinue` dessinés ; fond en bandes dégradées de remplacement ; glyphes corrompus en magenta (voir §4.1) |
| `02-village.png` | Village après `Return` | 1280×720 | HUD haut (nom, pièces 500, glands 0), bandeau quête active, panneau boutique latéral ouvert (1/444), GOALS/STUFF vectoriels, badge niveau 1, un Sid et des arbres |
| `03-boutique.png` | `P` (sélection suivante) | 1280×720 | Panneau latéral seule (2/444) ; pas d'onglets `Mainstore_category_*`, pas de fiche objet |
| `04-collections.png` | `O` | 1280×720 | Superposé collections : 32 entrées avec compteurs et récompense, rectangle noir, recouvre le bandeau quête |
| `05-succes.png` | `K` | 1280×720 | Superposé succès : 37 entrées, rectangle noir, recouvre le bandeau quête |
| `06-minijeux-touche-m.png` | `M` | 1280×720 | **Identique à l'état boutique** : le superposé mini-jeux ne s'ouvre pas (voir §4.2) |
| `07-village-collecte.png` | `C` | 1280×720 | Aucun objet prêt à collecter dans le profil neuf : aucune récompense, aucun changement visible |
| `08-village-sauvegarde.png` | `S` | 1280×720 | Mention de sauvegarde affichée en bas ; journal : `saved snapshot blocks -> .../IceAgeMap` |
| `09-village-938x522.png` | Village même état, fenêtre redimensionnée | 938×522 | Même rendu à l'échelle de référence ; barre basse 58 px et panneau boutique recouvrent GOALS/STUFF et tronquent les lignes |
| `10-boutique-938x522.png` | `P` | 938×522 | Panneau boutique toujours latéral seul |
| `11-collections-938x522.png` | `O` | 938×522 | Superposé collections recouvre le bandeau quête et passe sous la barre basse |
| `12-succes-938x522.png` | `K` | 938×522 | Idem succès ; libellé « SUCCES » sans accent (limite du jeu de glyphes) |
| `13-minijeux-touche-m-938x522.png` | `M` | 938×522 | Identique à l'état boutique 938 : mini-jeux injoignables |

Écrans **non capturables** dans le client courant (aucune touche ni panneau dans
`crates/reborn-app/src/main.rs`) : nurserie, liste/détail de quêtes, menu/pause
et options/aide/crédits/contact, VIP/IAP/bonus quotidien/événements, statut et
nom du village, social, Dino World, loterie, onglets de boutique, fiche objet.
Les mini-jeux Kung Fu Scrat et Sid's Egg Rescue ont du code de menu et de jeu
(U1/N4) mais l'entrée `M` est cassée (§4.2), donc aucune capture de jeu n'est
possible.

Journal client local `~/iav-validation/logs/v5-client.err` (aucune erreur de
chargement) :

- `world: 759 objects, 29 resolved sprites, 0 unresolved`
- `shop table 21_002: 621 effective prices`
- `minigame unlocks 21_018: kung_fu=3 sid=30 dino=25/35`
- `game session loaded: 759 objects, level 1 (500 coins, 0 acorns), 1320 quests, active=Some("Decoration1")`
- `collections: 32 defs, 0 complete; achievements: 0/37 unlocked`
- `ui font 1_000 via reborn-render: 161 mapped frames, source fonts/glyph-map.json`
- `audio: 381 sounds, 14 événements aléatoires, volume 0.70`
- `leave main menu panels 0xc/0x12`, puis `saved snapshot blocks -> ...`

## 3. Résultats H2 (seuils stricts `threshold = 0`, `max_diff_ratio = 0`)

Manifeste local `~/iav-validation/suite.json`, rapport
`~/iav-validation/rapport-v5.json`, diffs `~/iav-validation/diffs/`. Références
originales : `orig/iav_screen.png` et `orig/iav_screen_xp.png` (938×522, HUD
village original, état de jeu différent : niveau 2, autre joueur, autres
soldes et objets).

| Scénario | Statut | Mesure |
|---|---|---|
| `reference_village_full` | `fail` | 938×522, 489 552 px divergents (99,983 %), MAE 67,612, PSNR 8,21 |
| `reference_village_hud_top` (crop `0,0,938,120`) | `fail` | 112 531 px divergents (99,974 %), MAE 90,542, PSNR 6,87 |
| `reference_village_hud_bottom` (crop `0,420,938,102`) | `fail` | 95 676 px divergents (100 %), MAE 91,724, PSNR 6,42 |
| `reference_village_xp_full` | `fail` | 489 538 px divergents (99,980 %), MAE 67,346, PSNR 8,24 |
| `identity_village_938` | `pass` | identité, 0 px divergent, PSNR `inf` |
| `identity_collections_938` | `pass` | identité, 0 px divergent, PSNR `inf` |

`summary = {"total": 6, "pass": 2, "fail": 4, "error": 0}`, code 1. Les quatre
`fail` ne sont pas des `size mismatch` : cette passe a produit la paire à
résolution égale qui manquait à V3, mais l'écart visuel est total (état de
village, fond, HUD, polices, sprites, aucun élément d'interface commun). Les
deux `pass` d'identité vérifient le harnais et la stabilité des captures.

## 4. Écarts observés et corrections à faire

Priorité P0 (bloquant le 1:1), P1 (important), P2 (plus tard). Confiance :
capture directe du client (élevée sur le constat), valeurs de table lues dans
`~/iav-cache/tables/21_002.bin` (élevée), cause de code ponctuelle indiquée.

### 4.1 P0 — Glyphes texte corrompus en magenta (régression R3)

- **Constat** : sur toutes les captures, chaque libellé mêle la couleur voulue
  et des pixels magenta. Exemple titre : teinte demandée `(255,244,214)`
  (`draw_label`, `main.rs` l. 1973), pixels observés `(255,0,214)` à
  `(255,244,214)`. Même effet sur `CONTINUER` (`(180,220,255)` →
  `(180,0,255)`), le HUD, les panneaux et les mini-jeux.
- **Cause identifiée** : le cache expose `textures/1_000.png` avec la clé
  magenta d'origine (pixels `(255, g, 255)` où `g` porte la couverture, format
  BSPRITE `0x4444`). V3 appliquait `magenta_key_to_alpha(raw)` avant de créer
  les textures (`load_ui_font`, base `45a0d08`). R3 charge cette texture brute
  via `load_font_source` (`main.rs` l. 477-496) et `reborn_render::Font` sans
  conversion magenta → alpha. Confiance élevée (pixels PNG relus + diff V3/R3).
- **Correction** : convertir la clé magenta en alpha pour les atlas dont
  l'en-tête BSPRITE vaut `0x4444` (import I2 ou chargement `Atlas` dans
  `main.rs`), ou exposer dans le cache une texture déjà convertie ; ajouter un
  test `reborn-render` comparant un glyphe composé à la teinte attendue.

### 4.2 P0 — Menu mini-jeux `M` injoignable (ouverture et fermeture dans la même image)

- **Constat** : `06-minijeux-touche-m.png` est octet pour octet identique à
  `03-boutique.png` ; `13-minijeux-touche-m-938x522.png` identique à
  `10-boutique-938x522.png`. Aucun superposé ne s'affiche.
- **Cause identifiée** : en mode village, `if is_key_pressed(KeyCode::M)`
  (`main.rs` l. 2186) met `arcade_open = true`, puis le bloc `if arcade_open`
  de la même image exécute sa branche sans partie en cours (`sess.run() ==
  None`) où `if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M)`
  (`main.rs` l. 2358) remet `arcade_open = false` et joue `sfx_ui_close`.
  L'appui est donc consommé dans l'image de son ouverture. Confiance élevée
  (lecture du code + captures identiques).
- **Correction** : traiter `M` dans une seule branche par image (par ex. bloc
  `else` ou consommer l'événement une fois, ou ne fermer que si le menu était
  déjà ouvert avant l'image). Documenter les touches `1`/`2`/`Espace`/`P`/
  `Entrée`/`Échap` dans l'action de test de `11-mini-jeux.md`.
- **Impact** : les checklists `11-mini-jeux.md` (menu, Kung Fu Scrat, Sid's Egg
  Rescue) restent non exécutables ; le code de jeu U1/N4 n'est pas atteignable
  au clavier.

### 4.3 P0 — Rendu de remplacement et absence des éléments originaux

- **Constat H2** : écart total sur les zones fixes (barre haute 99,97 %,
  bas 100 %, plein écran 99,98 %) à résolution égale.
- **Éléments manquants côté client** (captures `01` à `13`) : fond et logo
  titre, sol de neige et carte isométrique d'origine, barre HUD originale
  (VIP, avatar, social, boutons hexagonaux GOALS/STUFF), bulles de collecte
  aux formes et positions d'origine, polices/glyphes accentés d'origine,
  panneaux avec cadres/assets d'origine.
- **Ce qui existe** : bandes dégradées du titre, rectangles bleus/oranges,
  cercles vectoriels pour pièces/glands/badge/bulles, panneaux noirs
  translucides, sprites d'arbres et de Sid provenant des atlas (composés par
  `reborn-render`).
- **Correction** : couvrir par le rendu 1:1 (R2/D2/I1) : fond titre, barre
  haute mesurée `83,0–777,44` sur 938×522, boutons GOALS/STUFF, badges,
  panneaux et textes issus des atlas ; conserver la conversion de format
  (§4.1). Ne pas relâcher les seuils H2 avant une paire d'état identique.

### 4.4 P0 — Écrans et panneaux absents ou incomplets

| Checklist | État constaté | Correction attendue |
|---|---|---|
| `01-titre-chargement.md` | Titre présent (clés `.LANG` utilisées, `m_title`/`0x22` et sortie `0x0c` câblées N4), mais fond/logo de remplacement, pas d'écran de chargement (`MainMiscLoading`/`MainMiscTapToCont`), pas de reprise de sauvegarde visible | Art et logo d'origine, écrans chargement/téléchargement, vérifier reprise sauvegarde |
| `02-hud-village.md` | HUD partiel : nom, pièces, glands, badge, bandeau quête, GOALS/STUFF ; pas de VIP/avatar/social, formes vectorielles, bulles simplifiées | Rendu 1:1 des boîtes mesurées, bulles et popups |
| `03-boutique.md` | Panneau latéral défilant seul (`P`), pas d'onglets `Mainstore_category_*`, pas de fiche/confirmation/verrou/vente UI | Panneau complet avec onglets, fiche, achat/vente/verrou |
| `04-quetes.md` | Bandeau quête active (1 tâche) seulement ; tampon `Quest_Task_<t>` ; pas de liste/détail/tutoriels/popups | Écran liste/détail et popups |
| `05-nurserie.md` | Absent (aucune touche, aucun panneau) | Panneau nurserie 3 emplacements |
| `06-collections.md` | Superposé `O` 32 entrées, compteurs/récompense ; pas de détail, popup de complétion ni partage ; recouvrements | Détail, complétion, mise en page |
| `07-succes.md` | Superposé `K` 37 entrées ; pas de popup de succès ; « SUCCES » sans accent | Popup, accents/glyphes |
| `08-menu-aide.md` | Absent (seul le titre existe) | Menu/pause, options, langue, aide, crédits, contact |
| `09-vip-iap-evenements.md` | Absent | VIP, IAP, bonus quotidien, événements |
| `10-statut-village.md` | Absent | Statut, nom du village, social |
| `11-mini-jeux.md` | Code présent mais entrée `M` cassée (§4.2) ; Dino World et loterie absents ; récompenses non décodées | Corriger `M`, vérifier les HUD, documenter les barèmes non décodés |

### 4.5 P1 — Prix de boutique affichés à 0 pour les entrées non « disponibles »

- **Constat** : panneau boutique, plusieurs lignes affichent `0` au lieu du prix
  de `21_002` : `ani_aardvark` (prix table 140000), `ani_armadillo` (11000),
  `ani_beaver` (3000). Les entrées de catégorie 0 (ex. `ani_aardvark2` 30,
  `ani_aardvark3` 100000, `ani_theropod` 500) affichent leur prix.
  V3 affichait 140000 / 11000 / 3000 (prix direct de la table).
- **Cause probable (confiance moyenne)** : `Simulation::quote` refuse
  l'entrée via `ShopItemExtended::is_available` (`crates/reborn-formats/src/
  shop.rs` l. 118-136) qui interprète `base.category` comme niveau requis
  (`category != 0 && player_level < category`). Les entrées de catégorie 17,
  7, 2 sont refusées au niveau 1 ; le panneau fait
  `cost.map(...).unwrap_or(0)` (`main.rs` l. 2866 et 3099) et affiche donc `0`
  en rouge au lieu du prix ou d'un état verrouillé.
- **Correction** : confirmer la sémantique du champ `category` de `21_002`
  (catégorie de rayon vs niveau requis, `research/24` §3.1) ; en attendant, ne
  jamais afficher `0` : afficher le prix effectif de la table et un état
  verrouillé distinct, ou corriger la règle de disponibilité.

### 4.6 P1 — Mise en page et débordements (repris de V3, toujours ouverts)

- À 1280×720 comme à 938×522, la barre basse fixe de 58 px
  (`main.rs` l. 3053 et suivantes) recouvre GOALS/STUFF et tronque les lignes
  longues (`09-village-938x522.png`, `10-boutique-938x522.png`).
- Les superposés collections/succès (rectangles 520/600 px dès `y=64`)
  recouvrent le bandeau quête et passent sous la barre basse
  (`11-collections-938x522.png`, `12-succes-938x522.png`).
- À 938×522, les pastilles pièces/glands et le badge se chevauchent
  (`09-village-938x522.png`) ; le libellé `MessageHUD_Quest` (plus long que
  l'hexagone GOALS) déborde de la boîte mesurée.
- **Correction** : réserver la zone basse, tronquer ou retourner à la ligne
  dans chaque colonne, masquer les lignes techniques en capture de conformité,
  et vérifier la projection `sx = w/938`, `sy = h/522` hors ratio 16:9.

### 4.7 P2 — Libellés techniques et identifiants bruts dans les écrans de conformité

- Ligne basse : identifiant brut `ani_aardvark2` au lieu du nom localisé,
  suffixes `[P]`, `[O]`, `[K]`, lignes d'aide clavier et compteurs techniques
  (`Recoltable`, `Niv`, `XP`) visibles dans toutes les captures.
- `SUCCES` sans accent (limite connue `1_000`, `research/25`), accents repliés
  ailleurs ; le titre affiche une apostrophe droite (`L'Age`).
- **Correction** : utiliser la clé `.LANG` des éléments dans la ligne basse,
  retirer ou masquer les libellés de diagnostic/suffixes de touche en mode
  capture (F3/F5 ou option de mod), traiter les glyphes accentués (D2/F2).

### 4.8 P2 — Titre, quêtes et divers

- Titre : pas de musique audible vérifiée (seuls les appels N4 sont câblés),
  pas de contrôles d'options, pas de fondu mesuré (durée 0,22 s provisoire,
  confiance basse).
- Bandeau quête : une seule tâche, pas de mise à jour sans saut de mise en
  page vérifiée, pas de son de quête vérifié.
- Collecte `C` : sans objet prêt dans le profil neuf, aucune preuve visuelle de
  récompense ou de son ; `X` (vendre) et le placement souris n'ont pas été
  exercés (aucune sélection).
- Audio : chargement de 381 sons et 14 événements aléatoires confirmé au
  journal, mais aucun son n'a été vérifié à l'oreille ni par mesure.

## 5. Limites de la passe

- Seules deux références originales existent (`iav_screen.png`,
  `iav_screen_xp.png`, 938×522, HUD village). Aucune référence originale pour le
  titre, la boutique, les quêtes, la nurserie, les collections, les succès, le
  menu ou les mini-jeux ; aucun émulateur/Waydroid n'a été lancé pour capturer
  l'original à 1280×720.
- Les références et le client diffèrent par l'état de jeu (niveau 2 vs 1,
  joueur, soldes, objets) en plus du rendu ; H2 mesure donc un écart global,
  pas une régression imputable à un seul élément.
- Les captures sont statiques (animations stabilisées) : durées de fondu,
  transitions et dynamique des bulles non mesurées.
- L'injection clavier passe par Hyprland/XWayland ; `M` a été testé avec
  `key="M"` et `key="m"`, et l'échec s'explique par le code (§4.2). Les
  actions souris (sélection, vente, placement) n'ont pas été injectées.
- Les sons et la musique ne sont pas écoutés ; seul le journal de chargement
  audio est constaté.
- Le contrôle `C` n'a produit aucun effet visible faute d'objet prêt dans un
  profil vide ; il reste à rejouer avec une sauvegarde contenant un objet prêt.

## 6. Prochaine vérification

1. Corriger §4.1 (magenta → alpha) et §4.2 (`M`), puis recapturer les mêmes
   états ; vérifier que `06-minijeux-touche-m.png` diffère de l'état village et
   que le texte rend la teinte demandée.
2. Corriger §4.5 (prix 0) et rejouer la comparaison avec les valeurs de
   `21_002`.
3. Capturer l'original à 1280×720 sur Waydroid/émulateur avec une sauvegarde
   identique (profil vide ou copie privée), ajouter les scénarios H2 par écran
   et rejouer `suite.json` avec les mêmes seuils stricts.
4. Rejouer la non-régression H2 après chaque changement de rendu ; tout `pass`
   devenant `fail`/`error` est une régression.
