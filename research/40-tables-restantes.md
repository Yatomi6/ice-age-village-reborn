# 40 — Tables `21_006`–`21_028` sans parseur

Les schémas ci-dessous ont été étudiés dans le cache local en lecture seule et
dans une copie privée du projet Ghidra (`/home/yatomi/tmp/ghidra_proj_e4`),
ouverte avec `analyzeHeadless -readOnly -noanalysis`. La base d'image vérifiée
est `0x100000`. Aucun octet des tables originales n'est inclus ici ; les
parseurs exposent des champs bruts lorsque leur sémantique n'est pas établie.

## Schémas décodés

| Table | Schéma exposé | Provenance et confiance |
|---|---|---|
| `21_006` | `u32 count`, puis `u32[5]` par entrée, sans terminateur observé. Les champs restent opaques. | Structure déduite de la taille/layout de la table décodée ; aucun lecteur dédié retrouvé dans le binaire. Confiance moyenne pour le découpage, basse pour le rôle. |
| `21_007`, `21_008` | Aucun enregistrement : en-tête `u32 count = 0` et quatre octets réservés nuls. | Tables décodées de 8 octets chacune ; aucun lecteur natif retrouvé. Confiance moyenne pour le stub vide, aucune sémantique. |
| `21_020` | Une entrée observée : `u32 count`, `str name`, 16 octets opaques. | Structure partielle observée dans le cache (40 octets) ; aucun lecteur direct par l'index `0x14` repéré dans les xréfs à `FUN_0049f9fc`. Confiance basse ; les 16 octets ne sont pas subdivisés. |
| `21_026` | `u32 count`; par entrée `u32[2], str, str, u32[2], u32 raw, u32[3]`. Les deux chaînes et valeurs sont conservées sans interprétation de gameplay. | `FUN_0081ab20` (`0x0081ab20`, chargement de l'index `0x1a`) appelle `FUN_008be220` (`0x008be220`) ; structure validée séquentiellement sur les 576 entrées du cache. Confiance haute pour le layout, basse pour la sémantique des valeurs. |
| `21_028` | `u32 count`; par entrée `str name, u16[12]`, puis 4 octets terminaux nuls dans la table observée. | `FUN_007c6480` (`0x007c6480`, index `0x1c`) lit douze `u16`; `FUN_007c0298` (`0x007c0298`) associe le nom à un index `LT`. Layout confirmé par la taille et le lecteur ; sémantique des douze champs inconnue. Confiance haute pour le layout, basse pour les champs. |

Pour `21_026`, les deux lecteurs 4 octets du code natif ne permettent pas de
confirmer si le champ brut situé après les deux premiers groupes numériques
représente un flottant ou un entier. `HelpTableRecord::value_bits` le conserve
donc en `u32`, sans conversion.

## Tables explicitement non décodées

- **`21_021`** : l'en-tête donne le nombre d'entrées, mais ni leurs limites ni
  leurs champs n'ont pu être établis. Le binaire n'a pas de xréférence directe
  à l'index `0x15` parmi les appels inspectés à `FUN_0049f9fc`; le parseur
  conserve seulement le compteur et le payload brut. Les chaînes de crédits
  ne sont pas exportées.
- **`21_027`** : même limite : compteur et payload sont conservés, mais aucune
  frontière d'enregistrement n'est prouvée. Aucun lecteur direct de l'index
  `0x1b` n'a été retrouvé dans le graphe d'appels inspecté.
- **`21_020`** reste partiel : l'unique chaîne et la longueur du payload sont
  exposées, mais les champs numériques/flags du payload ne sont pas décodés,
  faute de lecteur natif associé.
- **`21_006`** expose ses cinq mots bruts sans leur attribuer de noms
  sémantiques : aucun usage vérifiable ne permet de les interpréter.

Une recherche antérieure attribuait `FUN_007c6480` à `21_027`. Le décompilage
montre qu'il demande l'index `0x1c`, correspondant à `21_028` (numérotation
directe `21_NNN` → index `NNN`). Il ne fournit donc pas le schéma de `21_027`.
Les douze `u16` de `21_028` sont tous conservés ; leur signification demeure
inconnue.

## API et tests

Les parseurs sont exposés dans `reborn_formats::tables_extra`. Ils ne
contiennent aucune valeur de gameplay codée en dur : les inconnues restent des
tableaux d'entiers ou d'octets issus des données chargées à l'exécution.
Les tests synthétiques couvrent les champs, les tables vides, les payloads
opaques et les rejets de troncature. Aucun test ne lit le cache utilisateur.
