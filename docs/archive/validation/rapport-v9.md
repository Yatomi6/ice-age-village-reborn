# Rapport de validation des écrans — passe V9 (après R7)

Passe V9 du 26 décembre 2026, branche `agent/validation-post-r7`, base
`e07c9e3d29450bdb4668ff1c28578f0a2d1374d2` (« Intègre V8, attribue V9
(validation post-R7) »), qui intègre R7 (`agent/textures-originales`, commits
`0eb6793` et `a94ad54`) et V8. R6 (`agent/ecrans-client`) n'est pas
intégrée dans cette base. Elle rejoue la passe V5/V8 sur le client avec les
textures originales. Protocole, mesures et preuves :
[research/50-validation-post-r7.md](../../../research/50-validation-post-r7.md).
Captures, manifeste, rapport JSON, diffs et journaux restent locaux hors Git
(`~/iav-validation/post-r7/`). Aucun asset, texte `.LANG`, sauvegarde ni
capture n'est versionné ici.

## Synthèse

- **Captures** : 17 états locaux (`~/iav-validation/post-r7/captures/`), dont
  12 à 1280×720 et 5 à 938×522 ; `01-` à `08-`, `10-`, `11-` à `18-` (pas de
  `09-`, capture initiale invalidée par un changement de bureau concurrent et
  remplacée par `17-`).
- **H2 (`~/iav-validation/suite-post-r7.json`)** : 20 scénarios, **13 `pass`,
  7 `fail`, 0 `error`**, code de sortie 1. Les 7 `fail` sont les 4 références
  originales (attendues) et 3 mesures V5→V9 (attendu : le rendu a changé).
- **H2 avant/après, résolution égale 938×522, seuils stricts
  (`threshold = 0`, `max_diff_ratio = 0`)** :

| Scénario | V5 (`rapport-v5.json`) | V9 | Écart |
|---|---|---|---|
| `reference_village_full` | `fail`, 99,983 %, MAE 67,612, PSNR 8,21 | `fail`, 96,950 %, MAE 63,280, PSNR 8,65 | −3,03 pts, MAE −4,33 |
| `reference_village_hud_top` | `fail`, 99,974 %, MAE 90,542, PSNR 6,87 | `fail`, 97,014 %, MAE 69,582, PSNR 8,48 | −2,96 pts, MAE −20,96 |
| `reference_village_hud_bottom` | `fail`, 100 %, MAE 91,724, PSNR 6,42 | `fail`, 97,219 %, MAE 92,125, PSNR 6,43 | −2,78 pts, MAE +0,40 |
| `reference_village_xp_full` | `fail`, 99,980 %, MAE 67,346, PSNR 8,24 | `fail`, 96,923 %, MAE 63,249, PSNR 8,66 | −3,06 pts, MAE −4,10 |

  L'écart visuel reste total : aucun scénario de référence ne passe. Le haut
  du HUD progresse nettement (barre et pastilles originales, glyphes sains),
  mais la partie basse ne progresse pas (MAE +0,40) et le fond, le cadrage, la
  caméra et l'état du profil diffèrent encore.
- **H2 client V5 → client V9** (mêmes états, même résolution) :
  village 938 : 422 676 px divergents (86,325 %), MAE 20,589 ; collections
  938 : 410 199 px (83,776 %), MAE 23,942 ; titre 1280 : 912 101 px
  (98,969 %), MAE 74,441. Le rendu a donc réellement changé, mais pas encore
  vers le 1:1.

## Statut des P0

### P0 1 — Glyphes texte magenta : **résolu**

- **Constat** : 0 pixel magenta (`R≥200, B≥200, G≤60`) dans toutes les
  captures V9 mesurées, contre 7 696 (titre 1280), 5 713 (village 938),
  23 067 (collections 938) et 10 379 (succès 938) dans les captures V5.
  Preuves locales : `post-r7/captures/01-titre.png`,
  `11-village-938x522.png`, `13-collections-938x522.png`,
  `14-succes-938x522.png` ; comparaison aux `client/01-`, `09-`, `11-`,
  `12-`.
