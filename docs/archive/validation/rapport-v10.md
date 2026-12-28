# Rapport de validation des écrans — passe V10 (après R8)

Passe V10 du 26 décembre 2026, branche `agent/validation-post-r8`,
base `842577feaae1b13be02f32cfd0bdc946a809e105` (« Intègre R8/D5, attribue L4
(release Linux) »). Cette base contient R6 (`ad82ef2`), R7 (`0eb6793`,
`a94ad54`) et R8 (`909a8e5` : `903337c`, `93a836a`, `6a20145`, `b42fa73`).
La branche a été avancée en fast-forward de `848489d` à `842577f` pour
disposer de R8, dépendance de la tâche. Protocole, commandes et mesures :
[research/51-validation-post-r8.md](../../../research/51-validation-post-r8.md).
Captures, manifeste, journaux et diffs restent locaux hors Git
(`~/iav-validation/post-r8/final/`, `~/iav-validation/post-r8/captures/`).
Aucun asset, texte `.LANG`, sauvegarde, son ni capture n'est versionné ici.
`crates/reborn-app/src/main.rs` et les fichiers interdits n'ont pas été
modifiés : les corrections restantes sont documentées, pas appliquées.

## Synthèse

- **Captures finales** : 23 états locaux propres dans
  `~/iav-validation/post-r8/final/` (15 à 1280×720, 8 à 938×522), sur profil
  isolé vide (niveau 1, 500 pièces, 0 gland, 0/37 succès, 32 collections,
  1 320 quêtes). Captures brutes antérieures conservées dans
  `~/iav-validation/post-r8/captures/` (hors Git).
- **Glyphes magenta** : 0 pixel (`R≥200, B≥200, G≤60`) dans les 23 captures
  V10, comme en V9.
- **Bugs P0/P1 ciblés par R8** :

| Bug | V9 (après R7) | V10 (après R8) |
|---|---|---|
| Menu mini-jeux `M` (P0) | **bloquant** : `06-`/`15-` identiques à la boutique | **résolu à l'ouverture/fermeture** : `M` ouvre le menu (11/21), un 2e `M` le referme (13) ; parties non lançables sur profil niveau 1 |
| Prix boutique à `0` (P0) | résolu pour le cas V5, libellés de verrou | **résolu et amélioré** : tarif indicatif `21_002` + `[verrou]` ou `[verrou]` seul ; aucun `0` de prix ; plus de `unwrap_or(0)` d'affichage |
| Glyphes magenta (P0) | résolu | **résolu confirmé** (0 pixel magenta) |
| Recouvrements HUD (P1) | barre basse 58 px, superposés débordants | **corrigé** : panneaux arrêtés au-dessus de GOALS/MENU/badge, pied de page à côté de GOALS, plus de débordement à 938×522 |
| Libellés `[P]`/`[O]`/`[K]` et `ani_aardvark2` (P1) | visibles | **retirés/masqués** hors diagnostic F2 ; aucun identifiant brut dans les captures |
| Écrans R6 (nurserie, quêtes, onglets boutique, collections, succès, déblocages) | absents (R6 non intégrée en V9) | **présents et vérifiés** (captures 03-10, 17-23) |
| Menu/pause, aide, options, crédits, contact (P0) | absents (`H`, `Échap` sans effet) | **toujours absents** (`H`/`Échap` sans nouvel écran) |
| VIP/IAP/événements, statut/nom village (P0) | absents | **toujours absents** |
| Popup de succès (P1) | absent | **toujours absent** (panneau `K` seulement, son sans popup) |
| Rendu 1:1 (P0) | 96,9-97,2 % de pixels divergents | non remesuré : aucune référence nouvelle, rendu toujours de remplacement (R6/R7/R8) |

## Détail des corrections vérifiées

### P0 — Menu mini-jeux `M` : résolu à l'ouverture/fermeture

- **Avant (V9)** : `06-minijeux-touche-m.png` identique à `03-boutique.png`
  (SHA-256 identique), `15-minijeux-touche-m-938x522.png` identique à
  `12-boutique-938x522.png` ; `M` ouvrait puis fermait dans la même image.
