# Rapport de validation des écrans — passe V11 (après R9)

Passe V11 du 26 décembre 2026, branche `agent/validation-post-r9`, base
`78735779bde2a950e7c53c760317dd647467b6ae` (« Intègre V10/R9, attribue R10
(visuels 1:1) et V11 (validation post-R9) »). Cette base contient V10
(`ba99ed6`) et la fusion R9 (`86624ba` : `85839c6`, scènes `scene_ui.rs`,
menus/boutons/focus). Protocole, commandes et mesures :
[research/52-validation-post-r9.md](../../../research/52-validation-post-r9.md).
Captures, manifeste, journaux et diffs restent locaux hors Git
(`~/iav-validation/post-r9/final/`, `~/iav-validation/post-r9/captures/`,
`~/iav-validation/post-r9/logs/`). Aucun asset, texte `.LANG`, sauvegarde,
son ni capture n'est versionné ici. `crates/reborn-app/src/main.rs` et les
fichiers interdits n'ont pas été modifiés : les corrections restent
documentées.

## Synthèse

- **Captures finales** : 45 états locaux propres dans
  `~/iav-validation/post-r9/final/` (27 à 1280×720, 18 à 938×522), sur
  profil isolé vide (niveau 1, 500 pièces, 0 gland, 0/37 succès, 32
  collections, 1 320 quêtes). Captures brutes antérieures conservées dans
  `~/iav-validation/post-r9/captures/` (hors Git). Journal client :
  `~/iav-validation/post-r9/logs/client-1280.log` et `client-938.log`.
- **Glyphes magenta** : 0 pixel (`R≥200, B≥200, G≤60`) dans les 45 captures
  finales, comme en V9/V10.
- **Navigation réelle** : validée au **clic réel** (périphérique souris
  uinput absolu hors dépôt, coordonnées exactes) et au **clavier** (touches
  injectées dans la fenêtre ciblée par PID) sur les deux résolutions :
  titre (Entrée et clic), bouton `Menu`, liens de l'aide, boutons d'action
  par écran, `Retour`, onglets et lignes de boutique, lignes de quêtes,
  collections, emplacements de nurserie, boutons HUD (`village`, `VIP`,
  `OBJECTIFS`, `MENU`), raccourcis `P/G/N/O/K,H/V/E/B/L/M`, `Échap`, flèches
  gauche/droite/bas, `F6`, `Maj+F6`, `Entrée` sur le focus.
- **Écrans R9** : `Menu`/aide, `Statut du village` (`B`), `VIP` (`V`),
  `Événements` (`E`) et navigation par liens vers Boutique, Quêtes,
  Nurserie, Collections, Succès, Mini-jeux, Village, VIP et Événements sont
  atteignables et fonctionnels ; ce sont des **écrans de remplacement**
  structurés, sans la mise en page ni tous les champs de l'original.
- **Boutons et focus** : les boutons de scène R9 sont dessinés avec la peau
  UI (`skin.plate`), cohérents entre eux, et leur clic déclenche l'action
  attendue (une seule action par image, pas de double validation observée).
  Le focus `F6`/`Maj+F6` est visible (cadre or 4 px) et `Entrée` active le
  bouton focalisé ; mais le **premier `F6` ne déplace pas le focus** (il
  révèle le focus initial), l'ordre de l'aide commence par `Retour` en bas
  avant les liens du haut, et le focus persiste après `Échap` sur le village.
- **Transitions** : le fondu/glissement `Transition::PANEL` (220 ms, 40 px)
  est visible à l'ouverture et à la fermeture du contenu du panneau, mais
  **les boutons d'action ne participent pas à la transition** : ils
  apparaissent et disparaissent instantanément (`scene_ui::Controls::draw`,
  `scene_ui.rs` l. 192-230, hors du `Fade`).
