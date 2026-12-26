# Plan de correction 1:1 — consolidation V9/V10/V11

Plan unique du 26 décembre 2026, branche `agent/plan-corrections` (tâche V12).
Il consolide et déduplique les écarts restants des passes V9
([rapport-v9.md](rapport-v9.md)), V10 ([rapport-v10.md](rapport-v10.md)) et
V11 ([rapport-v11.md](rapport-v11.md)), avec leurs notes de recherche
([45](../research/45-validation-ecrans.md),
[50](../research/50-validation-post-r7.md),
[52](../research/52-validation-post-r9.md)) et les checklists
[01](../docs/validation/01-titre-chargement.md) à
[11](../docs/validation/11-mini-jeux.md).
Aucun code n'est modifié par cette passe. Les preuves nommées ci-dessous sont
des captures, journaux et rapports **locaux hors dépôt** ; aucune capture,
sauvegarde, table ni texte `.LANG` n'entre dans Git.

## 1. Synthèse

- Les P0 ciblés par R7/R8 sont **résolus et vérifiés** : glyphes magenta
  (0 pixel sur 45 captures V11), prix boutique à `0` (plus de repli
  d'affichage), menu mini-jeux `M` (ouverture/fermeture), recouvrements HUD
  et libellés techniques `[P]`/`[O]`/`[K]`/`ani_aardvark2`.
- R6/R9 ont livré les écrans/panneaux (nurserie, quêtes, collections,
  succès, déblocages, aide, statut, VIP, événements, mini-jeux) et la
  navigation réelle (clic souris uinput + clavier) sur 1280×720 et 938×522.
- Le 1:1 reste **bloqué par le rendu et la mise en page d'origine** (aucune
  conformité pixel mesurable ; H2 de référence à 96,9–97,2 % de pixels
  divergents), et par trois familles d'écrans encore absentes ou de
  remplacement : menu/pause et options, VIP/IAP/bonus/événements, statut/nom
  du village et social.
- Les passes V11 ont découvert de nouveaux défauts fonctionnels P1 que V9/V10
  ne pouvaient pas voir (souris non injectée en V10) : achat implicite au
  clic sur le sol vide, confirmation d'achat absente, sons d'achat hors
  cache, boutons hors transition, retour/focus incohérents.

### Exclusions de périmètre (non applicables ici)

La tâche V12 est documentaire : `crates/**`, `AGENTS.md`, `PROGRESS.md`,
`Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh` et les assets
sont hors périmètre. Le plan ne propose aucun contenu propriétaire.

## 2. Conventions

- **Priorités** :
  - **P0** — bloque la conformité 1:1 ou une fonctionnalité majeure du jeu.
  - **P1** — défaut fonctionnel, de libellé ou d'ergonomie visible.
  - **P2** — finition, confort, contenus non décodés.
- **Effort** (indicatif, hors collecte de références originales) :
  - **S** : ≤ 0,5 jour ;
  - **M** : 0,5 à 1,5 jour ;
  - **L** : > 1,5 jours / plusieurs passes.
- **Statut des valeurs** : une valeur non décodée reste « à confirmer » et
  **ne doit pas être inventée** (notamment `RewardScale::default()`, champs
  numériques VIP/événements non décodés).
- **Numérotation** : `PC-NN` est stable et unique dans ce plan ; les
  références Vx/Lx renvoient aux rapports sources.

## 3. Items P0 — bloquants 1:1

### PC-01 — Rendu 1:1, mise en page et HUD d'origine

| Champ | Contenu |
|---|---|
| Écrans | Tous : titre, village/HUD, boutique, quêtes, nurserie, collections, succès, déblocages, aide/statut/VIP/événements, mini-jeux |
| Écart observé | Les panneaux R6/R9 sont des écrans de remplacement : cadre sombre translucide, boutons bleus `skin.plate`, rangée d'action en bas, aide/Statut/VIP/Événements textuels. Fond, caméra, HUD (VIP, avatar, social, bulles), sprites et cadrages diffèrent. Titre sans logo. H2 de référence à 938×522 : plein 96,950 % (MAE 63,280), haut 97,014 % (MAE 69,582), bas 97,219 % (MAE 92,125), XP 96,923 % (MAE 63,249) ; aucun scénario de référence ne passe. |
| Preuve | [rapport-v9.md](rapport-v9.md) §Synthèse et §Écarts restants P0 §6 ; [research/50](../research/50-validation-post-r7.md) §3.1 ; [rapport-v11.md](rapport-v11.md) §Écarts restants P0 §1 ; captures locales `~/iav-validation/post-r7/captures/`, `~/iav-validation/post-r8/final/`, `~/iav-validation/post-r9/final/` ; `~/iav-validation/rapport-post-r7.json`. |
| Correction attendue | Reprendre R10 (visuels 1:1) : mesurer la géométrie et les assets natifs (fond titre, barre haute `83,0–777,44`, GOALS/STUFF, badges, panneaux, police), remplacer les formulations/layouts client par les dispositions d'origine, brancher VIP/avatar/social/bulles dans le HUD. Obtenir des références originales à résolution **et** sauvegarde égales (938×522 et/ou 1280×720), puis rejouer H2 strict (`threshold = 0`, `max_diff_ratio = 0`) et `--baseline` sur le manifeste V9. Ne pas relâcher les seuils sans justification archivée. |
| Dépendance / effort | R10 (visuels 1:1), émulateur/Waydroid ou sauvegardes originales égalisées ; **L** (plusieurs passes, chaque écran à revalider). |

