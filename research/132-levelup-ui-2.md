# 132 — Titre localisé du panneau 0xb

Correction de [129](129-levelup-ui.md). Confiance élevée. Les adresses Ghidra
sont décalées de 0x100000 dans le fichier ARM64 (voir [104](104-boutique.md)).
Lecture par od de libiceage.so, segment LOAD d'origine zéro. À 0x155ceb4
on lit le nom du paquet 36. L'argument 4 de 006e1844 désigne donc 36_004,
également référencé par les fiches 4 à 7. 0078b830 lit la largeur de frame
(champ 2 du rectangle, octet ou mot selon le format).

005e0850 au label 005eff4c indexe 0165b840 par langue moins un, pas par
panneau. UI+11e84 vient de 004b71c0 (recherche 78). Pour les langues admises
par Hud::load, EN passe par la branche 11 et les quatre mots à l'offset
0x155b840 donnent FR 80, DE 81, IT 83, ES 82. La fiche 4 doit changer avant
le chargement des modules. Les autres langues sont hors du HUD actuel.

Dans ces cinq langues, la branche commune après les cas 10 et 11 part de la
demi-largeur logique DAT_01986960 divisée comme un entier, moins la moitié
entière de la somme des largeurs du titre, de la frame 1 (espace) et des
chiffres actifs. Les chiffres se suivent après le titre et cet espace.
Les y restent ceux de 19_011.

## Autres pistes

005e0850 coupe 8 par +40/14, 11 par +58/e et 16 par +80/e. 004cbf70 reçoit
successivement 10, 15, 12, 19 et 21. Le fond conserve la frame 0 de 19_011.
La planche 9 et le décor 14 sont explicitement rendus visibles (+48 et +70,
champ +14), la planche reçoit 0xb7 hors monde dino. Le bras 565c88 passe
1.0 (ELF 465fc4, appel 465fe0), donc pas de réduction par 0053f500.

006aea64 reçoit le niveau courant. 006b0210 filtre le résultat via 00683f84
et le short +30, garde au plus une entrée de catégorie 0, une de catégorie 1
et deux de catégorie 2, puis trie avec 006b0450. C'est le vecteur +1d58,
limité à quatre, que 005e0850 recopie dans +1d40. Le nombre de cases ne
donne donc pas le nombre de déblocages. La branche de mise en page dépend
aussi de 006430a0()+954 aux niveaux 1 et 2. U038 reste ouvert pour le contenu
effectif au niveau 2, les fiches 47 à 61 et le déplacement éventuel de 25
(hors champ dans la table). Aucune hypothèse de liste vide.

006aea64 compare notamment le champ court +100 (décimal) au niveau avant
insertion (branche 006afb3c). Le fond porte word[28] = 3. Dans 005e0850,
même si +1d58 est vide, le cas où +b08 est nul active les fiches 28 et 29
et les zones 52 et 54 avec décalage d'une demi-distance entre 47 et 49.
Leur absence ne se déduit donc pas de la seule vacuité de la liste.