- **Après (V10)** : `11-minijeux-touche-m-1280.png` et
  `21-minijeux-touche-m-938x522.png` montrent l'écran `MINI-JEUX`
  (`1: Kung Fu Scrat`, `2: Sid's Egg Rescue`, `M/Echap: fermer`,
  verrous niveau 3 et 30, mode entraînement). Différence avec l'état boutique
  1280 : 921 293 px (99,97 %), avec le village 938 : 489 520 px (99,98 %).
  Un second `M` revient au village (`13-minijeux-ferme-m-1280.png`).
  `Key1` sur le profil niveau 1 ne lance rien (`12-` vs `11-` : 174 px,
  0,02 %) : Kung Fu Scrat requiert le niveau 3, Sid's Egg Rescue le niveau 30
  (`minigame unlocks 21_018: kung_fu=3 sid=30`).
- **Source** : `crates/reborn-app/src/main.rs` l. 3779 (`if !arcade_open`) et
  l. 4155-4315 (branche `else` : le menu déjà ouvert reçoit seul les touches) ;
  test/commit R8 `903337c`.
- **Reste** : vérifier le lancement, la pause, les résultats et le retour des
  deux mini-jeux sur un profil isolé disposant des niveaux 3 et 30 (hors de
  cette passe, profil vide imposé).

### P0 — Prix boutique à `0` : résolu, repli résiduel supprimé

- **Avant (V9)** : les entrées refusées affichaient le texte de verrou
  (`verrouille: niveau X requis`), mais `price = cost.map(...).unwrap_or(0)`
  subsistait.
- **Après (V10)** : `shop_price_label` (l. 2021-2027) distingue devis valide,
  devis refusé/verrouillé et tarif absent : `amount  [verrou]`, `[verrou]`
  seul, jamais `0` par repli. Test unitaire
  `shop_price_distinguishes_unavailable_from_free`. Observé :
  - `03-boutique-decorations-1280.png` : prix 10 à 550 000, dont
    `200000  [verrou]`, `450000  [verrou]`, `550000  [verrou]` ; détail
    `Crocodile de glace` / `30 Glands` / `Acheter` ;
  - `04-boutique-animaux-1280.png` : `Oryctérope du Cap 140000  [verrou]`,
    détail `verrouille: niveau 17 requis (vous: 1)` ;
  - `05-boutique-animaux-bas-1280.png` : `Tatou` sélectionné, `11000
    [verrou]`, détail `verrouille: niveau 7 requis (vous: 1)` ;
  - `17-boutique-animaux-938x522.png` : mêmes états à 938×522, sans `0`.
  Aucun `0` de prix dans les captures ; `0 / 3` (collection) et `0` (gland)
  ne sont pas des prix.
- **Source** : R8 `93a836a` ; `item_cost` (l. 2015), `shop_price_label`
  (l. 2021), `shop_unlock_refusal` (l. 1895-1910).
- **Reste P2** : marqueur `[verrou]` non localisé et « verrouille » sans
  accent ; repli `unwrap_or_else(|| name.to_string())` encore possible si une
  clé `loc_key` manque dans le catalogue ; sémantique de `category` comme
  niveau requis toujours à confiance moyenne.

### P0 — Glyphes texte : résolu confirmé

- **Constat V10** : 0 pixel magenta dans les 23 captures finales
  (titre, village, boutique, quêtes, nurserie, collections, succès,
  déblocages, mini-jeux, aide/Échap, 1280 et 938). Comparable à V9 (0 pixel
  après 5 713 à 23 067 en V5).
- **Cause** : `textures::prepare` / `magenta_key_to_alpha` sur l'atlas
  `1_000` (R7), inchangé par R8 ; test
  `textures::tests::keyed_coverage_is_applied_once_only_to_4444`.
- **Reste P2** : accents encore repliés (« SUCCES », « Debloquer »,
  « verrouille », « Mode entrainement »), limite du jeu de glyphes `1_000`.

## Détail des écarts P1 corrigés par R8/R6

### Recouvrements HUD et débordements : corrigés

