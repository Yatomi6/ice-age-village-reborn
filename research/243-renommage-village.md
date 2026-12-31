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

## Implémenté

`crates/reborn-core/src/progression.rs` : type `VillageName`
(`stored`, `validate(typed, default_label)`, `displayed(default_label)`) —
sémantique exacte de `FUN_004cc870` + `FUN_00530f40` + `FUN_0049b4d0`.
Tests : `le_nom_du_village_egal_au_libelle_par_defaut_n_est_pas_conserve`,
`le_nom_du_village_saisi_est_conserve` (vert).

## Ouvert (⇒ UNKNOWNS, aucun écran inventé)

1. **Fiche du panneau `0x33` introuvable** : le cache local ne contient qu'un
   seul panneau, `panels/19_055.bin` (636 octets, aucune chaîne lisible), et
   aucun tableau `19_0xx` complet. Positions, sprites et libellés des widgets
   du panneau 0x33 ne sont donc pas sourçables ⇒ l'écran n'est pas dessiné.
2. **`MessageVillageNaming` n'est référencée nulle part** : absente de toutes
   les fonctions du dump **et** de tous les tableaux `21_0xx` du cache. Seule
   `TutorialsTutorial_General_Naming` atteste l'étape de tutoriel. Le lien
   entre les deux textes reste à établir.
3. **Rôle du tutoriel `General_Naming`** dans le déclenchement : le texte
   existe, mais aucune fonction du dump ne le cite ; l'ouverture vient de la
   condition « pas encore de nom » (`FUN_00642ca4()` vide) et non d'un id de
   tutoriel — à confirmer sur un vrai premier lancement.
4. **Table des tutoriels absente** du cache : les 31 tableaux importés sont
   tous de la famille `21_`, aucun ne cite `Naming` ni `MessageHUD_Name`.
5. **`MessageVillageName_Success_<partenaire>`** : rôle (nom promotionnel ?)
   non déterminé.

## Prochaine étape

Extraire les tableaux `19_0xx` du paquet de l'APK (famille des panneaux) pour
obtenir la fiche du panneau `0x33`, puis implémenter l'affichage (titre +
boutons + clavier logiciel) et le câblage de l'événement dans
`crates/reborn-app/src/loading/hud.rs`.