### PC-02 — Menu/pause original, options, langue, aide, crédits, contact

| Champ | Contenu |
|---|---|
| Écrans | `08-menu-aide` : menu pause, options/réglages, langue, aide, crédits, contact |
| Écart observé | `H`/`Menu` ouvrent une aide R9 de remplacement (liste de liens + deux lignes de raccourcis), pas le menu original ni ses entrées. `Échap` ne met pas en pause (seul ferme un panneau ou désélectionne). Options, changement de langue, crédits (`21_021`), contact (`21_027`), catégories d'aide (`21_026`, `MainHelp_*`) absents ; pile de retour `FUN_0049e844` non implémentée ; `m_title` non joué au retour titre. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P0 §2 et §Validation par écran ; [research/52](../research/52-validation-post-r9.md) §4-§5 ; [checklist 08](../docs/validation/08-menu-aide.md) §Exécution V8 ; captures locales `post-r9/final/03-aide-clic-menu-1280.png`, `04-aide-lien-boutique-1280.png`, `32-aide-clic-menu-938x522.png`. |
| Correction attendue | Implémenter les panneaux et entrées avec les clés `.LANG` (`MainResume`, `MainHelp`, `MainOptions`, `MainLanguage`, `MainAbout`, `MainSettings`, `MainSounds`, `MainNotifications`, `MainConnect`, `MainReset`, `MainQuit`, `MainHelp_*`, `MainCredits_Title`, `Contact_Contact_Menu_Title/Address/Email`), les tables `21_021` (crédits), `21_027` (contacts), `21_026` (aide), la pile de retour et les sons (`sfx_ui_open`/`close`/`back`/`select`/`confirm`/`denied`, `m_title`). Ordre de fermeture conforme à `FUN_0049e844` / `FUN_004bcc38`. Mettre à jour la checklist 08. |
| Dépendance / effort | PC-01 (layout 1:1), PC-08 (formatage `.LANG`), tables `.LANG`/`21_026` (confiance basse sur champs numériques) ; **L**. |

### PC-03 — VIP, IAP, bonus quotidien et événements originaux

| Champ | Contenu |
|---|---|
| Écrans | `09-vip-iap-evenements` : VIP, IAP, bonus quotidien/défi quotidien, événements communautaires |
| Écart observé | `V` affiche les 10 premières lignes de `21_023` avec identifiants bruts (`VIP_LEVEL_1`, `coin_level_up_1`, `xp_quest_2`, `coin_quest_2`), sans niveau VIP joueur déduit ni paliers/progression. `E` affiche les thèmes bruts de `21_014` (`XMAS`, `HALLOWEEN`…) et « calendrier indisponible ». Aucune route IAP ni bonus quotidien (`MessageIAP_*`, `MessageDaily*`, `MainComm*`), aucune sauvegarde `IceAgeDailyBonus`. Seuls les bonus VIP de montée de niveau et les tables chargées (`21_023`=51, `21_018`=10) existent. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P0 §3 et §Validation par écran (lignes VIP/Événements) ; [research/52](../research/52-validation-post-r9.md) §4-§5 ; [checklist 09](../docs/validation/09-vip-iap-evenements.md) ; captures locales `post-r9/final/11-vip-1280.png`, `12-evenements-1280.png`, `37-vip-938x522.png`, `38-evenements-938x522.png`, `44-`/`45-vip-*`. |
| Correction attendue | Mapper les tables et clés : `VIP_*` (52), `MessageIAP_*` (46), `MessageDaily*` (29), `MainComm*`/`MainLiveOps*` ; tables `21_022` (niveaux), `21_023` (récompenses), `21_024` (avantages), `21_025`, `21_019` (devises), `21_014`/`21_016`/`21_017` (événements) ; sauvegarde `IceAgeDailyBonus`. États IAP distincts (achat, annulé, terminé, échec connexion) sans paiement réel inventé ; bonus quotidien état réclamé/non réclamé persisté ; titres/descriptions d'événements localisés. Ne figer aucun champ numérique non décodé (le noter « à confirmer »). |
| Dépendance / effort | PC-01, PC-07 (mapping libellés), décodage des champs numériques VIP/événements (confiance basse) ; **L**. |

### PC-04 — Statut du village, nom du village et social

