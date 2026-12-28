# C11 — Nurserie et élevage en UI Reborn

- **Branche** : `agent/nurserie-reborn`
- **Base** : `36947cd` (intègre C10 et attribue C11 ; C9 et C10 présentes dans `main`)
- **Périmètre** : `crates/reborn-app/src/ui_nursery.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  tests internes de `ui_nursery.rs` et de `main.rs`, cette note.

## Résultat

Écran Nurserie reconstruit avec le kit `ui_reborn` (`Bounds`, `ButtonState`,
`localized`, `focus`) d'après les captures #10–#13 et
`docs/design/ui-reborn-ecrans.md` §3 :

- panneau bleu clair, en-tête bleu moyen avec titre
  `MessageBreedingMenu_Title`, ligne d'indice (`MarketHatch_OpenNestFill` /
  `MarketHatch_BeforeLost` / `MessageBreedingMenu_Desc`) et description
  `MessageBreedingMenu_Desc` ;
- grille de 3 nids (x 29,0–90,9 %, y 34,9–74,8 %) avec état et icône :
  - vide (`MessageOpenNest`, nid + étiquette violette, bouton
    `MessageBreedingMenu_Button_Breed`) ;
  - en cours (œuf, nom localisé de l'espèce, compte à rebours
    `MessageBreedingMenu_UntilRdy`, bouton `MessageBreedingMenu_Instant`) ;
  - bébé prêt/parti (`state >= 2`, œuf, `MessageBreedingMenu_TimeTilSick`,
    bouton `MessageBreedingMenu_Button_Breed`) ;
  - verrouillé (carte bleu moyen, cadenas, bouton
    `MessageBreedingMenu_Button_Unlock`) ;
- boutons verts contextuels sous chaque nid (survol, appui, focus clavier or) ;
- pied à deux cases blanches « Families Completed » (`MessageBreedingMenu_Info1`,
  repli `-`) / « Families Available » (`MessageBreedingMenu_Info2`, nombre de
  nids libres de la sauvegarde) ;
- panneau de famille (modale bleue centrée, décision de design R14) : nom de
  l'animal (`element_label`), stade (`MessageContextButtonBaby*`,
  `MessageOpenNest`), compte à rebours, récompense
  (`MarketCollectionReward_Reward` + production `21_001` via
  `Catalog::production`), condition de déblocage (`MessageBreedingMenu_Unlock1`)
  et bouton d'action ;
- fermeture par X rouge (`Selection::Close`) et fermeture de la modale
  (`Selection::DetailClose`) ;
- interactions : clic carte = sélection + panneau de famille, clic bouton =
  action, molette sur le panneau = nid précédent/suivant, flèches
  gauche/droite et Entrée conservées, Échap ferme d'abord la modale ;
- aucune valeur de gameplay inventée : les états, durées et récompenses
  viennent de `IceAgeBreeding` et de `21_001` ; l'action d'un nid réutilise
  le comportement existant (`nursery_activate`, mêmes sons/messages R6).

## Décisions et provenance

- `timer_or_value` affiché en `HH:MM:SS` (champ brut, confiance moyenne,
  aucune progression simulée) ; provenance `research/22-breeding.md`.
- Compteur « Families Completed » : aucune table de familles décodée →
  repli `-` (comportement existant) ; « Families Available » = nids libres
  (`state == 1`). `research/29-familles-elevage.md`.
- Récompense de famille = pièces par cycle de production `21_001` (`ints[4]`),
  confiance moyenne (`reborn-core::Catalog::production`).
- La modale de famille est une décision de design R14 (non capturée).
- Les variantes `Sick` (`state >= 2`) affichent le stade « Baby Ready »
  (`MessageContextButtonBabyReady`) et le bouton « Get a Baby » d'après la
  capture #13 (bébé prêt) ; le texte `MessageBreedingMenu_GotSick2` reste
  disponible pour une confirmation ultérieure, non affiché ici.

## Commandes et tests exécutés

```bash
bash tools/agent.sh env cargo test --locked -p reborn-app ui_nursery
# 5 tests ui_nursery (layout 1280×720 et 938×522, états nid vide/en cours/
# prêt/verrouillé, compte à rebours et libellés .LANG, récompense 21_001,
# absence de marqueurs bracket)
bash tools/agent.sh env cargo test --locked -p reborn-app
# 65 tests, 0 échec
bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets
# 2 avertissements préexistants dans main.rs (2986, 3727), aucun dans ui_nursery
./dev agent check
```

`./dev agent check` : OK (build, tests workspace, Clippy, 88 tests outils).

## Limites

- Aucune table de familles complétées/disponibles n'est décodée : les
  compteurs du pied sont un repli documenté, pas les nombres exacts des
  captures.
- Aucun coût de déblocage / d'accélération n'est décodé : les boutons
  `Unlock` et `Instant Finish` déclenchent le comportement existant (refus/
  son), sans transaction ni invention de prix.
- Le sens de `flag` et `timer_or_value` reste à confirmer sur une capture
  occupée ; le compte à rebours est un affichage.
- Rendu non contrôlé visuellement dans une fenêtre (pas de capture écran
  exécutée) ; tests de layout et compilation uniquement.

## Prochaine vérification

- Contrôle visuel `./dev run` / `./dev smoke` sur l'écran Nurserie (nid vide,
  œuf, verrouillé) aux deux résolutions, puis validation par l'orchestrateur
  (`./dev agent integrate nurserie-reborn <SHA>`).