- **Cause corrigée** : R7 ajoute `textures::prepare` (`crates/reborn-app/src/
  textures.rs` l. 4-8) et l'appelle au chargement de chaque atlas avec le
  format BSPRITE (`main.rs` l. 107) ; la couverture des glyphes `0x4444` est
  convertie en alpha avant le transfert GPU. Test unitaire :
  `textures::tests::keyed_coverage_is_applied_once_only_to_4444`.

### P0 2 — Menu mini-jeux `M` : **toujours ouvert (bloquant)**

- **Constat** : `06-minijeux-touche-m.png` est identique octet pour octet à
  `03-boutique.png` (SHA-256 `52c4b6cc58c9a8d7…`) ; à 938×522,
  `15-minijeux-touche-m-938x522.png` est identique à
  `12-boutique-938x522.png` (SHA-256 `99919404a2a4a411…`). H2
  `m_egal_boutique_1280`, `m_egal_boutique_938`, `touche1_egal_boutique_1280` :
  `pass`, 0 px divergent. `Key1` après `M` ne lance rien.
- **Cause toujours présente** : `if is_key_pressed(KeyCode::M)` met
  `arcade_open = true` (`main.rs` l. 2450-2452) ; dans la **même image**, le
  bloc `if arcade_open` (`l. 2497`) entre dans la branche sans partie en cours
  (`else` l. 2624) qui referme sur `KeyCode::M` (`l. 2629-2630`).
- **Correction documentée** : consommer `M` dans une seule branche par image
  (mémoriser `arcade_open` avant l'entrée ou ouvrir dans un `else` de la
  fermeture) ; tester menu → `1`/`2` → `Espace`/`X`/`Bas` → `P` → `Entrée` →
  `Échap`. Ne pas modifier `main.rs` dans cette passe.

### P0 3 — Prix boutique à `0` : **résolu pour le cas signalé V5**

- **Constat** : les entrées auparavant à `0` affichent maintenant l'état
  verrouillé au lieu du prix : `Orycterope du Cap` (ex. `ani_aardvark`)
  « verrouille: niveau 17 requis (vous: 1) », `Tatou` (ex. `ani_armadillo`)
  « verrouille: niveau 7 requis (vous: 1) », `Castor` (ex. `ani_beaver`)
  « verrouille: niveau 2 requis (vous: 1) ». Les entrées débloquées affichent
  leur prix effectif : 30, 100000, 500, 50, 75, 200 pièces. Preuves locales :
  `02-village.png`, `11-village-938x522.png`, `12-boutique-938x522.png`.
- **Mécanisme** : `shop_unlock_refusal` / `unlock_refusal_text` (L3,
  `main.rs` l. 1549-1564) remplacent l'affichage `price` quand
  `21_002.category` impose un niveau (`l. 3133-3165` panneau,
  `l. 3454-3468` barre basse).
- **Réserve** : le repli `cost.map(...).unwrap_or(0)` subsiste (`l. 3126` et
  `l. 3434`). Une entrée dont `quote` échoue sans condition de déblocage
  (invisible, hors période, devise non gérée) afficherait encore `0`. À
  remplacer par un état « indisponible/verrouillé » (P2).

## Écarts restants priorisés

### P0 — bloquants 1:1

1. **Entrée `M` des mini-jeux** : ouverture et fermeture dans la même image
   (ci-dessus). Kung Fu Scrat et Sid's Egg Rescue restent inatteignables.
2. **Menu/pause, options, langue, aide, crédits, contact absents** :
   `Échap` et `H` sans effet. `16-village-1280.png`,
   `17-aide-touche-H.png` et `18-menu-pause-echap.png` ont le même SHA-256
   (`7f4d3f44c63425ed…`) ; `08-menu-pause-echap.png` est identique à
   `03-boutique.png`. Aucun état ni panneau dans `main.rs`.
3. **VIP, IAP, bonus quotidien, événements absents** : seuls les bonus VIP de
   montée de niveau et les tables chargées (`21_023`=51, `21_018`=10) existent.
   Aucune route ni panneau.
4. **Statut/nom du village et social absents** : aucune clé
   `MessageVillageStatus_*`/`MessageVillageName_*` ni panneau ; la page
   `VillageStatus` de `reborn-render::scenes` n'est pas branchée.
5. **Écrans absents ou incomplets** : nurserie, liste/détail de quêtes,
   onglets et fiche de boutique, popup de succès, Dino World, loterie.
