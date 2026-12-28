# 50 — Validation après R7 (textures originales et P0)

Note V9 du 26 décembre 2026, branche `agent/validation-post-r7`, base
`e07c9e3d29450bdb4668ff1c28578f0a2d1374d2` (« Intègre V8, attribue V9
(validation post-R7) »), qui intègre H4/R7 (`agent/textures-originales`,
commits `0eb6793`, `a94ad54`) et V8 (`agent/validation-restants`). R6
(`agent/ecrans-client`) n'est pas intégrée. Elle rejoue la passe V5/V8 sur le
client avec les textures originales, mesure l'amélioration H2, vérifie les
P0 (glyphes magenta, menu mini-jeux, prix boutique à 0) et produit un rapport
priorisé : [docs/validation/rapport-v9.md](../docs/archive/validation/rapport-v9.md).
Aucun asset, sauvegarde, texte `.LANG`, son ni capture n'entre dans le dépôt :
captures, manifeste, rapport et journaux restent locaux dans
`~/iav-validation/post-r7/`.

## 1. Protocole exécuté

- **Binaire** : `bash tools/agent.sh env cargo build --locked -p reborn-app`
  (réussi), lancé par
  `bash tools/agent.sh env target/debug/reborn-app ~/iav-cache`.
- **Données** : cache partagé `~/iav-cache` en lecture seule, extraction
  `~/iav-extracted`. Profil isolé
  `~/.local/state/reborn/agent/validation-post-r7/saves/` vidé avant la passe
  (profil vide : niveau 1, 500 pièces, 0 gland, 0/37 succès, 32 collections,
  1 320 quêtes, active `Decoration1`).
- **Langue** : français (`.LANG` `22.pak_001.bin`, 13 784 entrées).
- **Affichage** : Hyprland 0.56.2 (Wayland), fenêtre
  `miniquad-application` « Ice Age Village: Reborn — atlas viewer » de
  l'instance V9 ciblée par PID, déplacée en espace 8, flottante en `0,26`,
  `1280×720` puis `938×522`. Captures `grim -g "0,26 1280x720"` puis
  `"0,26 938x522"`.
- **Ciblage clavier** : `hl.get_windows()` filtré par PID, `focus({window=w})`
  puis `hl.dsp.send_key_state({mods="", key="...", state="down|up",
  window=w})`, attente 0,8 s avant capture.
- **Actions** : `Return` (quitter le titre), `P` (boutique suivante),
  `O` (collections), `K` (succès), `M` (mini-jeux), `Key1` (Kung Fu Scrat
  attendu), `Échap` (menu/pause attendu), `H` (aide attendue), `L`
  (déblocages L3).
- **Incident pendant la passe** : le bureau actif a changé pendant la capture
  `09-` et pendant un premier `17-` (fenêtres d'autres agents capturées à la
  place du client). Ces captures ont été supprimées/invalidées et reprises
  (`16-` à `18-`) avec contrôle `hyprctl activeworkspace == 8` juste avant et
  après `grim`. `09-` n'existe plus dans l'archive locale. Une autre instance
  `reborn-app` (PID 2645640) est restée ouverte et n'a pas été touchée.
- **Extinction** : instance V9 tuée après la passe.

## 2. Captures locales produites (hors Git)

Dossier `~/iav-validation/post-r7/captures/`, 1280×720 sauf mention :

