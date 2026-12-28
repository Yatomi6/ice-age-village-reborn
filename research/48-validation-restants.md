# 48 — Validation des écrans restants (V8)

Note V8 du 26 décembre 2026, branche `agent/validation-restants`, base
`57107330e01237a6614f8dec79c1e7f8c7744b02` (« Intègre P4/V6/S3, attribue
R7/H4/V8 »). Elle exécute la checklist V4
([docs/validation/README.md](../docs/archive/validation/README.md),
[44-checklist-ecrans.md](44-checklist-ecrans.md)) sur les écrans non couverts
par V5 : succès, menu/aide, VIP/IAP/événements, statut/nom du village et
social, mini-jeux/Dino World/loterie. Rapport priorisé :
[docs/validation/rapport-v8.md](../docs/archive/validation/rapport-v8.md).

Rappel d'état : R6 (`agent/ecrans-client`) et R7
(`agent/textures-originales`) sont attribuées, non intégrées dans cette base.
Le client validé est celui de la base `5710733`. Aucun asset, sauvegarde,
texte `.LANG`, son ni capture n'entre dans le dépôt : captures, manifeste,
rapport et journaux restent locaux dans `~/iav-validation/`.

## 1. Protocole exécuté

- **Binaire** : `bash tools/agent.sh env cargo build --locked -p reborn-app`
  (réussi), lancé par
  `bash tools/agent.sh env target/debug/reborn-app ~/iav-cache`.
- **Données** : cache partagé `~/iav-cache` en lecture seule, extraction
  `~/iav-extracted`. Profil isolé
  `~/.local/state/reborn/agent/validation-restants/saves/` vidé avant la passe
  (profil vide : niveau 1, 500 pièces, 0 gland, 0/37 succès, 32 collections,
  1 320 quêtes, active `Decoration1`).
- **Langue** : français (`.LANG` `22.pak_001.bin`, 13 784 entrées).
- **Affichage** : Hyprland 0.56.2 (Wayland), fenêtre
  `miniquad-application` « Ice Age Village: Reborn — atlas viewer » flottante
  en `0,26`, capturée par `grim -g "0,26 1280x720"` puis, après
  redimensionnement de la même instance, `grim -g "0,26 938x522"`.
- **Ciblage** : une autre instance `reborn-app` (PID 2645640, laissée intacte)
  était déjà ouverte ; l'injection clavier et les captures ont été ciblées par
  le PID de l'instance V8 (2839849) via `hl.get_windows()` et
  `hl.dsp.send_key_state({mods="", key="...", state="down|up", window=w})`,
  avec `focus({window=w})` avant chaque envoi. Instant de capture : 0,8 s après
  l'appui.
- **Actions** : `Return` (quitter le titre), `Échap` (menu/pause attendu), `K`
  (succès), `M` (mini-jeux), `1` (Kung Fu Scrat attendu), `L` (déblocages
  L3), `H` (essai aide).
- **Extinction** : instance V8 tuée après la passe (`kill 2839849`).

## 2. Captures locales produites (hors Git)

Dossier `~/iav-validation/restants/`, 1280×720 sauf mention :

| Fichier | État / action | Constat |
|---|---|---|
| `14-titre.png` | Écran titre | Titre `SNS_Game_Title` + invite `MainContinue` ; fond en bandes dégradées ; glyphes magenta |
| `15-village.png` | Village après `Return` | HUD haut (JOUEUR, 500 pièces, 0 gland), badge 1, OBJECTIFS, panneau boutique `[P]` (verrouillages `21_002`), GOALS/STUFF ; bas de barre tronqué/chevauchement |
| `16-menu-pause-echap.png` | `Échap` | **Identique au village** (SHA-256 égal à `15-`) : aucun menu/pause |
| `17-succes.png` | `K` | Superposé `SUCCES [K]`, 37 entrées localisées, rectangle 600×581, recouvre OBJECTIFS ; « SUCCES » sans accent ; magenta |
| `18-minijeux-touche-M.png` | `M` | **Identique au village** (SHA-256 égal à `15-`) : menu mini-jeux injoignable |
| `19-minijeux-touche-1.png` | `1` après `M` | **Identique au village** : aucune partie lancée |
| `20-deblocages.png` | `L` | Panneau `DEBLOCAGES [L]` : 10 paliers `21_018` (Kung Fu 3, Social 6, Pirate Ship 11, Swipe 15, Hyrax 20, Holiday 22, Dino World 25, Sid 30, Dino unlock 35, Habitat 40) ; descriptions longues débordant sur le panneau boutique |
| `21-aide-touche-H.png` | `H` | **Identique au village** : aucune aide |
| `22-village-938x522.png` | Village à 938×522 | Même rendu à l'échelle de référence ; barre basse 58 px et panneau boutique tronquent/recouvrent |
| `23-succes-938x522.png` | `K` à 938×522 | 37 entrées tronquées par la barre basse et le bord de l'écran ; chevauche le panneau boutique |
| `24-deblocages-938x522.png` | `L` à 938×522 | Descriptions coupées à droite, chevauchant boutique et HUD |
| `25-minijeux-touche-M-938x522.png` | `M` à 938×522 | Village inchangé (aucun superposé visible) ; écart de 544 px avec `22-` dû à l'animation |

