# 243 — L'événement de renommage du village (lot `renommage-village`)

Situation : `docs/prompts/relais-renommage-village.md`, branche `agent/renommage-village`,
aucun commit d'avance (`git log main..HEAD` vide). Lot **non implémenté** :
les sources du **déclencheur** et de **l'écran de saisie** ne sont pas encore
établies. Ce fichier consigne ce qui est prouvé, pour la reprise.

## Établi (preuves)

| Élément | Source | Confiance |
|---|---|---|
| Le nom du village est le champ JSON de sauvegarde `_villagename` | `~/tmp/reborn-exports/all.txt` l. 284293/284317/284327 (écriture) et l. 703890 (lecture, `Json::Value::get`) | haute |
| À l'écriture, le nom est pris dans le profil (`lVar3+0x1f0`/`+0x200`, longueur `+0x1f8`), sinon remplacé par le texte localisé `MessageHUD_Name` (composé via `FUN_0072ea74(cap, FUN_00641c3c(), "MessageHUD_Name", …)`) | all.txt l. 284285-284335 | haute |
| `.LANG` : `MessageVillageNaming` = « Name your village! » | `/var/tmp/reborn-p55.qVWSpREh/lang/*.bin` (strings) | haute |
| `.LANG` : `TutorialsTutorial_General_Naming` = « It's time to name your new village! » → il existe bien une **étape de tutoriel « Naming »** | idem | haute |
| `.LANG` : `MessageHUD_Name` = libellé du HUD pour le nom (utilisé par le fallback de sauvegarde) | all.txt (17 occurrences) | moyenne |
| `.LANG` : `MessageVillageName_Success_<partenaire>` (`BestBuy`, `Dannon`, `Fox`, `MacDonalds`, `Post`, `Saturn`, `Alpenliebe`, `360Buy`, `Bonus`) → textes de félicitations pour un nom de village promotionnel | lang/*.bin | moyenne |
| `.LANG` : `VillageNames_Random_Friend_Name1..111` ; `0x007556f8` génère un nom d'ami aléatoire (pas le nom du village) | all.txt l. 530283 ; `resumes.py --query village` | moyenne |
| `0x007aadbc` (FUN_007aadbc) résout `VILLAGE_NAME` pour composer un texte (formate aussi une date) | `cases.py --addr 0x007aadbc` | haute |
| Aucun code Rust ne gère encore de nom de village : `grep -rn "village_name\|villagename" crates/ --include=*.rs` → **vide** | dépôt | haute |

## Ouvert (non établi ⇒ UNKNOWNS, aucun écran inventé)

1. **Déclencheur exact** : l'étape de tutoriel `General_Naming` est-elle jouée
   après la récompense de fin de tutoriel, sur un seuil de niveau, ou sur la
   première ouverture de la carte ? Adresses candidates non vérifiées :
   `004e7784`, `006f9fc8`, `0050b734`, `004d5bf0` (à trancher par `cases.py --tree`).
2. **Écran de saisie** : panneau `19_0xx` + clavier logiciel Android ? Aucune
   fiche de table ni position n'est encore sourcée. `MessageVillageNaming`
   n'apparaît **dans aucun corps de fonction détecté** du dump (grep vide) ⇒
   elle est probablement chargée par une table `19_0xx` ou via une clé
   dynamique : chercher côté tables du cache, pas côté dump.
3. **Fonction qui écrit** le champ profil `+0x1f0/+0x200/+0x1f8` depuis la
   saisie (le seul écrivain trouvé écrit le **JSON de sauvegarde**, pas le
   profil).
4. **Relecture du nom à l'affichage** : `MessageHUD_Name` est utilisé à 17
   endroits du dump ; il faut isoler celui de la barre du HUD.

## Prochaine étape conseillée

Chercher la fiche `19_0xx` portant `MessageVillageNaming` dans
`/var/tmp/reborn-p55.qVWSpREh/tables/` (grep de la clé dans les tables), puis
`python3 tools/cases.py --dossier` sur la clé pour retrouver le panneau et sa
condition d'ouverture. Ne rien implémenter avant que 1 et 2 soient sourcés.
