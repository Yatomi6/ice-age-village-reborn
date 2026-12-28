# Tranche 1 — premier dialogue, panneau 55

Sources locales ARM64, adresses Ghidra (ELF + 0x100000). La capture privée sert uniquement au contrôle.

## Sélection et contenu

- 0048c6b4 initialise UI+0xa33 à 1 et +0xa34 à 0. 00505dc8 teste le premier octet. 00504e98 teste puis positionne le second. 00499b44 peut effacer le premier. La correspondance avec une sauvegarde absente reste à prouver.
- 00504ed8 référence 0165db50. 00504e98 résout via 0072ea74 les clés Dialog_NewStoryDialog_1_1 puis les suffixes 4 à 8. 006f36cc et 006f4858 préparent le type 4, les portraits 0 et 1 en alternance, le côté gauche puis droit et le fond 303. 006f39f4 met ces entrées en file. La fin appelle 004c888c.
- 006f4ae8 lit 01673078[type−3] (55), ouvre via 00497640 et sélectionne les widgets 5 ou 10. Cas 0x37 de 005e1844, table 0165b5e0 indexée par UI+0xb1c, frames 8 et 9. Au premier dialogue le fond et le portrait de 19_055 concordent déjà. Aucune page MainLoading ni astuce dans ce rendu.
- Chemin d'entrée : l'initialiseur 0048c6b4 écrit UI+0xa33=1, +0xa34=0 et +0xa36=1. Dans `UndefinedFunction_0082108c` (adresse 0082108c), le test +0xa36 efface ce drapeau puis appelle 00505dc8. Cette dernière appelle 00504e98 si +0xa33 est non nul; 00504e98 consomme +0xa34 comme garde et met en file les répliques 1 à 8. Cela source le déclenchement dans cet état initial; il reste à relier la sauvegarde et l'état d'écran au client.
- Langue : le gestionnaire d'état appelle `PackageUtils::GetDeviceLanguage()` puis `FUN_004b71c0`; le résultat est mémorisé à `UI+0x11e84`. `FUN_004b71c0` met le code en majuscules et mappe EN=0, FR=1, DE=2, IT=3, ES=4, JP/JA=5, KR/KO=6, ZH=7 (ou 15 si pays TW), PT/BR=8, RU=9, TR=10, AR=11, TH=12, IN=13. Code Ghidra vérifié depuis le projet local; les chaînes sont dans le décompilé de 004b71c0. Le client Linux applique ces indices aux fichiers `22.pak_NNN` via la locale système. Le lien du dialogue initial avec le chargement d'une sauvegarde reste ouvert.

## Composition statique du premier dialogue

- 004c135c lit des mots i16 LE, longueur 5 + mot 4. 0055332c, 00553678 et 005536bc résolvent le parent (T1 mot 27, T7 mot 11). Profil de référence 960 × 640, hauteur logique 640 (00743f98). La racine T1 applique les deux bits du mot 28. Les enfants liés à son identifiant suivent son déplacement en X. 0054313c lit la visibilité T1 au mot 10 et les échelles par axe.
- 0066637c et 006e17c8 résolvent les groupes à partir du code. Dans 006e1844, la constante `0x3faa3d71` (1,33) est appliquée aux chemins `/30`, `/36` et `/28` dans leurs branches respectives, pas au chemin `/26` de ce portrait. 0078bf88 applique le facteur porté par le sprite. Pour `/26`, 004bfba0 appelle 004bfe7c avec le numéro de groupe courant et l'index 3; 004bfe7c sélectionne son tableau à partir du groupe, et 004c2448 remplit le tableau de groupe 26 depuis le chemin `/27` (DAT_0165f7e9). L'extraction AuroraX de `assets/27` réussit : `27_003.bin` vaut exactement `00\r\n`; sa conversion donne le facteur de table zéro. `FUN_007933ac` initialise le facteur du sprite à 1. `FUN_00788b44` charge les flags de `26_003`: `0x284d8d31` à `+0x2c0` (octet `+0x2c3 = 0x28`, bit 2 nul), et flags supplémentaires `0x200` à `+0x2c4` (`+0x2c5 & 3 = 2`). Ainsi `FUN_004bfba0` laisse le facteur à 1 quand `DAT_019ac290=0`; si `DAT_019ac290=1`, le zéro de table marque le sprite et la condition sur `+0x2c5` met son facteur à 0,5. `FUN_004a5bb0` choisit ce profil compact quand la plus petite dimension est inférieure à `0x141` (321); au-dessus, pour le profil standard, le facteur reste 1. `0055e354` lie aussi le portrait à UI+0xb40 via le mot 29.
- Branche 00569b8c du dispatch 01659640, ancre 2 pour le texte 5, ancre 7 pour le texte 10. 00619f8c dessine /28 index 2, frames 58, 59 extensible, 60 avec disque. Hauteur au moins égale aux deux extrémités, marge 30 de chaque côté du texte et du bord écran, recentrage vertical si nécessaire. Pour un seul bloc court, police 0x51a, palette 0, alignement 3 via 00543028. Largeur du T7 passée à 0053f6d8. 00790168 traite les coupures aux espaces. 0078f380 et 0078f350 lisent hauteur et interligne, différences des trois marqueurs Y de la frame 0. L'avance est le X du premier marqueur, espace inclus.
- Confiance élevée sur l'identité du panneau, son chemin d'entrée, la langue et le facteur du portrait. Le client lit `/27_003` depuis le blob privé du cache et `extraFlags` depuis la métadonnée BSprite privée. À vérifier séparément, placement exact des glyphes, persistance de la sélection et traitement de l'entrée. Aucun délai ni transition de fin déduits de l'image.