| Champ | Contenu |
|---|---|
| Écrans | `10-statut-village` : statut, nom du village, social/amis/voisins |
| Écart observé | `B` affiche un résumé niveau/XP, pièces/glands, objets/succès. Pas de titre `MessageVillageStatus_Title` (présent dans `22.pak_001.json`), pas de catégories Animal/Safety/FunBuilding/Size/Reputation/Decoration, pas de nom de village ni de saisie (`MessageVillageName_*`), pas de social (`MessageHUD_Tools_Social`), alors que les badges `AMIS`/`VIP` sont dessinés dans le HUD. La page `VillageStatus` de `reborn-render::scenes` n'est pas branchée. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P0 §4 ; [research/52](../research/52-validation-post-r9.md) §4 ; [checklist 10](../docs/validation/10-statut-village.md) §Exécution V8 ; captures locales `post-r9/final/10-statut-1280.png`, `36-statut-938x522.png`. |
| Correction attendue | Brancher un panneau de statut complet avec les catégories `.LANG` et les valeurs de l'état du village ; écran de nom avec champ/valider/annuler et persistance `IceAgeVillage` (selon sémantique confirmée, confiance moyenne aujourd'hui) ; panneau social avec liste/actions ou repli documenté (aucun backend, `server/` vide) sans inventer de fonctionnalité. Sons `sfx_ui_confirm`/`denied`/`open`/`close`. |
| Dépendance / effort | PC-01, PC-08 (saisie/formatage), sémantique des champs `IceAgeVillage` à confirmer (recherche/22-30) ; **M–L**. |

### PC-05 — Mini-jeux : parties, pause, résultats et retour

| Champ | Contenu |
|---|---|
| Écrans | `11-mini-jeux` : menu `M`, Kung Fu Scrat, Sid's Egg Rescue |
| Écart observé | Menu `M` ouvert/fermable (résolu R8), mais sur profil vide niveau 1 `Key1`/`Key2` sont refusés (déblocages `21_018` : kung_fu=3, sid=30). Aucune capture de partie, pause, résultats ni retour au village après partie. |
| Preuve | [rapport-v10.md](rapport-v10.md) §P0 menu mini-jeux et §Écarts P1 §6 ; [rapport-v11.md](rapport-v11.md) §Écarts P0 §5 et §Validation par écran (Mini-jeux) ; captures locales `post-r8/final/11-minijeux-touche-m-1280.png`, `post-r9/final/24-minijeux-1280.png`, `41-minijeux-938x522.png`. |
| Correction attendue | Créer un profil isolé de test avec déblocages (niveau ≥ 30, sauvegarde de test hors dépôt) et vérifier au clavier/souris : menu → `1`/`2` → `Espace`/`X`/`Bas` → `P` → `Entrée` → `Échap` sur les deux jeux ; capturer HUD, pause, résultats, retour ; corriger les écarts constatés sans inventer de récompense (`RewardScale::default()` reste en attente de décodage, cf. PC-20). |
| Dépendance / effort | Profil/sauvegarde de test niveau ≥ 30 hors dépôt ; **M** pour la vérification et les correctifs d'exécution. |

## 4. Items P1 — importants

### PC-06 — Clic sur le sol vide = tentative d'achat implicite (et collecte)

| Champ | Contenu |
|---|---|
| Écrans | Village/HUD, placement |
| Écart observé | La branche `else if !shop.is_empty()` du clic monde (`main.rs` l. 4503-4525) tente d'acheter le premier élément de l'onglet de boutique courant et déplace l'aperçu de placement à chaque clic hors panneau. Journal observé : `buy refused: ani_aardvark (verrouille: niveau 17 requis (vous: 1))` plusieurs fois ; un clic a aussi collecté `fun_stonedrawingwall (+230 coins)`. Comportement découvert par les clics réels V11 (non vu en V10). |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P1 §6 ; [research/52](../research/52-validation-post-r9.md) §5 (Clic village) et §2 (journal) ; journal local `~/iav-validation/post-r9/logs/client-1280.log`. |
| Correction attendue | Supprimer l'achat implicite dans la branche du clic monde ; réserver l'achat à la boutique ou à un mode placement explicite ; ne déplacer curseur/aperçu que sur action de placement ; ne collecter que sur action ciblée. Ajouter un test de clic sur sol vide (aucun `attempt_buy`, aucune collecte). |
| Dépendance / effort | Aucune ; **S–M** (modification ciblée `main.rs` + test). |

### PC-07 — Identifiants bruts VIP/Événements/Info boutique

| Champ | Contenu |
|---|---|
| Écrans | VIP (`V`), Événements (`E`), boutique `Info` |
| Écart observé | `VIP_LEVEL_1`, `coin_level_up_1`, `xp_quest_2`, `coin_quest_2` absents de `22.pak_001.json` et affichés bruts ; thèmes `XMAS`, `HALLOWEEN` bruts et phrase client « calendrier indisponible » ; `Info` boutique affiche `ani_aardvark sprite 8 anim 2` (identifiant technique) en mode normal. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P1 §7 (puces VIP, Événements, Info) ; [research/52](../research/52-validation-post-r9.md) §4 (clés `.LANG`) et §5 ; captures locales `post-r9/final/07-`/`08-`/`09-boutique-*` (dont `Info`), `11-vip-1280.png`, `12-evenements-1280.png`. |
| Correction attendue | Mapper `21_023` (`VIP_LEVEL_*`, `coin_level_up_*`, `xp/coin_quest_*`) et `21_014` vers les clés `.LANG` ou des libellés localisés documentés (provenance + confiance) ; afficher une description localisée dans `Info` (nom/description de `21_001`/`21_002`, pas `name/sprite/anim`). |
| Dépendance / effort | PC-03 (screens VIP/Événements), identification des clés manquantes dans `.LANG`/tables ; **M**. |

