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

## Pourquoi le HUD complet n'apparaît pas au premier passage

- Le diagnostic `REBORN_HUD_PREVIEW=start` rejoue uniquement le **cas 0**
de `006faf54` : la consigne Habitat de première ouverture. La capture
originale privée `r16-20261227/08-village-apres-dialogue.png` et
`references/original-village-tutoriel-1280x720.png` montrent le même
sous-ensemble : `GOALS`/`OBJECTIFS`, `STUFF`/`MENU`, Sid, sa bulle et la
flèche. La barre supérieure (niveau, XP, nom, VIP, avatar, pièces) et la
colonne d'actions n'y sont pas. Le HUD complet n'apparaît que sur les
captures de profil `iav_screen.png` et `iav_screen_xp.png` (niveau 2).
- Le rendu du client est limité aux fiches 52, 58, 79, 82, 107, 109, 110 et
113 (`Habitat::load` / `Habitat::draw`). Le blob `19_000.bin` contient 137
fiches ; celles de la barre supérieure et des actions ne sont ni chargées ni
parcourues par ce module. Les valeurs statiques `+0x14` de ces fiches ne
suffisent pas : la visibilité native est recalculée par `FUN_005e0850`
(`fn5e1844.log`) et `FUN_005540c4` (`hudTut.log`), selon l'état de sauvegarde,
du tutoriel et des quêtes (`UI+0xa33`, `UI+0xa36`, voir U005, U027).
- Ajouter la barre supérieure à cet état serait donc un écran inventé. Le
premier HUD complet relève d'un état ultérieur (progression du tutoriel ou
profil sauvegardé) dont les conditions ne sont pas décodées (U029).

## Chaîne de lancement et arrivée sur Sid

- Route hors ligne vérifiée dans les gestionnaires : `FUN_004a5bb0` (écran 1)
demande l'écran 2 (`Ghidra 004a6450`) ; `FUN_004a7ad4` (écran 2) choisit
`+d78 = 4` si la langue est supportée, sinon 6, et demande 3 ; `FUN_004a8088`
(écran 3) appelle `FUN_004bf8a0` (`Ghidra 004a83a4`), qui demande l'écran
`+d78` (4 ou 7). L'écran 4 demande 5.
- `FUN_004a8524` (écran 5) : hors ligne (`DAT_019ac502 == 0`), la sortie pose
`+d80 = 0` ; le sous-état `+ed4` termine à `-1` (`switchD_004a8604_caseD_5`),
puis le cas `0xffffffff` écrit `+d78 = 7`, `+d74 = 1`, `+d10 = 3`,
`+d14 = 1` : **l'écran 3 est rechargé avec `d78 = 7`**, puis demande
l'écran 7. La table de `76` §2.11 indiquait « demande l'écran 7 » ; le
détail exact est 5 → 3 (d78=7) → 7.
- L'écran 7 (`FUN_004a9328`) consomme `UI+0xa36` dans `0082108c`, appelle
`FUN_00505dc8`, puis `FUN_00504e98` met en file les six répliques P55 si
`UI+0xa33` est actif (research 78). Les seuls callers décodés de
`FUN_0048c6b4`, qui pose `UI+0xa33=1, +0xa34=0, +0xa36=1`, sont :
  - `FUN_0050e170` (appel `Ghidra 0050e458`), callback du dialogue
    `MessageUpdatePrompt2` dans l'écran 7 ;
  - `FUN_00525ff0` (appel `Ghidra 005262d0`), callback de sélection
    `FUN_00525f28` ;
  - les entrées des écrans 8 (`Ghidra 004b13a4`) et 9 (`004b1b28`).
- Les demandes des écrans 8 et 9 ne sont pas un enchaînement de lancement
prouvé : `FUN_004d1da8` demande 8 (`Ghidra 004d5420`) mais n'est appelé
(`Ghidra 004db3dc`) que sur une zone tactile (`+0x10000+0x1ebc`, `+0x84c == 0`) ;
`FUN_0053a504` demande 9 (`Ghidra 0053a654`) après fermeture d'une interface
selon `UI+0x11fea`. Le trajet automatique du boot vers `0048c6b4` reste donc
non prouvé : **U028**.
- Le client sélectionne explicitement la branche de première ouverture
(`FirstOpen::from_48c6b4` dans `loading.rs`) pour afficher P55 en mode normal
et inscrit U028 dans le journal ; le diagnostic `REBORN_HUD_PREVIEW` force la
même branche. Aucun écran intermédiaire (P=1, P=62, pages `MainLoadingN`) n'est
présenté comme le lancement : les ouvertures P=1 décodées appartiennent à des
confirmations ou récompenses (`FUN_00814f90`, `panel1open2.log`), pas à
l'ouverture.
- Depuis Sid : après P55, `00504e98` ajoute l'attente 1000, le mouvement/zoom
1000 avec callback `004975f8` (demande P0 si `UI+17a0` nul, puis `006f690c`),
puis l'attente 1500. Le diagnostic parcourt ces étapes et P0 cas 0 ; le
parcours normal s'arrête à la dernière image P55 tant que la scène du village
n'est pas promue (U003, U005, U006, U027, U029).

## Limites U027, U003, U005

Le cas 0 est isolable pour comparaison. La barre supérieure et la colonne
d'actions du HUD complet ne sont pas dessinées ici (U005, U029). La section suivante précise la chaîne d’activation
depuis le retrait de P55 et le mouvement de caméra. Les
états de quêtes et les gardes de réouverture de P0 restent ouverts. Aucun délai déduit
de la vidéo et aucun fond de substitution.

Suite sourcée au 29/12 : voir [80](80-tutoriel-habitat.md). Le filtre
`006fb1b0` accepte le clic sur le bouton STUFF (P0/79) à l'étape 1
(`UI+a27` nul), puis sur Shop (P0/87) à l'étape 2. Le client déclenche ces
cibles au relâchement ; il ne dessine pas encore le tiroir animé ni le
panneau 0x13 (U030).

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

**Implémentation et vérification (29/12)** : le parcours normal charge
désormais la projection de contrôle et le HUD P0, exactement comme le
diagnostic. Après la sixième réplique P55, `Passage::sample` applique
l'attente 1000 ms, le zoom linéaire 1 → 2,2 autour de `(-56,147)`
(`FUN_007367f0` est linéaire) sur 1000 ms, puis ouvre P0 : cas 0 à
2000 ms. Le retrait de P55 remet `dialogue_open` à faux pour que les
relâchements suivants atteignent le HUD : sans cela, tous les clics
restaient avalés par le dialogue fermé. Vérifié à l'écran : six
relâchements font défiler les répliques, le septième non ; après 2,5 s
la scène zoome et le cas 0 apparaît. La flèche P55 est animée (research
78) et les flèches P0 utilisent l'animation 52 (miroir Y, flags 2) puis
50 (quart de tour horaire, flags 4, pris en charge dans `Sprite`). Le
temps de flèche repart de zéro à chaque changement de cas.

**Encore non rendu dans ce parcours** : acteurs et animations de
personnages, variantes `start_update`, superpositions/ordre de rendu
complets et découpe des tuiles d'eau (U003, U006, U027, U029), sons
d'interface (`sfx_ui_select`/`sfx_ui_confirm` dans `0049c398`,
`sfx_ui_expand`/`sfx_ui_retract` dans `004954b4`, U016), tiroir animé
et panneau 0x13 (U030).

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