- **Sons** : les libellés UI R9 (`sfx_ui_open`, `sfx_ui_close`,
  `sfx_ui_back`, `sfx_ui_select`, `sfx_ui_confirm`, `sfx_ui_denied`,
  `sfx_ui_quest_new`, `sfx_ia_shop_info_button`, `sfx_ui_level_up`,
  `sfx_ui_animal_heal`) existent dans le manifeste audio local (`381 sons`)
  et le flux PipeWire `PipeWire ALSA [reborn-app]` est actif ; des
  connexions audio apparaissent pendant les actions. **Deux sons d'achat
  sont absents du manifeste** (`sfx_shop_object_buy`,
  `sfx_shop_object_locked`, 0 entrée `sfx_shop*`) : les refus/achats de
  boutique sont silencieux. Aucun son n'a été écouté subjectivement.
- **Bouton/détail** : un clic sur le sol vide du village **tente d'acheter**
  le premier élément de l'onglet de boutique courant et déplace l'aperçu de
  placement (`main.rs` l. 4503). Observé : plusieurs clics hors panneau ont
  journalisé `buy refused: ani_aardvark (verrouille: niveau 17 requis
  (vous: 1))` et un clic a collecté `fun_stonedrawingwall (+230 coins)`.
- **Écart avec la note R9** : la note d'intégration R9 annonce « L'achat
  exige une confirmation distincte ». Le code n'a pas d'écran/état de
  confirmation : cliquer `Acheter` (ou `Entrée` en boutique) appelle
  directement `attempt_buy` (`main.rs` l. 3933-3960). Observé sur `Castor`
  (verrou niveau 2) : le clic journalise immédiatement
  `buy refused: ani_beaver (verrouille: niveau 2 requis (vous: 1))`.

## Captures et mesures

### Mesures exactes sur les captures finales (seuil 0)

| Paire (1280×720 ou 938×522) | Pixels divergents | Ratio | MAE |
|---|---:|---:|---:|
| Village 1280 vs Aide (clic `Menu`) | 716 743 | 77,77 % | 104,81 |
| Aide vs Boutique (clic lien) | 302 631 | 32,84 % | 32,21 |
| Boutique Animaux vs clic ligne 4 | 23 700 | 2,57 % | 1,02 |
| Quêtes vs clic ligne 3 | 32 429 | 3,52 % | 2,42 |
| Nurserie vs clic emplacement 2 | 298 637 | 32,40 % | 9,59 |
| Collections vs clic ligne 3 | 24 062 | 2,61 % | 1,19 |
| Aide sans focus vs `F6` (cadre `Retour`) | 4 112 | 0,45 % | 0,49 |
| Aide focus `Retour` vs focus `Boutique` (`F6`) | 5 740 | 0,62 % | 0,75 |
| Transition ouverture t0 vs état final | 667 654 | 72,45 % | 102,46 |
| Transition fermeture t0 vs état final | 669 216 | 72,61 % | 117,59 |
| Village 938 vs Aide 938 (clic `Menu`) | 360 059 | 73,54 % | 92,62 |
| Aide 938 vs Boutique 938 (clic lien) | 164 694 | 33,64 % | 32,33 |
| Boutique Animaux 938 vs clic ligne 3 | 18 260 | 3,73 % | 1,68 |

Les paires « transition » comparent des captures brutes prises juste après
la touche (`66-trans-ouv-t0`, `70-trans-ferm-t0`) à l'état stabilisé
(`69-trans-ouv-final`, `72-trans-ferm-final`). Les écarts de fond entre
états village identiques viennent de la neige/du monde animé.

### Preuves locales principales (`final/`)

- `01-titre-1280.png`, `30-titre-938x522.png` : titre localisé, 0 magenta.
- `02-village-1280.png`, `31-village-938x522.png` : HUD, `Menu` en haut à
  gauche, `OBJECTIFS`/`GOALS`, badge et `MENU`/`STUFF`.
- `03-aide-clic-menu-1280.png`, `04-aide-lien-boutique-1280.png`,
  `32-aide-clic-menu-938x522.png`, `33-boutique-clic-lien-938x522.png` :
  ouverture de l'aide et d'un lien au clic réel.
