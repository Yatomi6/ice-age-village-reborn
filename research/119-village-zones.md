# 119 — Sol et état des parcelles

Analyse statique ARM64 du 30 décembre. Les adresses désignent les fonctions
du dump local. La présence d'un objet nommé `land_lock` ne suffit pas à
identifier une zone verrouillée.

## Dessin du sol

Dans `0052adb0`, hors cas 3 et 4, lorsque l'octet UI+11fe8 vaut zéro,
l'appel direct va à `0066338c`. Cette fonction parcourt 14 lignes et la
longueur effective de chacune. L'entier lu dans le tableau du terrain
(objet renvoyé par `006443cc`, champ +8) indexe la table `019afad0`.
Le résultat est la frame passée à `00662680`. Cette dernière projette
la position et appelle `0078bf54` si la ressource est disponible.

Dans le dump, aucune référence d'appel direct à `006630e0` trouvée.
Sa boucle limite les indices de terrain et transmet directement l'entier
de la ligne. Aucun des deux parcours examinés ne consulte les mots de
collision, ni pour supprimer une tuile ni pour choisir une teinte.
Cette observation ne couvre pas les appels virtuels des objets.

## Deux états pour un même modèle

Dans `004c6014`, les deux listes produisent un objet au même emplacement
que le rectangle traité. Relevé des écritures explicites, lignes
251133–251188 du dump local.

| Liste | Traitement de 0x400 sur 7 × 7 | +e4 avant insertion | Écriture après appel virtuel +50 |
|---|---|---|---|
| 00832a04 | effacé (0065cf68) | 0 | 1 |
| 00832a34 | posé (0065ced4) | 0 | aucune dans la boucle |

Les deux branches écrivent 1 à +2ab et passent par `00497fc8`.
`004bba68` fait aussi passer +e4 de 0 à 1 pour les parcelles ouvertes
du fichier initial (lignes 245535–245573). Voir [97](97-pose-habitat.md).
Le champ +e4 est donc un indice d'état. L'assimiler à un numéro de frame
exigerait une lecture démontrée dans le dessin. Le masque renvoyé par
`0073b570` pour le type 0x5d est une valeur de collision.

## Limites

`0065d268` teste le rectangle contre les dimensions +90/+94. Dans
`004c801c`, ce contrôle conditionne la recherche de l'objet (99, 0)
aux coordonnées demandées. Le dessin du sol ci-dessus ne fait pas ce
test. Un objet hors grille peut être visible, comme l'eau décrite dans
[V3](../docs/evidence/V3-ocean.md). Les bornes UI+8c4/+8c8 limitent le
pincement dans `0052ef18` ([107](107-v1-taille.md)).

Dans le client, la boucle du sol de `loading/village.rs` utilise
`SNOW_FRAME` pour toutes les positions. Aucun lien établi entre cette
uniformité et l'absence de distinction signalée. U003 reste ouvert
pour la lecture de l'état au dessin, la frame, les bordures éventuelles
et le traitement visuel à la limite du terrain.
