# B4 — sélection des objets autour de P19

Correction des conclusions de [143](143-b4-fond-zoom.md) et
[140](140-b4-fond-image.md). Dans le dump de 00551f60, lignes
301062–301122, confirmé par le désassemblage ARM64 de libiceage.so
(adresses Ghidra = ELF + 0x100000), les comparaisons sont inclusives.
0055203c, 64, 88, ac et d0 sautent **si égalité** à 005520f8, appel
virtuel +0x60. 005520f4 saute **si différent** à 00552158, maillon
suivant. Avec UI+1204f actif, seuls le nom exact panorama et les préfixes
ld_fish, ld_ice, dino_tree, rocks et river passent. Un nom vide échoue.
Le premier parcours +0x68 reste actif. 0052adb0 saute bien le terrain
et 0052ba68 puis rejoint 0052bde0 → 00551f60 après le pavage 0052b70c.

004c6dec–004c6e1b crée panorama indépendamment de start.data, puis
00497fc8 l'insère avec priorité 8. Pour le modèle (99,1), 0073be58–7c
teste aussi le panneau 54. Sur le chemin spécial, 0073bf4c–0073c04c
distingue monde dino, drapeau global et boutique. En monde glace,
UI+1204f actif, le drapeau lu à 0073bfbc sélectionne 0052c620 si non
nul ou 0052bf0c sinon. L'ouverture de P19 seule ne prouve pas sa valeur.

0052c620 charge /58 entrée 7 par 006e1f58 et dessine la frame 0, la 13
sous condition et neuf exemplaires de la 8. Le cache fourni ne contient
pour cette entrée que 103 octets et une unique frame 0 de 1 × 1.
0052bf0c charge /58 entrée 1, frames 0 et 67 et animation 2 (cascade).
Les nuages de /58 entrée 3 sont chargés notamment par 00543c80
(frames 12 à 14, appel 0056abc0 pour indices 37 à 45) et 00713044
(animations 2 à 4). Aucun de ces appels ne prouve un nuage de P19.
La bordure du bas est déjà fournie par les fiches 2 et 231 de P19
([92](92-boutique.md)), indépendamment de la berge du village.

Le modèle est enregistré par 004bd380–004bd427 via 0068455c avec
type 99 et sous-type 1. Il n'est pas nécessaire de le retrouver dans
21_001. La relocation ELF 01883cd8 désigne g_preferSDFolder
([90](90-marche.md)), activé si IsDataDownloadFinished réussit.
L'APK de base seul ne permet donc pas de conclure que la capture Waydroid
utilise la même planche. Il manque le contrôle de cette garde sur la
version de référence et, si elle est active, la planche /58 téléchargée.

Recherche sur les 275 PNG du cache, distance maximale par canal ≤ 5
aux deux couleurs opaques du ciel mesurées à y=0 et 250. Aucun atlas ne
porte de grande plage aux deux tons (36_000 donne 4 838 pixels au premier
et zéro au deuxième). Ce test ne couvre pas un dégradé interpolé ni une
composition alpha. Les formes des modules 25–27 de 58_003 comparées au
nuage de 150 × 84 pixels diffèrent, notamment les petits nuages détachés.