- `05-`/`06-`/`07-`/`08-`/`09-boutique-*` et `34-`/`35-`/`42-`/`43-` :
  clic onglets/lignes/boutons `Suiv.`/`Info`/`Cat.`/`Acheter`/`Retour`,
  flèches gauche/droite/bas ; prix non nuls et marqueur `[verrou]`.
- `10-statut-1280.png`, `11-vip-1280.png`, `12-evenements-1280.png`,
  `36-statut-938x522.png`, `37-vip-938x522.png`,
  `38-evenements-938x522.png`, `44-`/`45-vip-*` : écrans R9 et défilement
  VIP aux flèches (départ `VIP_LEVEL_1` → après 3 `Bas`, départ
  `VIP_LEVEL_4`).
- `13-`/`14-`/`15-`/`16-aide-*` et `40-aide-focus-938x522.png` : focus
  `Retour`, focus `Boutique`, focus inverse `Maj+F6` vers `Événements`,
  `Entrée` qui ouvre la destination.
- `17-`/`18-quetes-*`, `19-`/`20-nurserie-*`, `21-`/`22-collections-*`,
  `23-succes-1280.png`, `24-minijeux-1280.png`,
  `41-minijeux-938x522.png`, `46-`/`47-village-focus-*`.
- `25-transition-ouverture-1280.png`, `26-transition-fermeture-1280.png` :
  panneau partiellement transparent/en cours de glissement ; boutons
  d'action déjà opaques ou déjà disparus.

## Validation par écran et par action

| Écran / action | Clic | Clavier | Constat |
|---|---|---|---|
| Chargement → titre | `Entrée`/clic testés en unitaire (`scene_ui::intro_accepts_taps_and_confirmation`) | `Entrée`/Espace | Transition auto après 0,9 s ; capture « chargement » non retenue (fenêtre prête trop tard) |
| Titre → village | clic centre | `Entrée` (938) | Fonctionne ; `leave main menu panels 0xc/0x12` journalisé ; fondu `enter_fade` visible |
| Village : `Menu` | clic (8,6,68,32) | `H` | Ouvre l'aide ; même géométrie aux deux résolutions |
| Village : HUD (`OBJECTIFS`, `MENU`, `VIP`, barre) | clics (48/477, 888/483, 341/22) | raccourcis `G`/`P`/`V`/`B` | Ouvre la destination ; `village` (barre haut) focalisable `F6` |
| Aide : liens Boutique/Quêtes/Nurserie/Collections/Succès/Mini-jeux/Village/VIP/Événements | clic lien Boutique (1280/938) | `F6`/`Maj+F6` + `Entrée`, raccourcis directs | Tous accessibles ; `Retour` ramène au **village**, pas à l'aide |
| Boutique : onglets, lignes, `Cat.±`, `Préc./Suiv.`, `Info`, `Acheter`, `Retour` | clic réel validé | flèches gauche/droite/bas, `I`, `Entrée`, `P`/`Échap` | Sélection et catégorie changent ; `Info` affiche `ani_aardvark sprite 8 anim 2` (identifiant technique) ; `Acheter` tente l'achat sans confirmation |
| Quêtes : ligne, `Préc./Suiv.`, `Valider` | clic ligne 3 | `G`, flèches | Sélection et détail changent ; `Quest_SkipBTN` brut `%i\[29]` |
| Nurserie : emplacement, boutons | clic emplacement 2 | `N`, flèches | Sélection change (cadre or) ; boutons texte simples, `verrouille`/`Obtenir un bebe` sans accents |
| Collections : ligne, `Détails`, `Retour` | clic ligne 3 | `O`, flèches | Sélection et détail changent ; texte de verrouillage générique |
| Succès : défilement | clic `Suiv.`/`Préc.` | `K`, `Haut`/`Bas` | Défilement par pas de 1 (37 entrées), sans barre de défilement |
| Statut (`B`) | clic `Succès`, clic `Déblocages` | `B`, `Échap` | Ouvre Succès / Déblocages ; pas de nom/statut social, pas de clés `MessageVillageStatus_*` |
| VIP (`V`) | clic `Événements` | `V`, `Bas`×3 | Défilement fonctionne ; lignes brutes `VIP_LEVEL_1 coin_level_up_1 15`, `xp_quest_2`… |
| Événements (`E`) | clic `Collections` | `E` | Ouvre Collections ; lignes `XMAS`, `HALLOWEEN`… brutes ; pas de calendrier/bonus quotidien |
| Mini-jeux (`M`) | clic `1`, clic `Retour` | `M`, `1`/`2`, `Échap` | Ouverture/fermeture OK, partie non lançable sur profil niveau 1 (verrous 3/30) ; boutons `1`/`2`/`Retour` en plus du texte `[1]`/`[2]` |
| Déblocages (`L`) | — | `L` (via Statut) | Toujours accessible ; même rendu qu'en V10 |

