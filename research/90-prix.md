# 90 — Prix du premier achat et bouton d’information

Adresses Ghidra (ELF + 0x100000), profil de [89](89-carte.md), sans
promotion ni avantage, première famille, langue française ou anglaise.

## Carte P19

005fb15c–005fb188 compare les deux prix et le pourcentage à 100.
Ils sont égaux dans 21_002 pour la cible. Type 0 en 005fb1d4, donc
pile +118 nul. 005fb8f0–005fb910 met +fc à 1. Avec les indicateurs
de disponibilité de 89, hors régime gratuit et hors catégorie 12,
00601bc4–00601c04 mène à 00601e84. Le type exclut le cas spécial
de +110. La fiche 99 fournit X et Y (00601e90, 006022c0).
006022d4–006022e0 lit offre+54, soit le prix primaire +34 de 21_002
([24](24-economy.md)). 0060231c saute à 00602458. 0049ab9c ne fait
aucune réduction pour modèle+50 nul, initialisé par 00665270. La cible
ne passe pas non plus par 0049ac34 (00602494) ni par les types 3 ou 4.

Prix non nul, 00602534–00602550 et 006027dc mènent à 00602964.
Offre+6c nul, 00602d90 charge le format en 0165fbc6 (icône 22 suivie
du montant). 00602dc4 appelle 00730534 sans signe positif. 00603018
compose la chaîne, 00603d8c et 00603e50–00603e90 appellent 005e01f8.
Centre = ancre 33 de [89](89-carte.md) + position 99 − position 93,
moins trois en X (005fb8e4–005fb8fc). Police 0x520, palette zéro,
alignement 3, échelle 1 et ombre noire décalée de 1 à 85/255.

## Prix du compagnon

Sur le chemin de [88](88-p6.md), 005bea58–005bea80 applique les
calculs du cœur pour le deuxième occupant. 005beab0–005beafc utilise
01660a3e, espace puis icône 182 puis montant. Le 4 est le type du
paramètre entier du formateur, pas une archive. 005c81e4–005c8280
utilise le centre de la fiche 13 sans correction de langue en FR/EN,
police 0x51a, palette zéro, alignement 3, échelle 1, ombre via 00543028.

## Mesure et dessin

00730534 utilise la clé en 019b4ce0, initialisée en 003d8a30 depuis
01674e9c, pour 1000 à 9999 inclus. Pour 10000 et plus, 019b4cf8
est initialisée en 003d8a80. Les clés ont bien l’orthographe
MainNumberSeperator1000 et MainNumberSeperator10000. 003d8b00 et
003d8b34 construisent les marqueurs SPACE et NONE. Une traduction
vide est valide. Les groupes sont pris par trois depuis la fin.

0079207c et 00791230 lisent la frame entre crochets dans /24 entrée 0
(0165c6d1). Avance = valeur absolue de X du premier module (0078b8a0)
plus largeur de frame plus espacement, facteur 1 et espacement nul
(0078eb28). Les deux icônes ont un seul module. En FR/EN l’icône est
dessinée à la ligne de base sans décalage linguistique. 00791230
soustrait la demi-largeur entière du tout.

## Information

005b969c–005b96ac appelle 00608cb8 pour le slot 3 non étendu.
Le cas 3 avec dernier paramètre nul sélectionne 35 et 36. État +fa8
nul, fiche 36 active, cadre 76 de /28 entrée 0 (0165c6cd, 00609100).
X de 36 plus trois fois le facteur global, Y de 36 plus UI+848.
Le clip est 145. 004db9fc initialise +1140 à −1.
L’appui 00646124 → 004db41c → 004db4c0 vérifie Y dans 145 et
inscrit 3 en +1140, ce qui sélectionne 77 en 00609050. Le relâchement
004db668 concerne la liste +f90 et 004db824. Le retournement et le
verso ne sont pas établis ici. Ne pas déclencher l'achat sur cette zone.

## Contrôle

Sur le client Rust, 955 × 522, langues 1 et 0, première carte avec
icône d’information et prix localisé, passage à la pose, affichage
du tarif du compagnon puis arrivée des deux occupants. Les montants
dépendent de FirstFamily, sans lecture des soldes de la version modifiée.
Le profil affiche le bouton au repos uniquement. 006fb244–006fb254
filtre la cible P19/32 du tutoriel. La transmission du clic distinct sur
36 reste à vérifier. Hors filtre, 004db824 choisit une animation du
lecteur +1110, puis 005faecc attend sa fin avant de recopier +fa8 dans
+fc0. Le texte et les valeurs du verso restent à décoder.