### PC-08 — Chaînes `.LANG` à substituants affichées brutes

| Champ | Contenu |
|---|---|
| Écrans | Quêtes (`Quest_SkipBTN`) |
| Écart observé | `Quest_SkipBTN` (« Passer pour %i\[29] ») s'affiche brut dans les quêtes 1280 et 938×522 ; le code affiche la chaîne `.LANG` sans substituer `%i` (`main.rs` l. 2524). |
| Preuve | [rapport-v10.md](rapport-v10.md) §Écarts P1 §9 ; [rapport-v11.md](rapport-v11.md) §Écarts P1 §7 et §Validation par écran (Quêtes) ; captures locales `post-r8/final/06-quetes-1280.png`, `18-quetes-938x522.png`, `post-r9/final/17-quetes-*.png`. |
| Correction attendue | Formater `%i` (et séquences `\[nn]` associées selon le format `.LANG` décodé) ou masquer le bouton si la valeur n'est pas disponible ; ajouter un test de rendu de chaîne à substituant. Documenter dans `research/` la convention de formatage si nécessaire. |
| Dépendance / effort | Convention de formatage `.LANG` à confirmer (recherche/format) ; **S**. |

### PC-09 — Boutons de scène en dur, marqueurs bracket et accord « 1 restants »

| Champ | Contenu |
|---|---|
| Écrans | Tous les panneaux R9 (boutique, quêtes, nurserie, collections, succès, déblocages, aide, statut, VIP, événements, mini-jeux), HUD pied de page |
| Écart observé | Boutons de scène écrits en dur côté client (`Cat. -`, `Cat. +`, `Prec.`, `Suiv.`, `Acheter`, `Info`, `Retour`, `Deblocages`, `Succes`, `Evenements`, `Choisir`), pas issus des clés `.LANG` ; marqueurs `[verrou]`, `[ ]`/`[x]`, `[1]`/`[2]`, `>`, « verrouille », « Mode entrainement » restent en bracket ; « 1 restants » (accord) ; minijeux doublent texte `[1]`/`[2]` et boutons. |
| Preuve | [rapport-v10.md](rapport-v10.md) §Écarts P1 §10 ; [rapport-v11.md](rapport-v11.md) §Écarts P1 §7 et §Écarts P2 §15 ; [research/52](../research/52-validation-post-r9.md) §5 (Screens R9) ; captures locales `post-r9/final/` (boutique, quêtes, nurserie, mini-jeux, aide). |
| Correction attendue | Localiser les boutons via `.LANG` (`Main*`/`Quest_*`/`MessageBreedingMenu_*`/`Mainstore_*` confirmées) ; remplacer les marqueurs bracket par les glyphes/icônes d'origine lorsque l'asset est identifié, sinon libellé localisé documenté ; corriger le pluriel (« 1 restant ») ; retirer le doublon texte/boutons des mini-jeux. |
| Dépendance / effort | PC-01 (assets/icônes et layout), clés `.LANG` des boutons à confirmer ; **M**. |

### PC-10 — Sons d'achat absents du cache local