Écrans **non capturables** (aucune touche, aucun état ni panneau dans
`crates/reborn-app/src/main.rs`, ou entrée bloquée) : menu/pause, options,
langue, aide, crédits, contact, VIP, IAP, bonus quotidien, événements, statut
et nom du village, social, Kung Fu Scrat, Sid's Egg Rescue, Dino World,
loterie, popup de succès.

Journal local
`~/.local/state/reborn/agent/validation-restants/client.log` (aucune erreur de
chargement) :

- `world: 759 objects, 29 resolved sprites, 0 unresolved`
- `shop table 21_002: 621 effective prices`
- `progression L2: seuils 21_011=true labels 21_025=true bonus VIP 21_023=51 paliers 21_018=10 portes boutique=621`
- `minigame unlocks 21_018: kung_fu=3 sid=30 dino=25/35`
- `game session loaded: 759 objects, level 1 (500 coins, 0 acorns), 1320 quests, active=Some("Decoration1")`
- `collections: 32 defs, 0 complete; achievements: 0/37 unlocked`
- `ui font 1_000 via reborn-render: 161 mapped frames, source fonts/glyph-map.json`
- `audio: 381 sons, 14 événements aléatoires, volume 0.70`
- `leave main menu panels 0xc/0x12` (sortie du titre)

## 3. Résultats H2 (seuils stricts `threshold = 0`, `max_diff_ratio = 0`)

Manifeste local `~/iav-validation/suite-v8.json`, rapport
`~/iav-validation/rapport-v8.json`, diffs `~/iav-validation/diffs-v8/` :

| Scénario | Nature | Statut | Mesure |
|---|---|---|---|
| `identity_titre`, `identity_village_1280`, `identity_succes_1280`, `identity_deblocages_1280`, `identity_succes_938` | identité | `pass` | 0 px divergent, PSNR `inf` |
| `m_egal_village_1280` | `15-village` vs `18-M` | `pass` | 0 px divergent : `M` sans effet |
| `pause_egal_village_1280` | `15` vs `16-Échap` | `pass` | 0 px divergent : pas de pause |
| `aide_egal_village_1280` | `15` vs `21-H` | `pass` | 0 px divergent : pas d'aide |
| `touche1_egal_village_1280` | `15` vs `19-1` | `pass` | 0 px divergent : `1` sans effet |
| `m_egal_village_938` | `22` vs `25-M` | `fail` | 544 px divergents (0,111 %), MAE 0,079, PSNR 36,33 : animation du village (aucun superposé) |

`summary = {"total": 10, "pass": 9, "fail": 1, "error": 0}`, code de sortie 1.
Aucune paire originale/Reborn n'existe pour ces écrans ; H2 ne mesure ici que
la stabilité et les égalités locales, pas la conformité 1:1.

## 4. Écarts observés et corrections à faire

Priorité P0 (bloquant le 1:1), P1 (important), P2 (plus tard). Confiance
élevée sur les constats de capture et la lecture de `main.rs` ; provenance des
tables : cache local `~/iav-cache/tables/`.

### 4.1 P0 — Menu mini-jeux `M` toujours injoignable

- **Constat** : `18-minijeux-touche-M.png` identique octet pour octet à
  `15-village.png` ; à 938×522, `25-` diffère de `22-` de 544 px (0,111 %)
  uniquement par l'animation du village, aucun superposé. `19-` (`1`) identique
  au village.
- **Cause** : en mode village, `if is_key_pressed(KeyCode::M)`
  (`main.rs` l. 2481-2482) met `arcade_open = true`, puis le bloc
  `if arcade_open` de la **même image** exécute sa branche sans partie en
  cours (`sess.run() == None`) où
  `if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M)`
  (`main.rs` l. 2658-2666) remet `arcade_open = false`. Même défaut que V5
  (§4.2 de research/45), toujours présent sur la base `5710733`.