| Fichier | État / action | Constat |
|---|---|---|
| `01-titre.png` | Écran titre | Fond original `30_003` module 2 (`approx.`, R7), titre localisé `SNS_Game_Title` et `CONTINUER` en glyphes sains (aucun magenta) ; pas de logo (texte localisé). |
| `02-village.png` | Village après `Return` | HUD : nom, pièces 500, gland 0, barre/plaquettes/icônes originales R7, GOALS/STUFF sprites ; OBJECTIFS ; panneau boutique `1/444` avec libellés localisés et états `verrouille: niveau …` ; 0 pixel magenta. |
| `03-boutique.png` | `P` | Panneau boutique `2/444` (`ani_aardvark` 30 pièces en barre basse) ; toujours pas d'onglets ni fiche objet (R6 non intégrée). |
| `04-collections.png` | `O` | Superposé 32 collections localisées, compteurs, préfixes `[ ]`, titre `COLLECTIONS [O]` ; recouvre OBJECTIFS, lignes basses masquées. |
| `05-succes.png` | `K` | Superposé 37 succès localisés `[ ]`, titre `SUCCES [K]` (sans accent), recouvre OBJECTIFS et passe sous la barre basse. |
| `06-minijeux-touche-m.png` | `M` | **Identique** à `03-boutique.png` (SHA-256 `52c4b6cc58c9a8d7…`) : aucun menu mini-jeux. |
| `07-minijeux-touche-1.png` | `1` après `M` | **Identique** à `03-boutique.png` : aucune partie lancée. |
| `08-menu-pause-echap.png` | `Échap` | **Identique** à `03-boutique.png` : aucun menu/pause. |
| `10-deblocages.png` | `L` | 10 paliers `21_018` ; descriptions longues débordant sur le panneau boutique. |
| `11-village-938x522.png` | Village 938×522 | Rend à l'échelle de référence ; barre basse/panneau tronquent les lignes ; glyphes sains. |
| `12-boutique-938x522.png` | `P` 938×522 | Panneau `3/444`, lignes coupées à droite. |
| `13-collections-938x522.png` | `O` 938×522 | 32 entrées ; recouvre presque tout le HUD, dernières lignes sous la barre. |
| `14-succes-938x522.png` | `K` 938×522 | 37 entrées ; recouvre boutique et HUD, bas tronqué. |
| `15-minijeux-touche-m-938x522.png` | `M` 938×522 | **Identique** à `12-boutique-938x522.png` (SHA-256 `99919404a2a4a411…`). |
| `16-village-1280.png` | Village 1280×720 (reprise) | État boutique `3/444`, base des contrôles `H`/`Échap`. |
| `17-aide-touche-H.png` | `H` | **Identique** à `16-village-1280.png` (SHA-256 `7f4d3f44c63425ed…`) : aucune aide. |
| `18-menu-pause-echap.png` | `Échap` | **Identique** à `16-village-1280.png` : aucun menu/pause. |

Écrans **non capturables** (aucune touche, aucun état ni panneau dans
`crates/reborn-app/src/main.rs` ou entrée bloquée) : menu/pause, options,
langue, aide, crédits, contact, VIP, IAP, bonus quotidien, événements,
statut/nom du village, social, Kung Fu Scrat, Sid's Egg Rescue, Dino World,
loterie, popup de succès, onglets/fiche boutique, nurserie, liste/détail de
quêtes.

Journal local `~/iav-validation/post-r7/logs/client.err` et
`~/.local/state/reborn/agent/validation-post-r7/client.log` (aucune erreur de
chargement) :

- `world: 759 objects, 29 resolved sprites, 0 unresolved`
- `shop table 21_002: 621 effective prices`
- `progression L2: seuils 21_011=true labels 21_025=true bonus VIP 21_023=51 paliers 21_018=10 portes boutique=621`
- `minigame unlocks 21_018: kung_fu=3 sid=30 dino=25/35`
- `game session loaded: 759 objects, level 1 (500 coins, 0 acorns), 1320 quests, active=Some("Decoration1")`
- `collections: 32 defs, 0 complete; achievements: 0/37 unlocked`
- `ui font 1_000 via reborn-render: 161 mapped frames, source fonts/glyph-map.json`
- `audio: 381 sons, 14 événements aléatoires, volume 0.70`
- `leave main menu panels 0xc/0x12`

## 3. Résultats H2 (seuils stricts `threshold = 0`, `max_diff_ratio = 0`)

Manifeste local `~/iav-validation/suite-post-r7.json`, rapport
`~/iav-validation/rapport-post-r7.json`, diffs `~/iav-validation/post-r7/
diffs/`. Résumé : `{"total": 20, "pass": 13, "fail": 7, "error": 0}`, code
de sortie 1.

### 3.1 Références originales (938×522) — avant V5 / après V9

| Scénario | V5 (rapport-v5.json) | V9 | Delta |
|---|---|---|---|
| `reference_village_full` | 474 398 px (99,983 %), MAE 67,612, PSNR 8,21 | 474 702 px (96,950 %), MAE 63,280, PSNR 8,65 | ratio −3,03 pts, MAE −4,33 |
| `reference_village_hud_top` | 112 531 px (99,974 %), MAE 90,542, PSNR 6,87 | 109 199 px (97,014 %), MAE 69,582, PSNR 8,48 | MAE −20,96 |
| `reference_village_hud_bottom` | 95 676 px (100 %), MAE 91,724, PSNR 6,42 | 93 015 px (97,219 %), MAE 92,125, PSNR 6,43 | MAE +0,40 |
| `reference_village_xp_full` | 489 538 px (99,980 %), MAE 67,346, PSNR 8,24 | 474 572 px (96,923 %), MAE 63,249, PSNR 8,66 | ratio −3,06 pts, MAE −4,10 |