## Écarts restants priorisés (V11)

### P0 — bloquants 1:1

1. **Rendu 1:1 et mise en page d'origine absents** : aucune nouvelle
   référence originale ; R9 ajoute une structure R5 (boutons/liens) sur les
   panneaux R6, avec des réglages client (cadre sombre translucide, boutons
   bleus `skin.plate`, rangée d'action en bas, aide/Statut/VIP/Événements
   textuels). Les écarts V9/V10 de rendu (fond, caméra, HUD, sprites, logo)
   restent entiers ; aucune conformité pixel 1:1 mesurable.
2. **Menu/pause, options, langue, aide, crédits, contact de l'original
   toujours absents** : `H`/`Menu` ouvrent une aide de remplacement (liste
   de liens + deux lignes de raccourcis), pas le menu original ni ses
   entrées (`checklist 08`). `Échap` ne fait pas pause.
3. **VIP/IAP/bonus quotidien/événements partiels** : `V` affiche les 10
   premiers avantages de `21_023` avec identifiants bruts et `Préc./Suiv.` ;
   `E` affiche les thèmes de `21_014` bruts et « calendrier indisponible ».
   Pas de route IAP/bonus quotidien, pas de niveau VIP joueur déduit.
4. **Statut/nom du village et social absents** : `B` résume niveau/XP,
   pièces/glands, objets/succès ; pas de nom de village, pas de stats
   `animal/safety/fun/size/reputation/decoration`, pas de social, alors que
   les clés `MessageVillageStatus_*` existent (ex. `MessageVillageStatus_Title`
   = « Statut du village » dans `22.pak_001.json`).
5. **Mini-jeux non exécutés** : menu accessible et refermable, mais les
   parties de Kung Fu Scrat et Sid's Egg Rescue restent verrouillées sur
   profil niveau 1 (3/30). Dino World, loterie, barèmes `RewardScale`
   toujours absents/non décodés.

### P1 — importants

6. **Clic sur le sol vide = tentative d'achat** (`main.rs` l. 4503-4525,
   branche `else if !shop.is_empty()` du clic monde) : tout clic hors
   panneau achète/refuse le premier élément de l'onglet courant et déplace
   l'aperçu de placement ; un clic a aussi collecté un objet prêt
   (`fun_stonedrawingwall +230`). Ce n'est pas le comportement 1:1 attendu
   (sélection/désélection ou déplacement seulement). **Découvert par les
   clics réels V11 ; non documenté en V10** (souris non injectée).
7. **Identifiants et libellés bruts / accents** :
   - `VIP` : `VIP_LEVEL_1`, `coin_level_up_1`, `xp_quest_2`,
     `coin_quest_2` (absents de `22.pak_001.json`) ;
   - `Événements` : `XMAS`, `HALLOWEEN`… et phrase « calendrier
     indisponible » ;
   - `Info` boutique : `ani_aardvark sprite 8 anim 2` affiché en mode
     normal ;
   - `Quest_SkipBTN` : `Passer pour %i\[29]` brut (`main.rs` l. 2524) ;
   - marqueurs `[verrou]`, `[ ]`/`[x]`, `[1]`/`[2]`, « verrouille »,
     « Mode entrainement », « SUCCES », « Resultat », `ani_...` en repli ;
   - boutons de scène (`Cat. -`, `Cat. +`, `Prec.`, `Suiv.`, `Acheter`,
     `Info`, `Retour`, `Deblocages`, `Succes`, `Evenements`, `Choisir`)
     écrits en dur côté client, pas issus des clés `.LANG` ;
   - « 1 restants » (accord), texte d'aide client.