6. **Rendu 1:1 incomplet** : H2 de référence encore à 96,9-97,2 % de pixels
   divergents ; rendu de remplacement/partiel (fond de titre `30_003` module 2
   sans logo, HUD sans VIP/avatar/social, sprites et cadrages approximatifs).
   R7 améliore le HUD haut et la lisibilité, pas encore la conformité.

### P1 — importants

7. **Mise en page et débordements** : barre basse fixe 58 px recouvrant
   GOALS/STUFF et tronquant la ligne boutique (`02-village.png`,
   `11-village-938x522.png`, `12-boutique-938x522.png`) ; panneau collections
   recouvre OBJECTIFS et ses dernières lignes passent sous la barre basse
   (`04-collections.png`, `13-collections-938x522.png`) ; panneau succès
   600×581 dès `y=64` recouvre OBJECTIFS et déborde à 938×522
   (`05-succes.png`, `14-succes-938x522.png`) ; panneau `DEBLOCAGES` déborde
   sur le panneau boutique (`10-deblocages.png`) ; descriptions de boutique
   coupées à droite (`verrouille: niveau 17 requis (vous…`).
8. **Libellés techniques et identifiants bruts** : `[P]`, `[O]`, `[K]`,
   `[L]`, `[ ]`, `[C]`, ligne d'aide clavier, `ani_aardvark` en barre basse.
   À masquer hors mode diagnostic (F3/F5) et à remplacer par les libellés
   `.LANG`.
9. **Popup de succès absent** : `sfx_achievement` joué sans affichage ;
   aucune occurrence de `Achievement_Popup_Complete`.
10. **Sons et transitions non vérifiés** : `sfx_ui_open`/`close` câblés mais
    non écoutés ; `Transition::PANEL` 220 ms provisoire non mesurée ;
    `m_title` non vérifié.

### P2 — plus tard

11. **Accents** : « SUCCES » sans accent (limite du jeu de glyphes `1_000`),
    accents encore repliés ailleurs.
12. **Repli prix `0`** : remplacer `unwrap_or(0)` par un état indisponible
    explicite dans les deux affichages de boutique.
13. **Dino World, loterie, barèmes** : noyaux partiels dans `reborn-core`
    (`DinoWorldProgress`, `Currency::LotteryTier*`), aucun écran ; barèmes non
    décodés (`RewardScale::default`), ne pas inventer de valeurs.
14. **Logo de titre** : aucun logo identifié dans les 149 PNG ; convention R7
    de PNG local facultatif `textures/title-logo.png`, sinon titre localisé.

## Corrections à faire (ordre recommandé)

1. **Entrée `M`** : une seule branche par image (P0 §1) ; test menu → deux
   mini-jeux → pause → résultats.
2. **Écrans menu/aide/options/crédits/contact, VIP/IAP/événements, statut et
   nom du village/social** (P0 §2-4), avec les clés `.LANG` et tables citées
   par les checklists 08 à 11.
3. **Mise en page** (P1 §7) : réserver la barre basse, limiter/défiler les
   superposés, tronquer ou retourner à la ligne chaque libellé, masquer la
   boutique quand un superposé plein écran est ouvert.
4. **Libellés techniques** (P1 §8) et **popup de succès** (P1 §9).
5. **Rendu 1:1** : reprendre R6, obtenir une référence originale à résolution
   et sauvegarde égales, puis rejouer H2 strict avec `--baseline`.

## Limites

- Seules deux références originales existent (HUD village 938×522, état de
  jeu différent) ; aucun émulateur/Waydroid lancé ; aucune mesure 1:1 pour
  les autres écrans.
- Captures statiques sur profil vide niveau 1 (500 pièces, 0 gland, 0/37
  succès) : aucun popup de succès déclenchable, actions souris non injectées,
  aucun son écouté.
- Le poste Hyprland est partagé avec d'autres agents : le bureau actif a
  changé pendant deux captures (`09-` et un premier `17-`), qui ont été
  invalidées puis reprises avec contrôle du bureau actif (`16-` à `18-`).
  Une autre instance `reborn-app` (PID 2645640) est restée ouverte et n'a pas
  été touchée.
- `crates/reborn-app/src/main.rs` et les fichiers interdits n'ont pas été
  modifiés ; les corrections sont documentées, pas appliquées.