Les quatre scénarios restent `fail` : aucune conformité 1:1 n'est atteinte.
La hausse du pourcentage d'écart « denses » et la baisse de MAE viennent de
la nouvelle barre HUD/sprites et des glyphes corrigés, mais fond, caméra,
contenu du profil et géométrie diffèrent encore (état de jeu original
différent : niveau 2, autre joueur, autres soldes).

### 3.2 Client V5 → client V9 (mêmes états, même résolution)

| Scénario | Mesure |
|---|---|
| `v5_vs_r7_village_938` | `fail`, 422 676 px (86,325 %), MAE 20,589, PSNR 13,73 |
| `v5_vs_r7_collections_938` | `fail`, 410 199 px (83,776 %), MAE 23,942, PSNR 12,99 |
| `v5_vs_r7_titre_1280` | `fail`, 912 101 px (98,969 %), MAE 74,441, PSNR 9,50 |

### 3.3 Identité, stabilité et égalités

| Scénario | Résultat |
|---|---|
| `identity_titre_1280`, `identity_village_1280`, `identity_collections_1280`, `identity_succes_1280`, `identity_deblocages_1280`, `identity_village_938`, `identity_collections_938` | `pass`, 0 px, PSNR `inf` |
| `m_egal_boutique_1280` (`03` vs `06`) | `pass`, 0 px : `M` sans effet |
| `touche1_egal_boutique_1280` (`03` vs `07`) | `pass`, 0 px : `1` sans effet |
| `pause_egal_etat_1280` (`03` vs `08`) | `pass`, 0 px : `Échap` sans effet |
| `aide_egal_village_1280` (`16` vs `17`) | `pass`, 0 px : `H` sans effet |
| `pause_egal_village_1280` (`16` vs `18`) | `pass`, 0 px : `Échap` sans effet |
| `m_egal_boutique_938` (`12` vs `15`) | `pass`, 0 px : `M` sans effet |

### 3.4 Comptage des pixels magenta

Comptage local (`tools/compare_captures.py`, critère `R≥200, B≥200, G≤60`) :

| Capture | V5 | V9 |
|---|---:|---:|
| Titre 1280 | 7 696 | **0** |
| Village 938 | 5 713 | **0** |
| Collections 938 | 23 067 | **0** |
| Succès 938 | 10 379 | **0** |

Confirmé visuellement sur `01-titre.png`, `02-village.png`,
`11-village-938x522.png`, `13-collections-938x522.png`,
`14-succes-938x522.png`.

## 4. Vérification des P0 et écarts restants

### 4.1 P0 glyphes magenta — **résolu**

`textures::prepare` (`crates/reborn-app/src/textures.rs` l. 4-8) convertit la
clé magenta `0x4444` en alpha (`reborn_formats::font::magenta_key_to_alpha`)
et `load_atlases` l'appelle avec le format BSPRITE (`main.rs` l. 107) avant
`Texture2D::from_image`. Confiance élevée : pixels des captures V9 +
comptage + test unitaire `keyed_coverage_is_applied_once_only_to_4444`.

### 4.2 P0 menu mini-jeux `M` — **toujours ouvert (bloquant)**

Captures `06-`/`15-` identiques aux états boutique (`03-`/`12-`), et `07-`
(`1`) identique à `03-`. Cause dans `main.rs` : ouverture sur
`is_key_pressed(KeyCode::M)` l. 2450-2452 (`arcade_open = true`), puis dans
la même image `if arcade_open` l. 2497 entre dans la branche sans partie
(`else` l. 2624) qui referme sur `M` (`l. 2629-2630`). Correction : traiter
`M` dans une seule branche par image ; ne pas modifier `main.rs` ici.

### 4.3 P0 prix boutique `0` — **résolu pour le cas V5, repli résiduel**