8. **Sons d'achat absents du cache local** : `sfx_shop_object_buy` et
   `sfx_shop_object_locked` ne figurent pas dans
   `~/iav-cache/audio/manifest.tsv` (aucune entrée `sfx_shop*`) ; les
   appels `play_label` sont silencieux (`main.rs` l. 1509-1516, 1558,
   1570). Les labels UI R9 existent ; non écoutés à l'oreille.
9. **Confirmation d'achat non implémentée** : contrairement à la note R9,
   `Acheter`/`Entrée` appelle directement `attempt_buy` (`main.rs`
   l. 3933-3960) ; seule la sélection de ligne est distincte. Ajouter une
   confirmation explicite ou corriger la note.
10. **Transitions incohérentes** : `panel_fade` n'anime que le panneau
    (`Ui::panel`/`draw_page`, `main.rs` l. 4837-4839) ; `controls.draw`
    (`main.rs` l. 5180) dessine les boutons sans `Effect` → apparition et
    disparition brutales pendant le fondu (captures 25/26). `Transition::PANEL`
    reste provisoire (220 ms, confiance basse) ; durée réelle non mesurée
    instrumentée.
11. **Navigation/retour et focus** : `Controls::sync` (`scene_ui.rs`
    l. 151-165) remplace le panneau et revient toujours au village
    (`Retour` depuis une Boutique ouverte par l'aide → village, pas aide) ;
    pas de pile d'historique. `focused` n'est pas remis à faux par `Échap`
    sans panneau sur le village (cadre or persistant). Premier `F6` : ne
    cycle pas, révèle le focus initial (`Retour` en bas de l'aide, avant les
    liens du haut ; en boutique le premier bouton `Cat. -`).
12. **Boutons et ergonomie** : rangée d'action en bas partage la zone du
    pied de page (`Niv 1 XP 0/1 (1 restants)` passe sous/à côté des
    boutons) ; boutons à largeur égale (le `Retour` de l'aide occupe 720 px
    de large), pas d'état survol/appui, pas de changement de curseur ; le
    texte `Acheter` de la fiche détail n'est pas cliquable (seul le bouton
    du bas agit) ; listes sans barre de défilement ni molette ; les
    boutons `1`/`2`/`Retour` du menu mini-jeux doublonnent le texte.

### P2 — plus tard

13. **Accents** : limite du jeu de glyphes `1_000` (« SUCCES »,
    « Debloquer », « verrouille », « Nourriture »…), repli d'accents
    encore présent.
14. **Séparateur de milliers** : grands nombres affichés sans espace
    (`140000`, `100000`), comme en V10.
15. **Marqueurs et icônes** : remplacer `[ ]`/`[x]`, `[verrou]`, `[1]`/`[2]`,
    `>` par les glyphes/icônes d'origine ; repli nom brut
    `unwrap_or_else(|| name.to_string())` encore possible.
16. **Aide/Statut/Événements** : contenus et libellés client à remplacer
    par les écrans et textes `.LANG` d'origine (menu pause, options, langue,
    crédits, contact, statut complet, calendrier) ; pas de service social ou
    de récompenses inventées.

## Corrections à faire (ordre recommandé)

1. **Clic village** (P1 §6) : supprimer l'achat implicite dans la branche
   `else if !shop.is_empty()` du clic monde (`main.rs` l. 4503) ; réserver
   l'achat à la boutique ou à un mode placement explicite ; ne déplacer le
   curseur/aperçu que sur action de placement ; ajouter un test de clic sur
   sol vide (aucun `attempt_buy`, aucune collecte).
