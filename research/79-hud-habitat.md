# 79 — Première consigne du village

Portée limitée à la couche P0 du tutoriel Habitat. Analyse du même ARM64
que [78](78-dialogue-p55.md), adresses Ghidra. La séquence privée de
[59](59-captures-animations.md) montre le village puis un rapprochement
avant la consigne. Elle ne donne aucune valeur au moteur.

## Déclenchement et cible

- La référence à 01673334 en 006fafa4 appartient au cas 0 de 006faf54.
  Le sélecteur est **l'ancienne** valeur du champ +64, incrémenté au
  passage. 006f6804 copie la clé TutorialsTutorial_1_Habitat_Tools à
  +80 du gestionnaire UI+3b8 et active +98. Le cas 1 choisit une autre
  clé. La fermeture de P55 ne suffit donc pas à sélectionner ce cas.
- 006f8860 appelle 004db290 sur P0, indice 79, mots 2 et 3. Hors
  transition il lit la position de travail et retranche à Y le produit
  tronqué de 50 (01658690) par le facteur global (01983370 pointe sur
  019860d0). 006f6d24 reçoit une cible objet nulle et la direction 1.
  La table i32 à 01673110 donne alors 52. La ressource est /24, entrée
  4 (0165c6d1, 006f6da8), animation lancée par 0085664c. Voir
  [32](32-rendu-animations.md) pour le pas constructeur et la réflexion.
- 005536bc choisit le mot 26 pour T1 et 10 pour T7. Avec facteur un,
  les bits 1 et 3 soustraient au format courant les marges au bord
  droit et bas du repère 960 × 640 (00553804–00553888). Le bit 0
  multiplie X par la largeur puis divise par 960. Les enfants de 35
  suivent la translation de la fiche 107, voir 0055332c et 00553678.
  Voir [68](68-hud-1to1.md) pour les fiches 52, 58, 79 et 82.

## Bulle

005540c4, branche 00557578 puis 0055a17c–0055a24c. La visibilité
dépend de +98, de recherches de quêtes et de UI+17a3. La branche active
mesure la traduction via 0072ea74 et 0053f6d8 avec la largeur de la
fiche 113 et la police du slot 28d0. Avec +99 nul, la fiche 109 prend
la frame 99 pour moins de deux lignes, 98 sinon. Avec +99 actif elle
prend 93. Les fiches 107, 109 et 110 sont activées. 006fa884 remet
+99 à zéro sur une branche distincte. Ne pas déduire sa valeur de +98.

00578600 teste 113 et la visibilité de 109. 005c4bf0 et 005c4cb0
dessinent la traduction, ombre décalée de (1,1) à 85 puis premier plan
à 255, alignement 3, échelle 1. Le centre vient du T7 selon [63](63-hud-code.md).
Le slot 28d0 est 1_000. Pour les deux libellés, 004c0314 et
004c0630–004c077c sélectionnent 1_005 pour 28f8 en anglais et français
(indice inférieur à 5). Le facteur /28 est décrit en [78](78-dialogue-p55.md).

## Limites U027, U003, U005

Le cas 0 est isolable pour comparaison. La section suivante précise la chaîne d’activation
depuis le retrait de P55 et le mouvement de caméra. Les
états de quêtes et les gardes de réouverture de P0 restent ouverts. Aucun délai déduit
de la vidéo et aucun fond de substitution.

Correction de [68](68-hud-1to1.md) pour le texte 82. En 00599db0,
00792cb4 prend la largeur de la fiche et renvoie le rapport largeur
disponible / largeur mesurée plafonné à 1. Le plafond supplémentaire ne
concerne que l'indice de langue 6. Aucun facteur fixe 0,7 ici. Le cas
58 passe par 00542f48 puis 00792cf8. Les deux appels (00542f48 et
005e0300) ajoutent une ombre noire décalée de (1,1) à un tiers de
l'opacité (0165873c). Le diagnostic se limite au profil latin standard
et à la branche sans variante +99.

0078eb3c et 0078ebc8 initialisent +27c à l'opposé du premier marqueur
Y de la frame 0, +288 à la différence des deux premiers Y. Pour une
ligne, 0079207c copie +288 vers +270. Dans 00791230, alignement 3,
le décalage vertical est la troncature du premier terme mis à l'échelle
moins celle de la demi-hauteur entière mise à l'échelle. 00792cf8
applique la même réduction selon la largeur que 00792cb4.

## Correction de la fin de file P55

La fin des six répliques de [78](78-dialogue-p55.md) ne vide pas la
file globale. Dans la **même branche** de 00504e98, après la sixième
réplique, trois autres nœuds sont ajoutés par 006f39f4.

1. 006f3c24 crée une attente de 1000. 006f6280 et 006f62c8 placent
   sa durée dans UI+11f10. 004ac69c et la suite soustraient le delta
   UI+cc0, bornent à zéro et marquent la fin par 006f3618.