| Champ | Contenu |
|---|---|
| Écrans | Boutique (achat et refus d'achat verrouillé) |
| Écart observé | `sfx_shop_object_buy` et `sfx_shop_object_locked` ne figurent pas dans `~/iav-cache/audio/manifest.tsv` (aucune entrée `sfx_shop*`, 381 sons) ; les appels `play_label` (`main.rs` l. 1509-1516, 1558, 1570) sont silencieux. Les 21 autres labels UI R9 existent ; flux PipeWire actif. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P1 §8 ; [research/52](../research/52-validation-post-r9.md) §4 (Manifeste) ; [checklist 03](../docs/validation/03-boutique.md) §Tables et sons. |
| Correction attendue | Ajouter/extraire `sfx_shop_object_buy` et `sfx_shop_object_locked` dans le cache local **hors dépôt** depuis l'APK possédé, ou prévoir un repli explicite documenté ; ajouter un test de couverture des labels `play_label` contre le manifeste. |
| Dépendance / effort | APK/cache local hors dépôt ; **S** (extraction + test) ou repli documenté. |

### PC-11 — Confirmation d'achat non implémentée (écart avec la note R9)

| Champ | Contenu |
|---|---|
| Écrans | Boutique (`Acheter`/`Entrée`) |
| Écart observé | La note d'intégration R9 annonce « L'achat exige une confirmation distincte ». Le code n'a ni écran ni état de confirmation : `Acheter`/`Entrée` appelle directement `attempt_buy` (`main.rs` l. 3933-3960). Observé sur `Castor` (verrou niveau 2) : le clic journalise immédiatement `buy refused: ani_beaver (verrouille: niveau 2 requis (vous: 1))`. Seule la sélection de ligne est distincte. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écart avec la note R9 et §Écarts P1 §9 ; [research/52](../research/52-validation-post-r9.md) §5 (Achat) ; journal local `~/iav-validation/post-r9/logs/client-1280.log`. |
| Correction attendue | Ajouter une étape de confirmation distincte (second `Entrée`/bouton `Confirmer`, clé `.LANG` à confirmer) en conservant la sélection sans achat, ou corriger la note R9 et documenter le comportement actuel ; dans les deux cas, trancher contre l'original (action à confirmer par capture vidéo si possible). |
| Dépendance / effort | PC-06 (cohérence des actions d'achat), référence originale de l'écran de confirmation (à confirmer) ; **S–M**. |

### PC-12 — Transitions : boutons hors fondu et durée non mesurée

| Champ | Contenu |
|---|---|
| Écrans | Tous les panneaux (ouverture/fermeture), titre → village |
| Écart observé | `panel_fade` n'anime que le panneau (`Ui::panel`/`draw_page`, `main.rs` l. 4837-4839) ; `controls.draw` (`main.rs` l. 5180) dessine les boutons sans `Effect` : apparition/disparition brutes pendant le fondu (captures `25-transition-ouverture-1280`, `26-transition-fermeture-1280`). `Transition::PANEL` reste provisoire (220 ms, 40 px, confiance basse), durée réelle non mesurée instrumentée. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Synthèse (Transitions) et §Écarts P1 §10 ; [research/52](../research/52-validation-post-r9.md) §5 (Transition) ; [checklist 06](../docs/validation/06-collections.md) §Transitions. |
| Correction attendue | Appliquer `Effect`/`Fade` aux boutons de scène (`Controls::draw` ou les dessiner dans `Ui` avec `fx`), mesurer la durée réelle à l'ouverture/fermeture et au passage titre→village (instrumentation hors dépôt ou capture vidéo), comparer à l'original Android et ajuster `Transition::PANEL` avec provenance/confiance. |
| Dépendance / effort | PC-01 (layout), capture vidéo originale pour la durée réelle ; **M**. |

### PC-13 — Navigation/retour et focus

| Champ | Contenu |
|---|---|
| Écrans | Aide, boutique et panneaux ouverts par aide/liens, village |
| Écart observé | `Controls::sync` (`scene_ui.rs` l. 151-165) remplace le panneau et revient toujours au village : `Retour` depuis une Boutique ouverte par l'aide → village, pas aide (pas de pile d'historique). `focused` n'est pas remis à faux par `Échap` sans panneau sur le village (cadre or persistant). Premier `F6` ne cycle pas : il révèle le focus initial (`Retour` en bas de l'aide, avant les liens du haut ; en boutique le premier bouton `Cat. -`). |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P1 §11 et §Synthese (Boutons et focus) ; [research/52](../research/52-validation-post-r9.md) §5 (Scènes/boutons) ; captures locales `post-r9/final/13-` à `16-aide-*`, `46-`/`47-village-focus-*`. |
| Correction attendue | Conserver l'écran précédent dans une pile d'historique si le retour doit revenir à l'aide (comportement original à confirmer par `FUN_0049e844`), sinon documenter le retour au village ; remettre `focused=false` sur fermeture/`Échap` ; ordonner le focus de l'aide selon l'ordre visuel (liens du haut avant `Retour`) ; clarifier le premier `F6` (cycle ou révélation documentée). |
| Dépendance / effort | PC-02 (pile de retour), original à confirmer ; **M**. |

### PC-14 — Ergonomie des boutons et panneaux

| Champ | Contenu |
|---|---|
| Écrans | Tous les panneaux R9, pied de page HUD |
| Écart observé | Rangée d'action en bas partage la zone du pied de page (`Niv 1 XP 0/1 (1 restants)` passe sous/à côté des boutons) ; boutons à largeur égale (le `Retour` de l'aide occupe 720 px) ; pas d'état survol/appui ni changement de curseur ; le texte `Acheter` de la fiche détail n'est pas cliquable (seul le bouton du bas agit) ; listes sans barre de défilement ni molette (quêtes, succès 37, déblocages) ; boutons `1`/`2`/`Retour` des mini-jeux doublonnent le texte. |
| Preuve | [rapport-v11.md](rapport-v11.md) §Écarts P1 §12 et §Validation par écran ; [research/52](../research/52-validation-post-r9.md) §2-§3 ; captures locales `post-r9/final/` (aide, boutique, succès, mini-jeux). |
| Correction attendue | Réserver le pied de page hors zone d'action ; adapter la largeur des boutons à leur libellé ; ajouter survol/appui/focus et changement de curseur ; rendre la fiche détail cohérente (texte `Acheter` cliquable ou clairement non interactif) ; ajouter défilement molette/barre pour les listes longues ; retirer le doublon texte/boutons des mini-jeux. |
| Dépendance / effort | PC-01 (layout 1:1) et PC-09 (libellés) ; **M**. |

