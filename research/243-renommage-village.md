# 243 — L'événement de renommage du village (lot `renommage-village`)

Situation : `docs/prompts/relais-renommage-village.md`, branche
`agent/renommage-village`. Le **champ du profil** est établi et implémenté
(`VillageName`, `crates/reborn-core/src/progression.rs`, 2 tests) ; **l'écran**
reste non affichable faute de fiche de panneau dans le cache local.

## Établi (preuves dans `~/tmp/reborn-exports/all.txt`, hors dépôt)

| Élément | Source | Confiance |
|---|---|---|
| Le nom du village est le champ JSON **`_villagename`** de la sauvegarde | écrit l. 284293/284317/284327, relu l. 703890 (`Json::Value::get`) | haute |
| Écriture JSON : `FUN_00530f40 @ 0x530f40` lit le profil `*(UI+0x4d0)+0x328` → champ `+0x1f0` (`std::string` : données `+0x200`, taille `+0x1f8`) ; si vide, écrit le libellé localisé **`MessageHUD_Name`** composé par `FUN_0072ea74(cap, FUN_00641c3c(), "MessageHUD_Name", 0, "")` | all.txt l. 284285-284335 | haute |
| Accès au profil : `FUN_006ecde0(UI+0x4d0)` = `*(UI+0x4d0)+0x328` (seulement 2 appelants : `0x004fdb50`, `0x00530f40`) | `cases.py --addr 0x006ecde0` | haute |
| **Affichage HUD** : `FUN_0049b4d0` lit `*(profil+0x328)+0x1f0/+0x1f8/+0x200` et retombe sur `MessageHUD_Name` | all.txt l. 233132-233195 | haute |
| **Écran = panneau `0x33`** (51) : `FUN_004cc6d0 @ 0x4cc6d0` ouvre le panneau (`FUN_00497640(UI, 0x33, 0, 1)`, son `sfx_ui_select`), `FUN_004cc7f0` le ferme (`FUN_004bcc38(UI, 0x33, 0)`, `sfx_ui_close`, `HideKeyboard`) | all.txt l. 253356-253413 | haute |
| **Condition d'ouverture** (`FUN_004cc6d0`) : `UI+0xa28 == 0` ; si `UI+0x3b8 != 0` et `FUN_006f7e3c(obj,0,3,2)` faux → `sfx_ui_denied` et sortie ; puis `FUN_006430a0()` avec `*(+0x8c0) == 0`, **`FUN_00642ca4()` renvoie une chaîne vide** (= aucun nom de village enregistré), et `*(DAT_019ac2d8+0x480) == 0 || FUN_00856934()`. Appelée depuis le répartiteur d'UI `FUN_005e0850` | all.txt l. 253356-253395 | haute |
| **Saisie** : `FUN_004cac78` (appelée 6×, dont `case 0xe` de `FUN_005e0850` et `FUN_005540c4`) remplit un `std::string` global puis `acp_utils::modules::VirtualKeyboard::ShowKeyboard(texte, LAB_00744b98, {1|2,0,0}, max)` → **clavier logiciel Android**, pas de champ interne | all.txt l. 252563-252590 | haute |
| **Validation** : `FUN_004cc870 @ 0x4cc870` compare (`memcmp`) la saisie au libellé **`MessageHUD_Name`** ; si égale → saisie remise à vide ; puis `FUN_0046325c(*(profil+0x328)+0x1f0, saisie)` écrit le profil, `FUN_006fada8(0x14)`, `FUN_004caf04`, `FUN_004bcc38(UI,0x33,0)`, drapeau `FUN_00641ec0()+0xbd = 1`, `FUN_00497640(UI,0x25,0,1)`, `sfx_ui_confirm`, `HideKeyboard` | all.txt l. 253418-253620 | haute |
| `.LANG` : `MessageHUD_Name` (libellé du nom par défaut), `MessageVillageNaming` = « Name your village! », `TutorialsTutorial_General_Naming` = « It's time to name your new village! », `MessageVillageName_Success_<partenaire>` ×9 | `/var/tmp/reborn-p55.qVWSpREh/lang/*.bin` | haute |

## Le panneau 19_051 (relevé du blob, 10 lignes de mots i16)

| Fiche | Type | x, y | l × h | rôle retenu |
|---|---|---|---|---|
| 0 | 7 | −6, −134 | 110 × 110 | racine |
| 1 | 1 | 788, 61 | 200 × 12 | (décor, `sprite = −1`) |
| 2 | 1 | 491, 191 | 202 × 6 | parent des fiches 7 à 9 |
| 3 | 1 | 78, 212 | 600 × 23 | décor |
| 4 | 1 | 885, 212 | 600 × 25 | décor |
| 5 | 1 | 479, 184 | 202 × 77 | décor |
| 6 | 1 | 485, 268 | 200 × 4 | décor |
| **7** | 7 | **406, 234** | **160 × 62** | **bouton de validation** (`FUN_004cc870`) |
| **8** | 7 | **233, 159** | **494 × 50** | **champ du nom** |
| **9** | 7 | **268, 104** | **434 × 38** | **titre `MessageVillageNaming`** |

**Correction du 31 décembre** : pour les fiches de **type 1**, `[5]` est l'id de
sprite (`name = 24 + 2·(id/100)` puis `id % 100`, cf. `intro.rs::Sprite::load`)
et `[6]` l'image — ce ne sont donc pas largeur/hauteur. Les six fiches de
type 1 sont le **cadre** du panneau et sont désormais peintes :