- **Avant (V9)** : barre basse fixe 58 px recouvrant GOALS/STUFF et tronquant
  la ligne boutique ; collections recouvrant OBJECTIFS et passant sous la
  barre ; succès 600×581 débordant à 938×522 ; `DEBLOCAGES` débordant sur la
  boutique ; descriptions coupées à droite.
- **Après (V10)** :
  - panneaux contenus dans un cadre unique `Ui::panel` dont le bas s'arrête
    au-dessus de la pastille GOALS/STUFF/badge (`main.rs` l. 2140-2180,
    `hud_footer_and_long_labels_fit_both_windows`) ;
  - `GOALS` (OBJECTIFS), `MENU` (boutique) et le pied de page
    `Niv 1  XP 0/1 (1 restants)` sont visibles et disjoints à 1280×720
    (`13-`/`14-`/`15-`) et à 938×522 (`16-village-938x522.png`) ;
  - boutique (`03-`/`04-`/`05-`, `17-`), quêtes (`06-`, `18-`), nurserie
    (`07-`, `23-`), collections (`08-`, `19-`), succès (`09-`, `20-`),
    déblocages (`10-`, `22-`) tiennent dans le cadre aux deux résolutions,
    sans recouvrir les boutons du bas ;
  - le cadre quête du HUD est masqué dès qu'un panneau est ouvert
    (`sv.filter(|_| panel_shown.is_none() && !arcade_open && completion.is_none())`).
- **Reste P1/P2** : mise en page de remplacement (constantes client, pas de
  layout 1:1) ; boutons de panneaux rendus comme du texte sans cases ni
  focus visuel (nurserie `Obtenir un bebe / Debloquer / ...`), absence de
  défilement au-delà de `rows` ; `1 restants` (accord) ; quelques libellés
  non localisés ou sans accent.

### Libellés techniques `[P]`/`[O]`/`[K]` et `ani_aardvark2` : retirés

- **Avant (V9)** : `[P]`, `[O]`, `[K]`, `[L]`, `[ ]`, `[C]`, ligne d'aide
  clavier et `ani_aardvark` en barre basse.
- **Après (V10)** : aucune occurrence de `[P]`, `[O]`, `[K]`, `[L]`, `[C]`,
  d'aide clavier permanente ni d'identifiant brut dans les captures
  normales ; les titres HUD, boutiques, quêtes, collections, succès et
  déblocages utilisent les libellés `.LANG`/catalogue (`research/51` §4).
  L'aide clavier et la ligne `[F2] ...` ne dépendent que du mode diagnostic
  `show_debug_hud` (F2) et ne sont pas visibles par défaut.
- **Reste P2** : cases `[ ]`/`[x]`, marqueur `[verrou]` et libellés
  `verrouille (niveau X)` / `[1]`/`[2]` des mini-jeux restent en bracket ;
  repli nom brut si le catalogue n'a pas de `loc_key`.

## Écarts restants priorisés (V10)

### P0 — bloquants 1:1

1. **Menu/pause, options, langue, aide, crédits, contact absents** :
   `14-aide-touche-H-1280.png` et `15-echap-village-1280.png` montrent le même
   village que `13-minijeux-ferme-m-1280.png` (écart 3,8-3,84 % dû au monde
   animé, aucun panneau) ; le code n'a pas de `KeyCode::H` et `Échap` ne fait
   que fermer un panneau ou désélectionner (`main.rs` l. 3825).
2. **VIP, IAP, bonus quotidien, événements absents** : aucune route ni
   panneau ; seuls les bonus VIP de niveau et les tables chargées
   (`21_023`=51, `21_018`=10) existent.
3. **Statut/nom du village et social absents** : badge `AMIS` et `VIP`
   dessinés dans le HUD mais aucun écran ni clé `MessageVillageStatus_*` /
   `MessageVillageName_*` branchée.
4. **Rendu 1:1 incomplet** : aucune nouvelle référence originale ; fond,
   caméra, HUD, sprites et écrans restent de remplacement. Le titre localisé
   n'a toujours pas de logo (`textures/title-logo.png` facultatif).
