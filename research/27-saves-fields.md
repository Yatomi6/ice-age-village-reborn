# 27 — Champs de sauvegarde observés (S1)

Comparaison en lecture seule de `/tmp/cap{1,2}/data/com.gameloft.android.ANMP.GloftIAHM/`
avec le codec existant de [06](06-xor32.md). Les trois fichiers Map, PlayerVO
et QuestStatuses de `~/iav-save` sont identiques à cap2 et ne constituent donc
pas une troisième observation indépendante. Aucun événement contrôlé entre
captures. Offsets décimaux après décodage, fin exclue, entiers little-endian.
Confiance élevée pour les octets et les différences mesurées. Les découpages
en entiers et les rôles proposés restent des interprétations.

## IceAgeMap

17 680 octets dans chaque capture. Deux mots u32 nuls à 0 et 4, puis quatre
u32 à 8, 12, 16, 20. Ils passent de (16,15,10,8) à (10,1,16,18).
Ces quatre valeurs distinctes sont chacune inférieures à 20, le nombre de
mots de 4 octets dans 24..104. Même motif dans PlayerVO à 239..335.
Indices possibles (confiance faible), contenu des 80 octets et signification
des six mots inconnus. Aucun lien établi avec une monnaie ou des coordonnées.

Les 456 noms et positions coïncident dans l'ordre. Seuls les offsets absolus
1328..1331, 1421 et 1436 changent après l'en-tête. Les sept derniers octets
sont nuls. Impossible de séparer terminaison et alignement sur ces deux cartes.

| État relatif après x,y | cap1 → cap2 | Interprétation |
|---|---|---|
| 0..2 | 449 fois −1, cinq `land_lock` (deux 1, trois 0), mur 1, paresseux 3 → 2 | lecture i16, −1 sentinelle possible, rôle inconnu |
| 2..4 | 3 sur `ani_sloth`, 0 ailleurs | mot u16, rôle inconnu |
| 4..7 | 7, 0, 0 partout | trois octets constants, frontières inconnues |
| 7..15 | `fun_stonedrawingwall` 1798222320422 → 1798222783204, `ani_sloth` 1798222335747 stable, 454 zéros | u64 Unix ms probable, confiance moyenne, événement inconnu |
| 15..18 | premier octet 0 → 1 sur le paresseux uniquement, deux suivants toujours nuls | indicateur possible, confiance faible |

Le premier mot et l'octet 15 du paresseux évoluent ensemble sans changement
du temps. Un lien avec la famille ou la collecte demanderait une action isolée.
Aucun des 456 états n'est entièrement nul.

## IceAgePlayerVO

1 176 octets. Les offsets après le nom sont propres aux longueurs observées.
La vue détaillée doit refuser les variantes non reconnues pour éviter un décalage.

| Offset | Constat sur cap1 → cap2 |
|---|---|
| 0..20 | cinq u32, 38, 2, 6, 3727 → 4038, 20 |
| 20..37 | 0 et 1 en u32, octet nul puis deux u32 valant 30, découpage incertain |
| 37..69 | longueur u16 puis type de six octets, 16 octets inconnus (mots 0, −1, 0, 0), longueur u16 à 61 puis nom de six octets |
| 86, 170, 230, 387, 556, 564, 572 | candidats u64 Unix ms stables, 170 = 230 et 556 = 564 = 572 |
| 239..335 | quatre u32 (0,3,9,1) → (18,9,5,12), puis 80 octets opaques |
| 375..383 | 1798222340759 → 1798222789035, soit +448 276 ms |
| 486, 533, 542, 1100 | chaînes préfixées u16 de 10, 7, 7, 9 octets (date apparente, deux codes, identifiant d'animal) |
| 649..657 | les deux mots de 12..20 se répètent exactement, y compris le delta de +311 |
| 693..737 | dix u32 distincts par capture, tous inférieurs à 60, puis 60 |
| 737..977 | 240 octets variables, fonction inconnue |
| 1085..1089 | u32 107382 → 555660, soit +448 278, durée en ms plausible |

Les deux deltas temporels diffèrent de 2 ms (confiance moyenne pour l'unité,
faible pour le rôle). Le temps à 375 suit celui du mur de 5 831 ms dans cap2.
Le mot 38 n'est pas une longueur prouvée, le préfixe du type commence à 37.
Niveau à 4 et glands à 16 restent des hypothèses de [11](11-save-format.md).
Le compteur à 8 reste inconnu. L'étiquette historique `xp` à 12 est douteuse
au vu des seuils de [17](17-economy-levels-quests.md) si le niveau vaut 2.
Un solde est possible, sans preuve suffisante. Ne pas synchroniser automatiquement
649..657 lors d'une édition, car une copie historique est aussi possible.

Plages sans interprétation supplémentaire (y compris les octets fixes) :
69..86, 94..170, 178..230, 238..239, 335..375, 383..387, 395..486,
498..533, 551..556, 580..649, 657..693, 977..1085, 1089..1100 et 1111..1176.

## Autres fichiers

Sur 31 fichiers IceAge* par capture, seuls Map, PlayerVO, DTData, GLOT et
GLOTErr diffèrent sur disque. Les deux derniers restent opaques.
Inventory, AnimalLevels, Resource et UnlockItems sont vides.
Pour les autres, voir [inventaire](21-savestates-and-breeding.md).

DTData (56 octets) présente deux octets nuls, six lectures u64 aux offsets
2, 10, 18, 26, 34, 42 puis six octets nuls. Les deux premières augmentent
de 46 874 chacune, les quatre autres restent fixes. La première moins la
deuxième vaut toujours la troisième − 817. Temps et durée en ms plausibles
(confiance moyenne), origine et rôle des autres champs inconnus.
DailyBonus (64 octets identiques) contient à 4, 14, 24 et 34 les u32
500, 590, 690 et 790. La périodicité seule ne confirme ni la taille d'une
entrée ni l'unité. Autres octets inconnus.

NewAchievements contient 37 entrées qui occupent exactement 464 octets
avec le compteur. Pour Collections, les 32 entrées et l'en-tête s'arrêtent
à 927 sur 936 octets. Les neuf derniers octets sont nuls dans les deux
captures. Le sérialiseur de [collections](14-collections.md) reconstruit
uniquement les 927 octets structurés. Le test conserve explicitement la
fin du fichier, dont le rôle reste inconnu.

## Lecture dans reborn-formats

`SaveFile::header_words` et `header_block` lisent l'en-tête. `SaveObject::state`
regroupe les 18 octets sans les modifier. `player_fields` vérifie la taille,
le type et les longueurs de chaînes observées avant de lire les offsets fixes.
`dt_words` lit les six valeurs candidates. Ces vues ne changent ni les
sérialiseurs ni les champs historiques de `PlayerProfile`.