## Flèche séparée

La frame 60 contient le disque vide. 00497ab0–00497ac8 crée UI+0x1758 quand dialogue+0x99 est nul. 005f1250 charge /28 index 0 et appelle 0085664c pour l'animation 0. 00569bec–00569bfc passe le X du widget 4. 00619f8c positionne l'animation au Y du bas de bulle augmenté de 016587ac (46), via 008565dc puis 00856964. L'instant initial se lit dans le premier AFrame de l'animation, sans supposer de cadence.

**Animation (29/12)** : `0049d4c8` appelle `FUN_008569e8(UI+0x1758, delta)` à chaque image où P55 est visible. `005f1250` arme l'animation 0 avec `0085664c(..., 0, -1, 0)` : le compteur `-2` boucle sans fin. Le client échantillonne maintenant les 5 AFrames de l'animation 0 (`28_000`) avec `Timeline` et la cadence de tick 33 (`0167d230/238`), depuis l'instant d'ouverture de P55. Vérifié à l'écran : deux captures espacées de 180 ms montrent deux poses différentes.

## File et activation des répliques

- `FUN_00504e98` met en file six `FUN_006f36cc`, dans cet ordre :
  `Dialog_NewStoryDialog_1_1`, puis `_1_4`, `_1_5`, `_1_6`, `_1_7`, `_1_8`.
  Les appels passent le champ latéral `param_14` de `FUN_006f36cc` comme
  `0, 1, 0, 1, 0, 1`. Le dernier passe `FUN_004c888c` comme callback de fin.
- `FUN_006f36cc` construit le message avec `FUN_006f4858`, puis
  `FUN_006f39f4` l'insère dans la file. `FUN_006f4ae8` copie le champ latéral
  de l'objet vers `UI+0xb1c`; le dispatch P55 `FUN_005e1844`, case `0x37`,
  choisit l'entrée `0165b5e0[UI+0xb1c]` (les deux premières valeurs sont 8 et
  9). Le panneau `19_055` fournit les deux layouts : lignes T1/portrait,
  bulle, queue et flèche dans les rangées 1–5 puis 6–10, avec texte T7 aux
  rangées 5 et 10.
- L'activation virtuelle `FUN_006f56ac` appelle le callback stocké s'il y en a
  un, puis appelle `FUN_006f3618` (pose le marqueur de fermeture `+0x10=1`).
  Pour le dernier message, le callback `FUN_004c888c` nettoie l'état du
  dialogue. Cela prouve l'ordre et le retrait sur activation.
- **Cible tactile (29/12)** : la zone de la flèche était inventée. Dans
  `0049d4c8`, quand le panneau `0x37` (P55) est visible, la boucle appelle
  `FUN_008569e8(UI+0x1758, delta)` pour l'animation puis
  `FUN_0049c398(UI)` si `FUN_0072a8ac(0)` est vrai. `FUN_0072a8ac` teste le
  geste enregistré à `DAT_019b4bd0[0]` : `+0x2d >= 2`, état `+0x28` dans
  `{3,4}` et octet `+0x2c != 0` ; aucune coordonnée n'est lue. Java
  `JNIBridge.NativeOnTouch` / `v.a.d(MotionEvent)` mappe DOWN(0)→type 1,
  UP(1)→type 0 (état 3), MOVE(2)→type 2 ; `FUN_0072a2a4` écrit l'état brut et
  `FUN_00729dec` copie le geste. L'état 3 est donc le **relâchement** du
  doigt. Le client valide maintenant sur le relâchement du bouton gauche,
  partout sur l'écran (`intro.rs::advance`, sans rectangle de flèche).
