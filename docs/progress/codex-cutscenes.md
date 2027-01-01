# codex-cutscenes — les cinématiques hors tutoriel

## Ce qui a été fait

- **Inventaire** de toutes les familles `Dialog_*` de `22.pak_001` (274 clés),
  avec le déclencheur de chacune et son état : [research/277](../../research/278-cinematiques-dialogues.md).
- **`004e7784` relu au désassemblage** (la décompilation échoue) : table de sauts
  `0165903c` (23 entrées, niveaux 8 à 30) puis chaîne de conditions
  « niveau minimum + drapeau de récit libre », dans l'ordre `0x3e9cb0` →
  `0x3f06c8`. Les arguments utiles des 130 appels `006f36cc` (type, portrait,
  côté, fond) et les quatre couples acteur/attente (`006f3dfc` `006f3c24`) sont
  relevés.
- **Implémentation** (`village_levels.rs`) : la table gagne le **niveau 8
  (série 5)** avec son acteur 3 et son attente de 1000 ms ; la chaîne ajoute les
  séries **15** (niveau ≥ 9), **18** (≥ 14), **19** (≥ 20), **16** (≥ 32) et
  **17** (≥ 34), chacune une seule fois (drapeaux de récit `006869b0`/`006869b4`
  en mémoire de session). Aucun second système : `Dialogue::level_story`,
  `Story` et `Levels::draw_story` inchangés.
- **`intro.rs`** : table des portraits portée aux huit indices utiles
  (`0165b5e0` : 8, 9, 10, 11, 12, 17, 18, 19) et clés numérotées sur deux
  chiffres pour les séries 18 et 19 (`Dialog_NewStoryDialog_18_01`, …).
- **Tests** : `la_table_ouvre_la_serie_du_niveau`,
  `la_chaine_n_ouvre_qu_une_fois_par_drapeau`,
  `un_niveau_sans_histoire_n_ouvre_rien`,
  `les_trois_seuls_niveaux_a_acteur_et_attente`,
  `les_series_18_et_19_ont_deux_chiffres`,
  `la_table_des_portraits_suit_0165b5e0`. Le test ignoré `level_journey` monte
  de 3 à 30 et contrôle les sept répliques de chaque file.

## Commandes et résultats

```bash
cargo test --locked -p reborn-app                       # 307 passés, 0 échec
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp/cut/captures \
  cargo test --locked -p reborn-app -- --ignored level_journey   # ok
./dev check                                             # voir la réponse du lot
```

Capture du client réel (écran virtuel `:97`, hors dépôt) :
`REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
menu debug → Progression → *Sauter le tuto*, niveau 7, puis `+1` :

- niveau 8 : « Ellie ! ENFIN te voilà ! Je commençais à me faire du souci ! »
  (Manny à gauche), puis la réplique de droite sans vignette (frame 11) ;
- après six clics, retour au village, HUD niveau 8, marcheurs reposés ;
- niveau 9 : « Peaches ! Faut que je te parle ! » (Manny à droite) — série 15.

Captures : `/tmp/cut/shot9.png`, `/tmp/cut/line1.png`, `/tmp/cut/line6.png`,
`/tmp/cut/lvl9.png` (hors dépôt).

## Limites

- Les vignettes des portraits 3, 5, 6 et 7 manquent dans `26_003` du cache :
  cadre seul (UNKNOWNS U095).
- Le fond passé à `006f36cc` (302, 303, 305, 306) n'est pas appliqué (U096).
- Branches non réimplémentées faute d'état dans le client : BGTransition,
  LandExpansion, Expansion2, Dino World, HabitatCustomization, QuestStoryDialog
  (U097). Les familles sans appelant dans le dump restent hors périmètre.
- Les drapeaux de récit ne sont pas sauvegardés : une nouvelle session rejoue
  les séries de la chaîne (la table, elle, dépend du niveau atteint).
- Aucune capture de l'original pour ces niveaux : la vérification est interne
  (test + client relancé).