- **Correction** : traiter `M` dans une seule branche par image (mémoriser
  l'état `arcade_open` d'avant l'entrée, ou ouvrir dans le `else` de la branche
  de fermeture) ; tester menu → `1`/`2` → `Espace`/`X`/`Bas` → `P` → `Entrée`
  → `Échap`.

### 4.2 P0 — Écrans menu/pause, aide, options, crédits, contact absents

- **Constat** : `Échap` en village ne produit aucun changement (0 px divergent
  entre `15-` et `16-`) ; `H` non plus (`15-` vs `21-`). Aucun état ni panneau
  dans `main.rs` ; aucune clé `MainHelp_*`, `MainCredits_*`, `Contact_*` n'est
  utilisée. Le journal ne trace aucun panneau.
- **Correction** : implémenter le menu/pause et les sous-écrans avec les clés
  `Main*` (`MainResume`, `MainHelp`, `MainOptions`, `MainLanguage`,
  `MainQuit`…), l'aide (`21_026`, `MainHelp_*`), les crédits (`21_021`) et le
  contact (`21_027`), la pile de retour `FUN_0049e844`, les sons
  `sfx_ui_open`/`close`/`back`/`denied` et `m_title` au retour titre.

### 4.3 P0 — VIP, IAP, bonus quotidien et événements absents

- **Constat** : aucune clé `VIP_*`, `MessageIAP_*`, `MessageDaily*`,
  `MainComm*` dans `main.rs`. Seuls existent le chargement des tables
  (`bonus VIP 21_023=51` au journal) et le calcul du bonus VIP de montée de
  niveau (`level_up_events`/`level_up_message`, l. 1480-1540). Le panneau `L`
  n'expose que les paliers `21_018`.
- **Correction** : écrans VIP (niveau, paliers `21_022`, avantages `21_024`,
  récompenses `21_023`), messages IAP (`MessageIAP_*`), bonus quotidien
  (`IceAgeDailyBonus`, `MessageDaily*`), événements (`21_014`/`21_016`/
  `21_017`, `sfx_ui_commevent_win`, `sfx_ui_daily_bonus`,
  `sfx_ui_gold_vip_cue`) ; ne pas figer les champs numériques non décodés.

### 4.4 P0 — Statut/nom du village et social absents

- **Constat** : aucune clé `MessageVillageStatus_*`, `MessageVillageName_*`,
  `MessageHUD_Tools_Social` dans `main.rs` ; aucun panneau ni touche. La page
  `VillageStatus` de `reborn-render::scenes` (R5) n'est pas branchée dans
  l'application.
- **Correction** : brancher un panneau statut (catégories Animal, Safety,
  FunBuilding, Size, Reputation, Decoration), un écran de nom
  (`MessageVillageName_*`, validation `sfx_ui_confirm`, refus
  `sfx_ui_denied`) sur `IceAgeVillage`/`IceAgeMap` ; social sans backend avec
  état documenté (`server/` vide).

### 4.5 P0 — Glyphes texte magenta (régression R3 toujours ouverte)

- **Constat** : tous les libellés mêlent la teinte demandée et du magenta
  (titre `14-titre.png`, HUD, panneaux `17-`, `20-`).
- **Cause** : `load_font_source` (`main.rs` l. 484-509) charge l'atlas
  `1_000` brut sans conversion de la clé magenta `0x4444` en alpha ;
  `reborn_formats::font::magenta_key_to_alpha` existe
  (`crates/reborn-formats/src/font.rs` l. 50) mais n'est pas appliqué ici.
- **Correction** : convertir la clé avant `RenderFont::new` (ou exposer une
  texture convertie dans le cache) ; test de composition d'un glyphe teinté.
  À rapprocher de R7 (`agent/textures-originales`).

### 4.6 P0 — Rendu de remplacement et absence des éléments d'origine

- **Constat** : comme V5/V3, aucun élément d'interface d'origine : fond titre
  en bandes, rectangles HUD, panneaux noirs, glyphes/polices partiels, aucun
  art de panneau. Aucune référence originale pour les écrans V8.
- **Correction** : R6 (écrans) et R7 (textures) puis captures originales à
  résolution égale et même sauvegarde pour rejouer H2 avec `threshold = 0`.

### 4.7 P1 — Popup de succès absent

- **Constat** : `17-succes.png` et `23-succes-938x522.png` montrent la liste
  seule ; aucune occurrence de `Achievement_Popup_Complete` dans
  l'application ; `sfx_achievement` est joué au déblocage (`main.rs` l. 2839)
  sans affichage.