2. **Libellés** (P1 §7) : mapper `21_023` (`VIP_LEVEL_*`,
   `coin_level_up_*`, `xp/coin_quest_*`) et `21_014` vers les clés `.LANG`
   ou des libellés localisés documentés ; afficher une description localisée
   pour `Info` (pas `name/sprite/anim`) ; formater ou masquer
   `Quest_SkipBTN` ; localiser les boutons de scène (`.LANG`) et remplacer
   les marqueurs en bracket.
3. **Sons boutique** (P1 §8) : ajouter/extraire `sfx_shop_object_buy` et
   `sfx_shop_object_locked` dans le cache local hors dépôt, ou prévoir un
   repli explicite documenté ; vérifier les labels via un test de couverture
   manifeste.
4. **Confirmation d'achat** (P1 §9) : ajouter une étape de confirmation
   distincte (second `Entrée`/bouton `Confirmer`) ou retirer l'annonce de la
   note R9 ; garder la sélection sans achat.
5. **Transitions** (P1 §10) : appliquer `Effect` aux boutons de scène
   (`Controls::draw` ou les dessiner dans `Ui` avec `fx`), mesurer la durée
   réelle à l'ouverture/fermeture et au passage titre→village.
6. **Navigation/focus** (P1 §11) : conserver l'écran précédent dans
   l'historique si le retour doit revenir à l'aide, ou documenter le retour
   au village ; remettre `focused=false` sur fermeture/`Échap` ; ordonner le
   focus de l'aide selon l'ordre visuel ; clarifier le premier `F6`.
7. **Boutons/ergonomie** (P1 §12) : réserver le pied de page, adapter la
   largeur des boutons à leur libellé, ajouter survol/appui/focus et
   défilement (molette/barre), rendre la fiche détail cohérente, retirer le
   doublon texte/boutons des mini-jeux.
8. **Écrans manquants et 1:1** (P0 §1-5) : implémenter menu/pause,
   options, langue, crédits, contact, VIP/IAP/bonus quotidien, statut/nom
   village/social, Dino World/loterie ; obtenir des références originales à
   résolution et sauvegarde égales (R10) puis rejouer H2 strict.

## Limites

- **Bureau Hyprland partagé** : un autre agent (R10) exécutait et relançait
  des instances sur son propre serveur Xvnc et a changé de bureau pendant
  la passe. Toutes les preuves retenues ont été vérifiées avec
  `hyprctl activeworkspace == 8` et `activewindow.pid == PID` avant/après
  capture ; les actions souris passent par un périphérique uinput absolu
  dédié. Un clic synthétique isolé a atteint une autre fenêtre au tout début
  quand un bureau tiers était actif (coordonnées 57,56) ; aucune fenêtre
  tierce n'a été fermée ni modifiée intentionnellement. Les scripts
  d'injection (`/tmp/v11_*.sh`, `/tmp/v11_mouse.py`) et le socket sont
  hors dépôt.
- **Profil vide niveau 1** : aucun mini-jeu lançable (3/30), aucun succès
  débloqué (popup non déclenchable), aucune collection complète ; seul un
  objet prêt a été collecté par le clic monde (`fun_stonedrawingwall +230`,
  état mémoire, **aucune sauvegarde** `S` écrite ; dossier `saves/` vide).
- **Sons** : vérification statique des libellés et présence du flux audio
  PipeWire et d'événements client pendant les actions ; aucune écoute
  subjective, aucune mesure de volume/latence ; deux labels manquants
  identifiés.
- **Captures** : le curseur système est visible sur certaines captures
  d'action ; les captures « chargement » n'ont pas été retenues (fenêtre
  prête après les 0,9 s de chargement) ; aucune capture de référence
  originale nouvelle, aucune mesure H2 de conformité 1:1.
- `crates/reborn-app/src/main.rs` et les fichiers interdits n'ont pas été
  modifiés ; les corrections sont documentées, pas appliquées.