2. 006f3e5c, constructeur 006f45e4, table virtuelle 01932a80.
   Les flottants en 01658680/84/88 donnent (-56,147) et 2,2, borné
   par UI+8c4/8c8 (0,7 et 2,5 en 00487dc0/8, plafond 1,7 sur la
   branche basse résolution de 004a5bb0). 006f46c4 lance 00869888
   et 00869948 avec les options nulles et pose UI+aa3. 008699fc
   interpole sur 1000 ms pour chacun (f64 0165b9d0 et 0167da40).
   007367f0 renvoie les deux composantes dans s0 et s1. Au seuil,
   le moteur enlève les drapeaux et conserve le dernier échantillon.
   Puis 006f4244 appelle le slot +18, soit 006f47b8, qui exécute
   le callback **004975f8**. Celui-ci demande P0 si UI+17a0 est nul
   puis appelle 006f690c. Chemin distinct du test Breeding1 de [78](78-dialogue-p55.md).
3. 006f3c24 ajoute une attente de 1500 **après** le callback.
   Elle ne retarde pas le démarrage du tutoriel.

004c5148 construit UI+3b8. Quand +a33 est actif, son slot +10
(006f8930) reçoit 1. La première entrée de 01673130 mène à 006f8968
puis 006f9fc8. Le premier objet de la file (006fae30) a la vtable
01932e70 et le compteur +64 nul. Si l'octet pointé par 00642ca4 est
nul, 006f690c initialise l'indice à -1 puis 006f6aac sélectionne 0.
006f8648 teste +11 et le slot +40 (006f86a0 renvoie 1), puis lance
006faeb0 et 006f85b0. Le pointeur 01985cf8 mène à 006f73c4 puis
004973d8, 006f7114 et au slot +28, donc 006faf54 cas 0. En 006fb1b0,
l'étape 1 autorise P0/79 si UI+a27 est nul. Ce filtre ne suffit pas
pour reconstituer le tiroir.

## Banc de projection du fichier initial

- 003c9e58 initialise le zoom à 1. 004c51dc–004c51f4 fixe le centre
  (-56,147) via 008699d4. 00487d7c–00487dac fixe l'ancre à la moitié
  des dimensions logiques. 00869bcc projette le point relatif au
  centre, multiplié par le zoom, puis ajoute l'ancre.
- La projection des cases vient de [26](26-village-rules.md), 007152ac
  et 0052f40c. Profil standard seulement, en dessous de 2048 logiques.
  Les modèles et animations viennent de [10](10-ghidra-element-tables.md).
  0073beac–0073c094 applique le zoom multiplié par UI+11e50.
  004c78b8 et 004c7aa8 écrivent 0,5 dans ce champ, 0052f40c écrit 1.
  L'exécution du profil 0,5 reste à confirmer. 006e21f8 et 00795324,
  profil 01986044 égal à 1, donnent 1,33 pour /50 entrée 0, /58
  entrée 0, /66 entrée 1, 2 pour /58 entrée 6. /46 entrée 2 sort
  sans modifier le facteur initial 1.
- Le diagnostic isole explicitement start.data, le profil 0,5 et les
  animations de base. Il conserve l'ordre du fichier. Aucun ajout pour
  les acteurs ou les variantes. Sélection des fichiers
  start_update, conversion des coordonnées du fichier, ordre des
  couches et état des gardes au lancement encore ouverts. Cette
  projection ne doit pas servir de scène de jeu par défaut.

### Pivot des bâtiments

004c54f8 charge une liste sérialisée et appelle 0073c23c en 004c5834.
Cette fonction conserve (x,y) en +e0/+e2 mais projette **(x + entier
+288, y + entier +28c)** en +240/+244, appels 0065bfe4 et 0065c014.
Pour +f1 nul, 0073d134 et 00714350 utilisent les dimensions du modèle
+13c puis +13a dans cet ordre. Les demi-dimensions +248/+24c servent
au tri. Le diagnostic utilise la branche sans retournement et les
dimensions de 21_001. La liste sérialisée de 004c54f8 et le texte
start.data ne sont pas interchangeables. Le chargement complet des
variantes et des modifications de carte reste ouvert.

### Sol du village standard

004bd030 charge /17 (0165cec8), entrée 0 si UI+11fe8 nul, dans
019afab0 via 01984a30. 0052adb0 appelle 0066338c en dessin direct
(UI+1204f nul, UI+a10 hors 2,3,4). 00662980 fixe alors l'origine
à (-48,18). Les 14 lignes avancent de (7,7), les colonnes de (7,-7).
00662680 projette chaque origine puis applique zoom × UI+11e50.
003cedbc initialise 019afad0 par 00661f74, dont la première insertion
est 5 (00661f88–00661fa0). La grille nulle de 00662544 décrite en
[26](26-village-rules.md) sélectionne donc la frame 5 de 17_000.
006625bc écrit un vecteur de bits distinct des indices entiers.
Le diagnostic couvre uniquement cette grille et le dessin direct.
Les superpositions de 0052ba68 et le rendu en surface restent ouverts.