5. **Dino World et loterie** : aucun écran ; barèmes `RewardScale::default()`
   non décodés (ne pas inventer de valeurs).

### P1 — importants

6. **Mini-jeux non exécutés** : menu accessible, mais `Key1`/`Key2` refusés
   sur profil niveau 1 (verrous 3/30) ; aucune capture de partie, pause,
   résultats ni retour au village après partie.
7. **Popup de succès absent** : `Achievement_Popup_Complete` n'est réutilisé
   que comme titre du panneau `K` ; `sfx_achievement` est joué sans popup.
   Non déclenchable sur profil vide (0/37 succès).
8. **Actions de panneaux** : achats/ventes, collecte, élevage, acceptation de
   quête restent partiels ou non démontrés (profil vide, souris non injectée) ;
   popup de collection complet codé mais non déclenché.
9. **Saisie de texte / format .LANG** : `Quest_SkipBTN` (« Passer pour
   %i\[29] ») s'affiche brut dans `06-quetes-1280.png` et
   `18-quetes-938x522.png` ; le code affiche la chaîne `.LANG` sans
   substituer `%i` (à formater ou à replier).
10. **Libellés et mise en page** : boutons de panneaux en texte simple,
    `[verrou]`/`verrouille`/`[1]`/`[2]` non localisés, « 1 restants »,
    absence de défilement des listes longues (`21_003` 1 320 quêtes,
    succès 37, déblocages).

### P2 — plus tard

11. **Accents** : « SUCCES », « Debloquer », « verrouille », « Mode
    entrainement », « Resultat » (glyphes `1_000`).
12. **Repli nom brut** : `unwrap_or_else(|| name.to_string())` dans les
    listes/détails si une clé de localisation manque.
13. **Sons et transitions** : `sfx_ui_open`/`close` câblés mais non écoutés ;
    `Transition::PANEL` 220 ms provisoire non mesurée ; `m_title` non
    vérifié.
14. **Logo de titre** : toujours absent (convention locale facultative
    `textures/title-logo.png`, sinon titre localisé).

## Corrections à faire (ordre recommandé)

1. **Écrans menu/pause/aide/options/crédits/contact, VIP/IAP/événements,
   statut/nom du village** (P0 §1-3), avec les clés `.LANG` des checklists
   08 à 10.
2. **Profil de test avec déblocages** (niveau ≥ 30) pour capturer Kung Fu
   Scrat et Sid's Egg Rescue (partie, pause, résultats, retour) ; ne pas
   modifier `main.rs` dans cette passe documentaire.
3. **Popup de succès** (P1 §7) et formatage des chaînes `.LANG` à
   substituants (`Quest_SkipBTN`, P1 §9).
4. **Finition des panneaux** (P1 §10, P2 §11-12) : libellés localisés,
   défilement, accents.
5. **Rendu 1:1** : obtenir une référence originale à résolution et sauvegarde
   égales, puis rejouer H2 strict et `--baseline` sur le manifeste V9.

## Limites

- Seules deux références originales existent (HUD village 938×522, état de
  jeu différent) ; aucun émulateur/Waydroid lancé ; aucune mesure 1:1 nouvelle.
- Captures statiques sur profil vide niveau 1 : aucun mini-jeu lançable,
  aucun succès débloqué (popup non déclenchable), actions souris non
  injectées, aucun son écouté ; animations du village non figées (les
  captures du même état diffèrent de quelques pourcents sur le fond).
- Poste Hyprland partagé : un autre agent a lancé une seconde instance
  `reborn-app` (PID 3206468 puis 3207361/3207447/3207505 selon les essais)
  et changé de bureau pendant la passe ; les captures finales ont été
  refaites en ciblant la fenêtre par PID et en vérifiant
  `hyprctl activeworkspace == 8` avant et après chaque `grim`. Aucune
  fenêtre tierce n'a été fermée ni modifiée intentionnellement.
- `crates/reborn-app/src/main.rs` et les fichiers interdits n'ont pas été
  modifiés ; les corrections sont documentées, pas appliquées.
