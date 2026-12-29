# 92 — Deux circuits pour les personnages du village

## Villager

Complément de [90](90-marche.md). Dans classes2.dex, GL2JNILib,
IsDataDownloadFinished teste une préférence DataDownloadFinished
non vide. GameInstaller et DataDownloaderService l’écrivent. La lecture
des fichiers extraits ne prouve donc pas le résultat du test JNI.
Dans 21_000, les réglages 199, 761 et 192 valent respectivement 0, 30
et 60000. 004bbee8 écrit zéro en +e4 pour les deux premiers objets
+2ab de start.data. À cet instant ils ne satisfont pas 006e8494.

La ressource locale 46_007 extraite mesure 103 octets. Le lecteur
parse_bsprite_header sur les métadonnées importées ne trouve qu’un
module, une frame et une animation. Les indices 3 et 12 demandés pour
la direction 1 de 006e872c par 0071b45c sont hors limites. Vérifier la
résolution effective du groupe /46 par le chargeur avant de conclure
qu’une ressource manque dans toutes les installations.

## QuestNPC

006cc45c construit via 0071e1f8 trois personnages, ou douze si
g_preferSDFolder est actif. 005328a4 appelle le slot +110, variante 0
pour les trois premiers. Les nombres viennent des en-têtes du cache.

| Acteur +340 | Entrée /46 | Animations | Départ de recherche 006cc798 |
| --- | --- | --- | --- |
| 0 | 5 | 27 | (10, 7) |
| 1 | 3 | 9 | (4, 13) |
| 2 | 4 | 18 | (7, 9) |

Le constructeur met +354 à zéro. Les cas 0 et 1 de 005328a4 rejoignent
00532b50 qui le passe à un, même sans quête. Le cas 2 sort directement.
006cc45c masque les objets et désactive +310. Le parcours des quêtes
peut aussi activer +354 via la correspondance définition +104 et
acteur +340. 006cc798 actualise la quête par 0071eae8 puis ignore les
acteurs déjà actifs et ceux avec +344 égal à −1 et +354 nul.

0065d37c cherche une case avec le masque 0x801. Les coordonnées du
tableau sont des origines de recherche. Seul le résultat est converti
par 0065bfd0 et 0065c000 pour 006cd254. Après l’appel de 006cc708,
006cc45c remet +310 à zéro pour les deux premiers. Autres appels de
006cc798 en 0050006c et 005016a8 après activation des acteurs 6 et 7.
006c57b8 exige UI+abe et UI+ac0 nuls, appelle 006c9af0 puis 006c7e48
avec −1 et saute à 006cc798 en 006c580c. Il reste à établir
le chemin pris au démarrage et le masque réel au moment de la recherche.
0071b45c associe aux directions 1 à 4 les décalages de marche 3, 0,
1, 2 et d’arrêt 8, 5, 6, 7, plus neuf fois la variante.

## Suite de la file Habitat

004a9a58 et 004d1930 appellent 004e7784 avec le niveau en +280 du
profil UI+4c0. 006c9ea4 passe −1. En 004e77c0, le cas 2 récupère les
acteurs 0 et 1 par 006c5240. Seul le premier est repositionné en (8, 7)
par 0073cdfc. Les directions 3 et 2 passent par 0071ed54. Une attente
de 1000 ms précède le test de 004e7874 et la séquence [84](84-suite-dialogue.md).
La fin de la file locale Animal ne prouve ni le changement de niveau
ni l’activation de cette séquence.