- **Correction** : afficher le popup (titre, description, récompense, bouton)
  sur `take_sns_notifications` et `sfx_achievement` ; prévoir `focused_hud`
  « nouveau succès » dans le flux de collecte.

### 4.8 P1 — Mise en page des superposés et de la barre basse

- **Constat** :
  - succès : panneau 600×581 dès `y=64` (`main.rs` l. 3267-3275) ; recouvre
    OBJECTIFS et passe sous la barre basse à 938×522 (entrées coupées
    `23-succes-938x522.png`) ;
  - déblocages : panneau 560 px dès `y=64` (`main.rs` l. 3392) ; descriptions
    longues (`21_018`) débordent à droite et chevauchent le panneau boutique
    (`20-`, `24-`) ;
  - barre basse fixe 58 px (`main.rs` l. 3467) : recouvre GOALS/STUFF et
    tronque les lignes ;
  - ligne boutique de la barre basse (`l. 3538`) trop longue, non tronquée.
- **Correction** : réserver la zone basse, dimensionner/défiler les listes
  (ex. hauteur max = `screen_height - bar_h - marge`), tronquer/retourner à la
  ligne selon la largeur, masquer la boutique et les panneaux de quête quand un
  superposé plein écran est ouvert.

### 4.9 P1 — Libellés techniques et identifiants bruts

- **Constat** : `[K]`, `[L]`, `[P]`, `[O]`, `[x]`/`[ ]`, `Recoltable: 0 [C]`,
  identifiant `ani_ovib...` en bas, ligne d'aide clavier.
- **Correction** : utiliser les noms localisés (`.LANG`), masquer les
  raccourcis et compteurs techniques hors mode diagnostic (F3/F5), retirer les
  crochets de sélection en capture 1:1.

### 4.10 P2 — Accents, sons, transitions, Dino World et loterie

- « SUCCES » sans accent (limite `1_000`, recherche/25) ; vérifier le rendu
  des titres accentués.
- `sfx_ui_open`/`sfx_ui_close` câblés pour `K`/`L`/`O` (`main.rs` l. 2440-2480)
  mais non écoutés ; `Transition::PANEL` 220 ms provisoire non mesurée ;
  `m_title` non vérifié.
- Dino World : `DinoWorldProgress` existe dans `reborn-core`
  (`crates/reborn-core/src/minigames.rs` l. 611+) mais aucun écran/route dans
  l'application ; aucun déblocage anticipé testé ; sauvegardes
  `IceAgeDinoMap`/`IceAgeDTData` non décodées.
- Loterie : `LotteryTier*` et sons `sfx_lottery_*` présents dans
  `reborn-core`, aucun panneau ni roue dans l'application ; ne pas inventer de
  probabilités/gains.
- Récompenses des mini-jeux : `RewardScale::default()` (aucun barème décodé,
  W1) — conforme à la règle « pas de valeur inventée », à documenter dans
  l'écran de résultats quand il sera atteignable.

## 5. Limites de la passe

- Seules deux références originales existent (HUD village 938×522) ; aucune
  pour les écrans V8 ; aucun émulateur/Waydroid lancé pour capturer l'original.
- Captures statiques sur profil vide niveau 1 : aucun succès débloqué, donc
  popup non déclenchable ; animations non figées (écart 0,111 % sur
  `m_egal_village_938` attribué au village animé, sans superposé visible) ;
  aucun son écouté ; actions souris non injectées.
- Une autre instance `reborn-app` était ouverte ; le ciblage par PID a évité
  de mélanger les fenêtres, mais la fenêtre de l'autre instance a été déplacée
  lors du premier essai de ciblage par titre (sans impact sur les fichiers du
  dépôt).
- Injection clavier via Hyprland/XWayland (`hl.dsp.send_key_state`), non
  portable hors Hyprland.

## 6. Prochaine vérification

1. Corriger l'entrée `M` (§4.1) et recapturer le menu, les deux mini-jeux,
   pause et résultats.
2. Convertir la clé magenta (§4.5) puis recapturer tous les états V5/V8.
3. Ajouter les écrans menu/aide, VIP/événements, statut village (§4.2-4.4) et
   le popup de succès (§4.7) ; recocher les checklists 07 à 11.
4. Capturer l'original à 1280×720 avec une sauvegarde identique, ajouter les
   scénarios H2 par écran et rejouer la non-régression avec `--baseline`.
