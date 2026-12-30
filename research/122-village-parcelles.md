# 122 — Indices du sol et parcelles

Complément à [119](119-village-zones.md) et [26](26-village-rules.md).
Lecture statique ARM64, sans capture.

## Ce que dessine le sol

Le constructeur global (dump ligne 113244) appelle 00661f74 pour 019afad0.
C'est un vecteur construit en mémoire. Les dix insertions donnent, dans
l'ordre des indices 0 à 9, les frames 5 à 9 puis 0 à 4. En 0066338c
l'indice est un entier signé de quatre octets de la ligne du terrain +8.
Le vecteur de bits +20 n'intervient pas.

0065a9c8 lit tile.data. En 0065ac5c, 0065b094 crée 14 × 14 zéros
si le vecteur est vide. 007399a0 et 00739740 découpent sur LF.
Le test de taille exige 0x2b8 / 24 = 29 lignes. La ligne 14
(indice de base zéro) est retirée. Les 14 premières lignes découpées
sur espace sont mises bout à bout puis lues par atoi en ordre ligne-colonne.
Les 14 suivantes alimentent les bits. Le client ne traite que les entiers
du sol et refuse les indices hors table et les données numériques incomplètes.

Le cache de prévisualisation et assets/tile.data de l'APK local contiennent
506 octets, deux blocs de 11 × 11. Le test échoue donc avant la conversion.
00662544 écrit zéro dans chaque case des 14 lignes et 006625bc traite
les bits. Même résultat pour le sol créé à vide par 00662934 → 0065b094.
Le dump ne montre pas d'appel direct à 0065a9b4, qui enchaîne les lecteurs.
Ces chemins donnent tous deux la frame 5 sur ce profil.

00662680 transmet la frame, la position projetée et une échelle commune.
Le désassemblage de 0078bf54 (offset ELF 0x68bf54) fixe w4 à 255
et w5 à zéro avant 0078bf88. Aucun choix de teinte ou d'alpha par état
dans ces appels. Cela ne couvre pas une autre couche.

## Objets et interaction

004bba68 construit séparément les objets des deux parcelles ouvertes de
start.data. 006e8494 compte les objets avec +2ab non nul et +e4 égal à 1.
Le filtre de sélection (dump lignes 301243–301246) exclut cet état dans
la branche étudiée. 0073bdf4 évite de poser le masque ordinaire si +2ab
est actif. 0073c2bc traite spécialement la position de land_lock sous
condition de présence de +128 et activation de +2a6, sans lire +e4.
Le nom est absent des octets de 21_001 du cache examiné.

U003 reste ouvert. Aucune écriture des indices du sol depuis +e4 établie,
aucun visuel démontré pour une case sans objet par rapport à un verrou.
Pour poursuivre, identifier le dessin virtuel de l'objet créé par 0073b144
et les écritures de +110 et +128. Un test de deux indices distincts
ne prouve aucune différence de luminosité entre états.

## Vérification de la table virtuelle

0073b144 installe 01935ae8. Les relocalisations ELF relatives
(base Ghidra +100000 hexadécimal) résolvent +50 en 0073b7a4,
+60 en 0073be30 et +80 en 0073c2bc. Le premier efface +130,
consulte 0073b94c, puis, si la ressource est disponible, installe
le lecteur +110 et règle son animation via 00666220 et 00856794.
Le désassemblage de +60 apporte une lecture absente du dump décompilé
de cette fonction. En 0073c0e0–0073c118, pour (99,0), plusieurs tests
dont +e4 nul conditionnent des écritures UI (+1e08, +11f6c à +11f78,
+470). Cette branche revient sans passer de frame au lecteur.
Elle ne justifie donc pas de colorer la parcelle.