- `FUN_004c888c` nettoie plusieurs états de panneaux puis appelle
  `FUN_004e6714`. Cette dernière fonction ne fait que mettre à jour deux
  drapeaux de badge selon `InGameBrowser::GetUnreadNewsNumber()` et le type
  d'état à `+0x250`; elle ne sélectionne pas le village. Le dispatch P55
  `FUN_005e1844`, case `0x37`, appelle séparément `FUN_004e62dc` après la
  sélection d'un layout. L'état qui suit la file n'est donc pas dans
  `004c888c` : il vient des trois nœuds ajoutés après les six répliques dans
  `00504e98` (attente 1000, zoom 1000 avec callback `004975f8`, attente
  1500), décrits dans [79](79-hud-habitat.md). Le client exécute désormais
  cette chaîne dans le parcours normal : à la validation de la sixième
  réplique, `dialogue_open` passe à faux (P55 retiré) et la scène/consigne
  démarrent.
- Le lien avec la sauvegarde et la condition qui déclenche la file restent à
  relier au chargement du profil : `UI+0xa33`, `UI+0xa30` et les branches de
  `FUN_00499b44` sont des indices, pas encore une preuve de l'état réel du
  fichier de sauvegarde.

## Portrait droit de la file initiale

Dans 00504e98, les couples d’arguments 14 et 16 de 006f36cc alternent
(0, 1) et (1, 0). 006f4858 les reçoit aux rangs 12 et 14 et écrit +0x84
et +0x91. Le premier sélectionne via UI+0xb1c la frame du widget 1
(005e1844, cas 55, 0165b5e0 = 8, 0165b5e4 = 9).
Quand +0x91 vaut zéro, 006f4ae8 écrit 1 au mot 14 du widget 1 et
copie le mot 2 du widget 6 au mot 2 du widget 1. 00498b50 écrit le mot
demandé et 004db290 lit X sans correction pour le mot 2. Le widget 6
fournit donc X uniquement. Sa frame 10 ne sert pas au dessin du portrait.
0054313c transmet le mot 14 au dessin. Pour le miroir horizontal,
0078c64c place le module en −x−largeur et 0078c7f0 combine les orientations
par XOR (voir [32](32-rendu-animations.md)). Le mot 28 du portrait vaut
zéro. La comparaison paysage révèle un portrait gauche trop petit et
ne suffit pas à établir un multiplicateur supplémentaire.

## Import pour le démarrage

004a00bc extrait le numéro de groupe du chemin dans UI+0xc60.
004bfe7c sélectionne UI+0xe18 pour 26. 004c2448 alloue ce tableau
en ouvrant /27 (004c3158). Le mode dossier extrait doit donc conserver
27_003.bin comme le fait déjà le mode APK. Le client lit aussi 19_055
et la correspondance de glyphes de [recherche 25](25-glyph-mapping.md).
Le cache historique dépourvu de panels et blobs bloque au logo.

## Sortie de la file dans la boucle du village

Le gestionnaire 004a9328 de l’écran 7 (recherche 76, §2.11), cas 1,
appelle 008215c4 à 004a94c0. Le test 00821698–008216a4 via 004954a4
lit UI+0x17a0+55 et écarte le chemin suivant si P55 est ouvert.
Sur le chemin 00821978, le premier passage consomme UI+0xa36 et saute
à 00505dc8. Si UI+0xa33 est actif, celle-ci ferme P0 via 004bcc38
avant de préparer la file. Le rappel final 004c888c retourne immédiatement
si P0 est toujours fermé. **Il ne faut pas demander un nouvel écran 7.**

- 006f4858 installe la table virtuelle 01932ae0. Les relocalisations ELF
  donnent 01932b10 pour le type MessageWindowAction dérivé de 019329f8
  (Action), les deux types du cast de 006f3fdc. 006f35b0 initialise
  le marqueur +0x10 à zéro. 006f56ac appelle le rappel éventuel puis
  006f3618 pose ce marqueur. 006f3608 le relit.
- 004a9328 appelle 006f3fdc sur 019ac3a8, notamment quand UI+0x17ef
  est nul. Pour les six entrées de 00504e98, le second rappel (+0x40,
  +0x48, arguments 21 et 22 de 006f36cc) est nul. Le cast et cette
  condition conduisent à 004cc024, qui ferme P55 via 004bcc38 si ouvert.
  006f4180 retire le nœud marqué et décrémente le compteur. Une file vide
  ne fournit plus de réplique. La fermeture réactive le sommet de la pile
  UI+0x238..0x240 uniquement si elle contient encore un panneau.
- Lors d’une mise à jour ultérieure, la branche 008219d4–00821a5c peut
  rouvrir P0 via 00497640. Elle exige entre autres +0x1d du gestionnaire,
  UI+0xa24 et UI+0xaba nuls, P0 fermé et un résultat vrai de 006c9aa4
  pour Breeding1 (entrée trouvée et octet +0x50 non nul). Rien ne prouve
  encore cette valeur au premier lancement. U027 reste ouvert.

Le client distingue la fin logique de la file du dessin du monde. Faute de
scène sous-jacente disponible, la dernière image reste visible pour inspection
après le dernier clic. Ce maintien est une limite du client.