### PC-15 — Popup de succès absent

| Champ | Contenu |
|---|---|
| Écrans | Succès (`K`), village |
| Écart observé | `Achievement_Popup_Complete` n'est réutilisé que comme titre du panneau `K` ; `sfx_achievement` est joué sans popup ; non déclenchable sur profil vide (0/37 succès). |
| Preuve | [rapport-v10.md](rapport-v10.md) §Écarts P1 §7 ; [rapport-v11.md](rapport-v11.md) §Écarts P1 (pas de popup, cf. V10) ; [checklist 07](../docs/validation/07-succes.md) §Exécution V8 ; [rapport-v9.md](rapport-v9.md) §P1 §9. |
| Correction attendue | Implémenter le popup (`Achievement_Popup_Complete`, titre, récompense, bouton de validation, `sfx_achievement` synchronisé), puis le vérifier sur un profil de test avec au moins un succès débloqué (sauvegarde hors dépôt). |
| Dépendance / effort | Profil de test avec succès débloqué ; **M**. |

### PC-16 — Actions de panneaux non démontrées

| Champ | Contenu |
|---|---|
| Écrans | Boutique (achat réussi, vente/rangement), village (collecte ciblée), nurserie (élevage, éclosion, soin), quêtes (accepter, suivre, terminer), collections (popup de complétion) |
| Écart observé | V10 : achats/ventes, collecte, élevage, acceptation de quête restent partiels ou non démontrés (profil vide, souris non injectée) ; popup de collection complet codé mais non déclenché. V11 a validé la sélection/clic mais reste sur profil vide niveau 1, sans achat réussi, sans succès ni collection complète, sans sauvegarde écrite. |
| Preuve | [rapport-v10.md](rapport-v10.md) §Écarts P1 §8 et §Limites ; [rapport-v11.md](rapport-v11.md) §Limites (Profil vide niveau 1) ; [research/52](../research/52-validation-post-r9.md) §6 (Limites). |
| Correction attendue | Préparer un profil isolé de test hors dépôt avec ressources, objet/animal, quête active et collection avancée ; dérouler et capturer chaque action avec vérification journal/sons/récompense/état sauvegardé ; ajouter les corrections découvertes. Ne pas écrire de sauvegarde dans le profil réel. |
| Dépendance / effort | Sauvegarde de test ou scénario d'état non vide hors dépôt ; **M** (validation) + correctifs éventuels. |

## 5. Items P2 — plus tard

### PC-17 — Accents et glyphes manquants