| Fiche | Sprite | Image | x, y |
|---|---|---|---|
| 1 | 200 → `28_000` | 12 | 788, 61 |
| 2 | 202 → `28_002` | 6 | 491, 191 |
| 3 | 600 → `36_000` | 23 | 78, 212 |
| 4 | 600 → `36_000` | 25 | 885, 212 |
| 5 | 202 → `28_002` | 77 | 479, 184 |
| 6 | 200 → `28_000` | 4 | 485, 268 |

Pour les fiches de **type 7** (les zones de texte), `[5]`/`[6]` sont bien
largeur/hauteur. Les trois zones
de type 7 sont centrées sur x ≈ 480 dans l'espace 960 × 640, ce qui donne
l'empilement titre / champ / bouton. C'est ce que le client peint ; les six
fiches de type 1 restent non attribuées.

## Implémenté

- `crates/reborn-core/src/progression.rs` : type `VillageName` (`stored`,
  `validate(typed, default_label)`, `displayed(default_label)`) — sémantique
  exacte de `FUN_004cc870` + `FUN_00530f40` + `FUN_0049b4d0`.
- `crates/reborn-app/src/loading.rs` : panneau `0x33`.
  `naming_zones` lit `blobs/19_051.bin` et rend les trois rectangles ;
  `naming_input` ouvre le panneau quand **aucun nom n'est enregistré**
  (`VillageName::stored() == None`) et que **la chaîne du tutoriel est vidée** :
  `Habitat::tutorial_over()` n'est vrai qu'après la nurserie, la récompense de
  `Breeding1` et les deux répliques de Sid des pièces puis des glands
  (`GUIDE6_COINS` → `GUIDE6_ACORNS` → 0, `currency_hint_next`) ; le clavier de la machine remplace le clavier logiciel
  Android (`FUN_004cac78` → `VirtualKeyboard::ShowKeyboard`) : saisie par
  `get_char_pressed`, `Retour arrière` pour effacer, `Entrée` ou clic sur la
  zone du bouton pour valider ; `naming_draw` peint titre, champ (libellé
  `MessageHUD_Name` tant que rien n'est tapé) et bouton `MainOKLabel`.
- `crates/reborn-app/src/loading/hud.rs` : `metrics` passe de privé à
  `pub(in crate::loading)` pour que le panneau compose sa police ;
  `exit_award_blocked(stage, naming_open)` retient l'XP de sortie de tutoriel
  (`004aca24` lit le panneau du sommet, `UI+0x240`) tant que le panneau `0x33`
  n'est pas refermé (garde de principe : avec le déclencheur corrigé, le
  panneau arrive après la sortie de tutoriel). **Retour du propriétaire** : le
  renommage ne vient ni à la file vidée ni à la montée au niveau 2 mais **après
  la nurserie et après les répliques de Sid qui montrent les pièces puis les
  glands** — d'où le déclencheur `Habitat::tutorial_over()` ci-dessus.

Tests : `le_nom_du_village_egal_au_libelle_par_defaut_n_est_pas_conserve`,
`le_nom_du_village_saisi_est_conserve` (cœur),
`naming_zones_read_the_three_text_rows_of_panel_19_051`,
`naming_zones_refuse_a_panel_without_the_three_text_rows`,
`the_default_name_is_shown_until_the_player_types_one` (app).

Essai sur écran virtuel (hors dépôt) : le panneau s'affiche avec
« Donne un nom à ton village ! » (fr) et « L'Âge de Glace », la frappe
remplace le champ par « Sid-Tropolis », `Entrée` referme le panneau.

## Ouvert (⇒ UNKNOWNS)

1. **Fiches 1 à 6 de `19_051`** : six lignes de type 1 sans sprite, non
   attribuées (décor ou fonds de champ). Le client ne les peint pas.
2. **Nom affiché dans le HUD** : `FUN_0049b4d0` relit le nom et retombe sur
   `MessageHUD_Name`, mais la position du libellé dans la barre n'est pas
   établie ⇒ le HUD ne montre pas encore le nom saisi.
3. **`_villagename` non persisté** : le client n'écrit aucune sauvegarde ; le
   nom vit en mémoire (`VillageName`).
4. **`MessageVillageNaming` citée par aucun code** : absente de toutes les
   fonctions du dump **et** de tous les tableaux `21_0xx` du cache. C'est son
   rôle de titre (toponyme `MessageVillage…Naming`) qui l'a fait retenir ;
   `TutorialsTutorial_General_Naming` (« It's time to name your new village! »)
   reste le seul texte d'étape de tutoriel voisin.
5. **Longueur maximale de la saisie** : `FUN_004cac78` la passe au clavier
   (`in_w6`), valeur non lue ⇒ aucune limite n'est imposée côté client.
6. **`MessageVillageName_Success_<partenaire>`** (×9) : rôle (nom promotionnel ?)
   non déterminé.
7. **Étape `General_Naming`** : texte présent, jamais cité par le code ; le
   lien avec le panneau `0x33` reste à confirmer sur un premier lancement réel.

## Prochaine étape

Le HUD : trouver le site de `FUN_0049b4d0` qui écrit le nom (`profil + 0x1f0`)
puis peindre `VillageName::displayed(MessageHUD_Name)` à cet endroit.
Ensuite, l'écriture de `_villagename` dans une sauvegarde `IceAgeMap`.