- V5 affichait `0` pour les entrées refusées par `is_available` (catégorie
  > niveau). En V9, `shop_unlock_refusal` / `unlock_refusal_text`
  (`main.rs` l. 1549-1564) remplacent le prix par
  « verrouille: niveau X requis (vous: 1) » dans le panneau
  (`l. 3133-3165`) et la barre basse (`l. 3454-3468`). Observé : niveau 17
  (`Orycterope du Cap` / `ani_aardvark`), niveau 7 (`Tatou` /
  `ani_armadillo`), niveau 2 (`Castor` / `ani_beaver`) ; entrées
  débloquées : 30, 100000, 500, 50, 75, 200 pièces. Aucun `0` de prix dans
  `02-village.png` et `11-village-938x522.png`.
- Réserve : `price = cost.map(...).unwrap_or(0)` subsiste (`l. 3126`,
  `l. 3434`). Une entrée dont `quote` échoue sans condition de déblocage
  (invisible, hors période, devise non gérée) afficherait encore `0`.
  Correction : afficher un état indisponible au lieu du repli `0`.
- Sémantique de `21_002.category` comme niveau requis : confiance moyenne
  (`research/33` §8, `research/24` §3.1), inchangée.

### 4.4 P0 écrans absents et rendu 1:1

Comme V8, sans changement dans cette base (R6 non intégrée) : menu/pause,
options, langue, aide, crédits, contact ; VIP/IAP/bonus quotidien/événements ;
statut/nom du village/social ; nurserie, quêtes complètes, onglets/fiche
boutique, popup de succès, Dino World, loterie. Rendus partiels/remplacés :
H2 de référence 96,9-97,2 % de pixels divergents (MAE 63-92), logo de titre
absent (convention locale `textures/title-logo.png`), HUD sans VIP/avatar/
social, cadrages/sprites approximatifs. R7 améliore le HUD haut (MAE 90,54 →
69,58) mais pas le bas (+0,40) ni la conformité globale.

### 4.5 P1 — mise en page, libellés, popup

- **Mise en page** : barre basse 58 px recouvre GOALS/STUFF et tronque la
  ligne boutique (`02-`, `11-`, `12-`) ; collections recouvre OBJECTIFS et
  ses dernières lignes passent sous la barre (`04-`, `13-`) ; succès
  600×581 dès `y=64` recouvre OBJECTIFS et déborde à 938×522 (`05-`, `14-`) ;
  `DEBLOCAGES` (`10-`) déborde sur la boutique ; descriptions de boutique
  coupées à droite (`verrouille: niveau 17 requis (vous…`).
- **Libellés techniques/identifiants bruts** : `[P]`, `[O]`, `[K]`, `[L]`,
  `[ ]`, `[C]`, ligne d'aide clavier, `ani_aardvark` en barre basse.
- **Popup de succès** : `Achievement_Popup_Complete` absent, `sfx_achievement`
  joué sans popup.

### 4.6 P2 — accents, sons, barèmes, Dino/loterie

« SUCCES » sans accent (limite `1_000`), `sfx_ui_open`/`close` non écoutés,
`Transition::PANEL` 220 ms provisoire non mesurée, `m_title` non vérifié,
Dino World/loterie sans écran, `RewardScale::default()` (aucun barème
inventé), logo de titre non identifié.

## 5. Limites de la passe

- Seules deux références originales existent (HUD village 938×522, état de
  jeu différent) ; aucun émulateur/Waydroid lancé ; aucune mesure 1:1 pour
  les autres écrans.
- Captures statiques, profil vide niveau 1 : aucun succès débloqué (popup non
  déclenchable), actions souris non injectées, aucun son écouté, animations
  du village non figées (les identités portent sur des captures uniques).
- Poste Hyprland partagé : changement de bureau actif pendant deux captures,
  invalidées et reprises avec contrôle du bureau actif ; instance tierce
  `reborn-app` (PID 2645640) laissée intacte.
- `crates/reborn-app/src/main.rs` et fichiers interdits non modifiés ;
  corrections documentées, pas appliquées.

## 6. Prochaine vérification

1. Corriger l'entrée `M` (§4.2) puis capturer menu, Kung Fu Scrat, Sid's Egg
   Rescue, pause et résultats.
2. Ajouter les écrans menu/aide/options/crédits/contact, VIP/IAP/bonus
   quotidien/événements, statut/nom du village/social (§4.4) et le popup de
   succès (§4.5) ; mettre à jour les checklists 07 à 11.
3. Corriger la mise en page et les libellés techniques (§4.5), remplacer le
   repli prix `0` (§4.3).
4. Capturer l'original à résolution et sauvegarde égales, puis rejouer H2
   strict et `--baseline` sur le manifeste V9.