| Champ | Contenu |
|---|---|
| Écrans | Tous (`SUCCES`, `Debloquer`, `verrouille`, `Mode entrainement`, `Resultat`, `Nourriture`, apostrophe droite `L'Age`) |
| Écart observé | Accents repliés/supprimés : limite du jeu de glyphes `1_000` (161 frames mappées) ; glyphes accentués non mappés (`research/25`), accents repliés ailleurs. |
| Preuve | [rapport-v9.md](rapport-v9.md) §P2 §11 ; [rapport-v10.md](rapport-v10.md) §P2 §11 ; [rapport-v11.md](rapport-v11.md) §P2 §13 ; [checklist 07](../docs/validation/07-succes.md) §Limites. |
| Correction attendue | Étendre le mapping de glyphes (`research/25`, D2/F2) ou documenter l'impossibilité si le jeu de glyphes original ne contient pas l'accent ; traiter l'apostrophe droite (`L'Age`) conformément à l'original. |
| Dépendance / effort | Atlas `1_000`/mapping glyphes (D2/F2) ; **M**. |

### PC-18 — Repli nom brut si clé de localisation manquante

| Champ | Contenu |
|---|---|
| Écrans | Listes/détails (boutique, quêtes, collections, succès, nurserie) |
| Écart observé | `unwrap_or_else(\|\| name.to_string())` encore possible si une clé `loc_key` manque dans le catalogue ; risque d'afficher `ani_*` en mode normal. |
| Preuve | [rapport-v10.md](rapport-v10.md) §P2 §12 ; [rapport-v11.md](rapport-v11.md) §P2 §15 ; [rapport-v9.md](rapport-v9.md) §P2 §12 (repli prix résolu, repli nom restant). |
| Correction attendue | Remplacer le repli silencieux par un état explicite (libellé générique localisé + diagnostic journalisé hors capture) et ajouter un test de couverture des `loc_key` du catalogue chargé. |
| Dépendance / effort | Aucune (test avec cache de test ou fixture hors dépôt) ; **S**. |

### PC-19 — Marqueurs/icônes bracket et séparateur de milliers

| Champ | Contenu |
|---|---|
| Écrans | Collections (`[ ]`/`[x]`), boutique (`[verrou]`), mini-jeux (`[1]`/`[2]`, `>`), soldes et prix |
| Écart observé | Marqueurs texte en bracket au lieu des glyphes/icônes d'origine ; grands nombres sans séparateur de milliers (`140000`, `100000`), comme en V10. |
| Preuve | [rapport-v11.md](rapport-v11.md) §P2 §14-§15 ; [rapport-v10.md](rapport-v10.md) §P2 §12 (repli) et §Détail résolu (marqueur `[verrou]` non localisé). |
| Correction attendue | Remplacer les marqueurs par les glyphes/icônes d'origine identifiés (sinon libellé localisé documenté) ; appliquer le séparateur de milliers selon la locale `.LANG` (confirmer le format original, ne pas deviner). |
| Dépendance / effort | PC-01 (assets), PC-07/PC-09 (libellés) ; **S–M**. |

### PC-20 — Dino World, loterie et barèmes de récompense

| Champ | Contenu |
|---|---|
| Écrans | `11-mini-jeux` : Dino World, loterie/chasse au trésor |
| Écart observé | Aucun écran ; noyaux partiels dans `reborn-core` (`DinoWorldProgress`, `Currency::LotteryTier*`), tables `21_020`/`21_018` (dino=25/35) ; barèmes `RewardScale::default()` non décodés, aucun paiement inventé (conforme W1). |
| Preuve | [rapport-v10.md](rapport-v10.md) §Écarts P2 §13 ; [rapport-v11.md](rapport-v11.md) §Écarts P0 §5 et P2 §16 ; [checklist 11](../docs/validation/11-mini-jeux.md) §Exécution V8/V9 ; [research/45](../research/45-validation-ecrans.md) §4.4 (ligne `11-mini-jeux`). |
| Correction attendue | Décoder les barèmes/tables (`RewardScale`, `21_020`, `21_018`) et documenter la provenance/confiance dans `research/` ; implémenter les écrans (clés `Minigame_*`, `Lottery_*`, sons `sfx_lottery_*`, `sfx_roulette_tick` à libellé à confirmer) ; ne jamais inventer de récompense tant que la valeur n'est pas décodée. |
| Dépendance / effort | Décodage tables/barèmes (recherche) et références originales ; **L**. |

### PC-21 — Logo de titre absent

| Champ | Contenu |
|---|---|
| Écrans | Titre (`01-titre-chargement`) |
| Écart observé | Aucun logo identifié dans les 149 PNG ; titre localisé `SNS_Game_Title` seulement ; convention locale facultative `textures/title-logo.png`. |
| Preuve | [rapport-v9.md](rapport-v9.md) §P2 §14 ; [rapport-v10.md](rapport-v10.md) §P2 §14 ; [rapport-v11.md](rapport-v11.md) §Écarts P0 §1 (titre sans logo). |
| Correction attendue | Identifier l'asset/logo d'origine dans l'APK/cache local (hors dépôt) et le charger via la convention locale, ou conserver le titre localisé documenté si l'asset est introuvable ; ne rien versionner dans le dépôt. |
| Dépendance / effort | Inventaire assets original hors dépôt ; **S–M**. |

### PC-22 — Sons non écoutés et `m_title` non vérifié

| Champ | Contenu |
|---|---|
| Écrans | Tous (UI, titre, mini-jeux) |
| Écart observé | `sfx_ui_open`/`close` câblés mais non écoutés subjectivement ; `m_title` non vérifié ; aucune mesure de volume/latence ; transition `Transition::PANEL` 220 ms non mesurée (cf. PC-12). |
| Preuve | [rapport-v9.md](rapport-v9.md) §P1 §10 et §Limites ; [rapport-v10.md](rapport-v10.md) §P2 §13 ; [rapport-v11.md](rapport-v11.md) §Synthese (Sons) et §Limites (Sons). |
| Correction attendue | Vérifier au journal/à l'écoute les labels UI et `m_title` (retour titre `0xc`/`0x12`, durée 300 via `FUN_00741c44`), mesurer au besoin volume/latence, et documenter les limites si l'écoute n'est pas possible. |
| Dépendance / effort | Environnement audio PipeWire, capture/écoute ; **M**. |

## 6. Matrice écran → items

| Checklist / écran | Items P0 | Items P1 | Items P2 |
|---|---|---|---|
| 01 Titre / chargement | PC-01 | — | PC-17, PC-21, PC-22 |
| 02 HUD village | PC-01, PC-04 | PC-06, PC-14 | PC-09, PC-17, PC-19 |
| 03 Boutique / Stuff | PC-01 | PC-07, PC-10, PC-11, PC-14, PC-16 | PC-09, PC-17, PC-18, PC-19 |
| 04 Quêtes | PC-01 | PC-08, PC-09, PC-14, PC-16 | PC-17, PC-18 |
| 05 Nurserie | PC-01 | PC-09, PC-14, PC-16 | PC-17, PC-18 |
| 06 Collections | PC-01 | PC-09, PC-12, PC-16 | PC-17, PC-18, PC-19 |
| 07 Succès | PC-01 | PC-09, PC-14, PC-15 | PC-17, PC-18 |
| 08 Menu / aide / options | PC-01, PC-02 | PC-09, PC-12, PC-13, PC-14 | PC-17, PC-22 |
| 09 VIP / IAP / événements | PC-01, PC-03 | PC-07, PC-09, PC-14 | PC-17 |
| 10 Statut / nom / social | PC-01, PC-04 | PC-09, PC-14 | PC-17 |
| 11 Mini-jeux / Dino / loterie | PC-01, PC-05 | PC-09, PC-12, PC-14 | PC-17, PC-20, PC-22 |

## 7. Déjà résolu et vérifié (à ne pas rouvrir sans régression)

| Point | Statut | Preuve |
|---|---|---|
| Glyphes magenta | Résolu R7, confirmé V9/V10/V11 : 0 pixel magenta sur 45 captures V11 | [rapport-v11.md](rapport-v11.md) §Synthèse ; [research/52](../research/52-validation-post-r9.md) §3.1 ; test `textures::tests::keyed_coverage_is_applied_once_only_to_4444` |
| Menu mini-jeux `M` (ouverture/fermeture) | Résolu R8 (`main.rs` l. 3779, 4155-4315) ; un 2e `M` referme | [rapport-v10.md](rapport-v10.md) §P0 menu mini-jeux |
| Prix boutique `0` | Résolu R8 : `shop_price_label` distingue devis valide/refusé/absent, plus de `unwrap_or(0)` d'affichage | [rapport-v10.md](rapport-v10.md) §P0 prix boutique ; test `shop_price_distinguishes_unavailable_from_free` |
| Recouvrements HUD / débordements | Corrigé R8 : panneaux sous le HUD, pied de page disjoint aux deux résolutions | [rapport-v10.md](rapport-v10.md) §Recouvrements HUD |
| Libellés `[P]`/`[O]`/`[K]`/`[L]`/`[C]` et `ani_*` en capture normale | Retirés R8, visibles seulement en diagnostic F2 | [rapport-v10.md](rapport-v10.md) §Libellés techniques |
| Écrans R6 (nurserie, quêtes, onglets boutique, collections, succès, déblocages) | Présents et vérifiés V10/V11 | [rapport-v10.md](rapport-v10.md) §Synthèse ; [rapport-v11.md](rapport-v11.md) §Validation par écran |

## 8. Ordre recommandé

1. **PC-06** (clic village, S–M) puis **PC-08** (formatage `.LANG`, S) et
   **PC-10** (sons d'achat, S) : correctifs rapides à fort impact visible.
2. **PC-02/03/04** (écrans P0 manquants) avec **PC-07/PC-09** (libellés) et
   **PC-13/PC-14** (navigation/focus/ergonomie), puis **PC-11/PC-12**.
3. **PC-05** (mini-jeux sur profil débloqué), **PC-15** (popup succès),
   **PC-16** (actions de panneaux) : validation fonctionnelle réelle.
4. **PC-01** (rendu/mise en page 1:1) en parallèle de R10 : obtenir des
   références originales à résolution et sauvegarde égales, puis rejouer H2
   strict et `--baseline` sur le manifeste V9 après chaque lot de rendu.
5. **PC-17 à PC-22** : finition (accents, marqueurs, logo, sons, Dino/loterie
   après décodage des barèmes).

## 9. Protocole de vérification

- Après chaque lot : `./dev check` (ou `bash tools/check.sh` selon la
  branche) pour build, tests, Clippy et format ; tests ciblés ajoutés pour les
  correctifs de logique (`PC-06`, `PC-08`, `PC-10`, `PC-18`).
- Captures locales hors dépôt (`~/iav-validation/post-r9/final/` et suivants)
  aux deux résolutions (1280×720 et 938×522), avec garde
  `activeworkspace`/PID si le poste Hyprland est partagé.
- H2 : références originales à résolution et sauvegarde égales uniquement ;
  `threshold = 0`, `max_diff_ratio = 0` ; tout `pass` devenant `fail`/`error`
  est une régression.
- Ne jamais versionner captures, sauvegardes, tables, `.LANG`, sons ni
  secrets ; toute valeur de gameplay reprise de l'original porte sa
  provenance et son niveau de confiance.

## 10. Limites de cette consolidation

- Plan fondé sur les preuves documentaires V9/V10/V11 et leurs notes
  (`research/45`, `50`, `52`) ; aucune nouvelle capture ni mesure n'a été
  produite par V12.
- Les preuves locales (`~/iav-validation/...`, `~/iav-cache/...`,
  `~/iav-extracted/...`) sont hors dépôt : elles sont référencées, pas
  copiées.
- Seules deux références originales existent (HUD village 938×522, état de
  jeu différent) ; aucune mesure 1:1 pour les autres écrans tant que R10 n'a
  pas produit de références à état égal.
- Certaines valeurs restent à confiance basse/moyenne et ne doivent pas être
  figées : sémantique de `21_002.category` comme niveau requis, barèmes
  `RewardScale`, champs numériques VIP/événements, durées réelles de
  transition, clés `.LANG` des boutons de scène et de la confirmation
  d'achat.
- Les efforts sont indicatifs et n'incluent ni la collecte d'assets/captures
  originales ni les validations longues sur émulateur/Android.
