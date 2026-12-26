# 43 — Round-trip des tables `21_0xx`

La vérification aller-retour porte sur les tables déchiffrées du cache local
`~/iav-cache/tables`, toujours en lecture seule. Aucun octet, enregistrement,
nom de valeur ou contenu de table réelle n'est exporté dans le dépôt.

## Contrat de sérialisation

Le module `reborn_formats::table_roundtrip` encode les schémas déjà décodés de
`tables.rs` et `tables_extra.rs` dans leur ordre de champs documenté : entiers
little-endian, chaînes `u16 + UTF-8`, flottants réémis depuis leurs bits bruts,
et payloads opaques recopiés sans interprétation. Les tailles qui ne tiennent
pas dans le champ du format et les vecteurs de taille fixe invalides sont
refusés. Le round-trip vérifie aussi les octets terminaux : l'encodeur peut
recopier un suffixe de zéro octet de 0 à 8 octets uniquement si le corps
ré-encodé est identique au préfixe source. Une différence de corps est signalée,
pas normalisée.

Les identifiants connus par ces deux modules couvrent `21_000..009`,
`21_011..016`, `21_019..021`, `21_026..030` (selon le parseur disponible).
Le test cache ne lit que les noms attendus; il ne journalise ni contenu ni
valeurs. Les tests synthétiques n'emploient aucune donnée du jeu.

## Résultats du cache

L'essai du cache présent a confirmé le ré-encodage byte à byte pour 27 tables :
`21_000`, `21_001`, `21_002`, `21_004`–`21_009`, `21_011`–`21_016`,
`21_019`–`21_021`, `21_022`–`21_030`. `21_003` se parse, mais son parseur
supprime les chaînes vides des cases de tâches ; l'encodeur refuse donc de
prétendre à un round-trip exact. Ces résultats décrivent ce cache particulier,
pas toutes les versions éventuelles des tables.

Les tables `21_010`, `21_017` et `21_018` n'ont pas de parseur de table dans
`reborn-formats` selon l'audit Q3 : elles sont respectivement traitées par un
outil Python, `reborn-core` et `reborn-app`. Elles ne font pas partie des
27 validations de cette crate.

Un parseur existant n'implique pas un round-trip exact : certaines structures
omettent des cases de chaîne vides, perdent des octets de chaîne non UTF-8 ou
ne conservent pas le suffixe. Le vérificateur rejette alors le corps reconstruit
qui diffère des octets source. Une réussite confirme l'identité des octets
observés du cache, pas la sémantique de gameplay des champs bruts, ni la
compatibilité avec les variantes non présentes dans le cache.
