# 63 — HUD du village, ARM64, C19

## Portée et preuve

Analyse statique du 27 décembre 2026. **Adresse Ghidra = vaddr ELF + 0x100000**.
Seul intervalle donné dans les deux espaces ici, FDE ELF
`[0x45e820,0x4de9fc[` → Ghidra `[0x55e820,0x5de9fc[` ([30 §2](30-interface-1to1.md)).
Toutes les adresses et tous les offsets ci-dessous sont hexadécimaux, les
indices de contrôles et les dimensions sont décimaux sauf préfixe 0x.
Version et commandes dans [la transmission](../docs/archive/progress/decodage-hud.md).

**Confiance élevée** pour les lectures statiques de chaque paragraphe ou ligne
avec son adresse, sauf mention M (moyenne, interprétation) ou B (basse, piste).
Les priorités sont des recommandations. Les coordonnées sont logiques.
Aucune mesure de capture ne prouve une zone tactile.

### Retrouver les branches

Dans la copie e7, une seule référence d'appel recensée dans la FDE,
`55e758 → 55e820`. Le corps reconnu initialement couvre 832 octets.
La décompilation globale échoue. Le prologue réserve une pile commune
(`55e820–55e848`), le retour est à `5cc234`. Les xréfs de clés tombent
en plein calcul. Les fonctions `slice_*` créées par HudFlow sont des
découpages d'analyse, sans ABI propre. Les registres hérités, les paramètres
omis par le décompilateur et les sorties communes ont été contrôlés en assembleur.

- `55e500` parcourt par indice croissant les fiches du panneau P, nombre dans
  `UI+11b0` (table i32), pointeurs dans `UI+1190` (table à deux niveaux).
  Appel vu à `5f713c` pendant le parcours des panneaux actifs. Type 1 si
  champ +14 non nul → `54313c` (sprite), type 4 → `5df108`, type 7 si +e
  non nul → `55e820(UI,P,i)`. Le dernier sort si l'octet UI+b70 est non nul.
  L'ordre des indices donne l'ordre local des appels, sous réserve de
  visibilité et des dessins imbriqués. Aucun ordre global déduit des adresses.
- `55e9a4–55ea74` lit un déplacement i32 signé relatif à `1659640` pour
  P de 0 à 115. **P=0 → 5614fc**. Dans cette branche, `56153c–561568`
  indexe `165a888` par i−2 (2…60), `565ccc–565cf0` indexe `165a974`
  par i−69 (69…90), `568d4c–568d68` indexe `165a9cc` par i−126 (126…135).
  Comparaisons directes à `5979c0` (97) et `5785f0` (98, 100, 113).
  Les indices désignent des fiches de panneau, indépendamment des IDs .LANG.
- Correction de [30 §2](30-interface-1to1.md) d'après FindStr et HudFlow.
  `599260` référence `MessageHUD_Tools_Shop` à `16603c2`.
  `MainCollectButton` à `1660973` apparaît notamment à `597568` et
  `5ae1ac`. Ne pas s'en servir pour placer la boutique.

## Repère commun et rendu du texte

Pour la fiche de type 7 D, `55e8d8–55e918` et `55e9ac–55ea24` lisent
x, largeur L, hauteur H en i16 à +4, +a, +c. Le centre transmis est
`X=x+(L>>1)`, `Y=Y3(P,i)+(H>>1)+T` (décalages arithmétiques).
Pile +e0 pour L, +e8/+ec pour X/Y, +f0 pour x, +f8 pour UI.
`4db290(UI,P,i,k)` lit l'i16 à +2k. Pour k=3, Y3 vaut normalement D+6.
Si P est au sommet de la pile active (+238/+240), UI+8f4 vaut 1 et
t=UI+8f8 est positif ou nul, Y3 devient
`tronc(y + hauteurÉcran + hauteurÉcran*t/(-300))`.
`55e884–55e8d4` ajoute aussi T, la même expression sans y, sinon zéro
(constante `165867c`). Vérifier ce cumul en transition avant toute simplification.
`73f004` convertit le découpage logique en glScissor, avec inversion de Y.
Largeur/hauteur logiques `1986960/198695c`, physiques `1986954/1986958`.

`542f48` (largeur imposée), `5e0300` (échelle) et `5e0050` (standard)
indexent la table de polices UI+1cf8 par ID × 8 et utilisent UI+b60.
D'abord ombre noire à (+1,+1), intensité tronquée après multiplication par
1/3 (`165873c`, donc 85 pour 255), puis texte à la position demandée.
`53f910` donne du blanc RGB (1,1,1) pour la variante 0. Alignement passé 3
(centrage M). `792cf8` et `792cb4` mesurent via `79207c` et réduisent
à largeur disponible / largeur mesurée (+26c) en cas de dépassement.
Pas de taille native en points déduite des IDs.

## Synthèse pour HudLayout

| Élément | P=0, branche ou fonction | Boîte, état ou décision | Ressource | Priorité |
|---|---|---|---|---|
| Nom | 10 → 59a844, 5a9cb0 | X,Y,L et fondu ci-dessous | 0x51b, MessageHUD_Name | P0 |
| XP | 9 → 59abb8, 5c3d84 | découpage horizontal puis dessin de la fiche 8 | 0x51b pour le pourcentage | P0 |
| Niveau / VIP | 16 → 59a87c | fiche 12 puis nombre, attribution B | 0x51b | P1 |
| Avatar, monnaies, deux +, menu supérieur | 55e1c8, 54313c | boutons 6 et 11 vers la boutique, attribution par devise à confirmer | IDs à confirmer | P0 |
| Badge de quêtes probable M | 56 → 59a65c | X,Y si 55 actif | 0x51b | P0 |
| GOALS | 58 → 59b140 | X,Y,L ajustée, dépend de 52 ou 39 | 0x51f, MessageHUD_Quest | P0 |
| STUFF | 82 → 599cb0 | X,Y,L, dépend de 79 ou 78 | 0x51f, MessageHUD_Tools | P0 |
| Collection, nurserie, boutique, options, amis | 84, 86, 90, 98, 100 → 619cb0 | clip 57 et positions ci-dessous | 0x51d…0x51f | P0 |
| Zoom ±, plein écran, pied XP distinct | non attribués | vérifier la plateforme et le mode de jeu | à confirmer | P1 |

### Pseudo et XP

Soit J le pointeur obtenu par UI+4d0 puis +328. `5a9cb0–5a9d60` lit
la chaîne J+1f0, avec repli .LANG si vide. La suite de 10 via `5bdc50`
teste la longueur du vecteur d'unités de 4 octets, garde 7 unités si plus de
7 (`646818`) et ajoute trois points (`4663ec`). `59a844–59a878` et
`5a9c9c` donnent une intensité de 255 × borne(−UI[a00]/500, 0, 1),
constantes `1658794/1658798`. Dessin via `542f48` si positive.

9 et 16 sortent si UI+950 vaut 2 ou UI+f56 est non nul.
`59abd4–59ac0c`, `5c3d6c–5c3dc8` donnent le rapport R entre J+284
(entier XP, recoupé à `59a394`) et la valeur de `67cd78` dont la clé vient
de la table pointée par `1985238`, indice niveau J+280 moins 1 jusqu'à
147, indice 147 au-delà. Niveau corroboré par [12](12-quests.md).
Clip (0,0,x+tronc(L×R),hauteurÉcran), sans bornage explicite ici.
`5c48b8` dessine le sprite 8 via `54313c`, puis `5c48e0` restaure
le plein écran. `5c3df0–5c3e30` soustrait UI+cc0 à UI+a00, intensité
255 × borne(UI[a00]/500,0,1). `5c45c4–5c4610` calcule 100×R
(`1658630`), coupe l'intensité à zéro si résultat nul. `5c48e4–5c4978`
omet le texte si intensité nulle ou négative ou niveau 1, teste aussi le
niveau 2 avec pourcentage nul. Sinon dessin à x+tronc(L/2)+5,Y+2,
échelle 1, blanc (`5c3dd4–5c3de4`). Le cas 135 (`59a33c`) lit aussi
J+284 sous UI+a3d. Ce seul indice ne localise pas un pied XP permanent.

`59a898–59a904` dessine 12 via `54313c`, lit UI+4d8 → +18 → +c,
formate à `59ab10`, puis dessine à X,Y, Y+4 si UI+11e84 vaut 11
(`5c450c–5c4560`). Ce chemin ne lit pas directement J+280.

### Quêtes et outils

- `59a65c–59a6c0` appelle `6c7e48` avec −1 sur le résultat de `642de4`.
  Si 55+14 vaut 1, nombre décimal (fin−début)/8, variante 0, 3, 255.
  L'association au badge vient du voisinage avec les fiches de quêtes,
  pas d'une preuve de la catégorie comptée.
- `59b140–59b16c` teste +14 égal à 1 sur 52 ou 39. Clé à `59b17c`,
  localisation `72ea74`, traitement `72f248`, appel `542f48` à
  `59b260` avec L−2 si UI+11e84 vaut 12, sinon L, variante 0, 3, 255.
- `599cb0–599cdc` teste +14 égal à 1 sur 79 ou 78. Clé à `599cec`,
  même traitement, ajustement `792cb4` à `599db4`, maximum 1 ramené à
  0,9 si UI+11e84 vaut 6 (`1658734`). Appel `5e0300` à `599e08`,
  variante 0, 3, 255.

## Colonne d'actions et boutons

Panneau 0. Les deux colonnes de xréfs donnent la construction de la clé
`MessageHUD_Tools_` suivie du suffixe indiqué et l'appel à `619cb0`.
Les couples bouton/texte sont M par comportement et groupe de contrôles.
Les liaisons bouton → callback sont lues indépendamment à `5e0850`, cas 0,
via `6563b4` sur bouton+c0. Conserver les indices distincts.

| Suffixe | i texte → entrée | Directe | Par frame | i bouton → callback |
|---|---|---|---|---|
| Collection | 84 → 599b2c | 599c18 → 599c74 | 5a4f60 → 5a4fc8 | 85 → 493fcc |
| Breeding | 86 → 5992f8 | 5993e4 → 599440 | 5a4d84 → 5a4dec | 87 → 4d0708 |
| Shop | 90 → 599174 | 599260 → 5992bc | 5a4ba8 → 5a4c10 | 83 → 4945ec |
| Menu | 98 → 59b6e0 | 59b7ec → 59b848 | 5a5338 → 5a53a4 | 91 → 49e3a4 |
| Social | 100 → 59b540 | 59b64c → 59b6a8 | 5a513c → 5a51a4 | 99 → 493de0 |

1. Chaque entrée découpe au rectangle de la fiche 57 (x +4, Y3, L +a,
   H +c), par exemple `599174–5991bc`. Restauration (0,0,largeurÉcran,
   hauteurÉcran) à `5a4c6c/5a4e48/5a5024/5a5204/5a5404`.
2. Voie directe si UI+a27 non nul et 87+14 vaut 1, position X,Y.
   Sinon voie par frame (`5a4a98/5a4c74/5a4e50/5a502c/5a520c`).
   Le nom de ressource à `165c6d1` est une clé numérique de suffixe 24,
   argument 4 de `6e1844`, sans correspondance démontrée avec un fichier.
   Fiche 78, animation +e signée non négative, rang +c.
   `78b9a0` résout la frame, `78b638` son nombre d'entrées.
   Garder le **dernier** rang dont `78b65c` vaut 5. Sans rang, pas de
   dessin. Décalage d = `78b8e8` (i8 ou i16 signé selon bit 2 de +2c1,
   multiplié par l'échelle +254 puis tronqué).
   Position X, Y+d+Y3(0,79)−Y3(0,90). Menu seul ajoute −5 si UI+11e84
   vaut 11 (`5a52e8–5a5394`).
3. Si l'octet `19ac29a` est non nul et hauteur logique <540, les cinq
   voies par frame sautent le texte (`5a4b90/5a4d6c/5a4f48/5a5124/5a5320`).
   Aussi en direct pour Social et Menu (`59b634/59b7d4`).
4. `619cb0(UI,X,Y,registre non utilisé,chaîne)` refuse si UI+a27 nul,
   ou si `19ac290` non nul et code C=UI+11e84 dans {5,6,7,12,15}.
   Il résout le sprite de 78 par +a et `6e17c8`. Si le rang +c est à la
   fois <2 et < nombre de frames de l'animation 0x72 moins 1
   (`78b62c`), il saute le texte. Ensuite `72f248`, variante 0,
   alignement 3, intensité 255. Pour C dans {6,7,12,15}, police 0x51f
   à 0,7. Pour {9,10}, 0x51e à 0,9. Pour 11, 0x51d à 0,5 et Y+7.
   Sinon 0x51e standard. Échelles `16586c4/1658734` et immédiat 0x3f000000.
   La signification linguistique éventuelle de C reste à confirmer.

### Initialisation et mises à jour

`5e0850` (appel `5e0880 → 55e1c8`, cas 0 pour les liaisons) masque
notamment 83,99,92,91,87,85 via `4cbf70`. Si l'octet pointé par
`19837a0` est non nul, écrit Y3−20 dans +6 des fiches
78,79,82,87,90,85,86,83,84,91,98,99,100,101,102,39…49,52…58.
Applique ensuite Y3−3 à 98 même sans ce drapeau. Ne pas répéter ces
corrections à chaque dessin. Dans `5540c4`, cas 0, le traitement de 81
examine 79+14, UI+a27 et `6ad3e4(...,6)` pour le badge 80. Celui de
89 examine 87+14 et le même compteur pour 88, dans l'autre état du tiroir.

### Zones d'entrée et états

- `55e1c8(UI,P)` crée les boutons de type 1 avec +12 signé >0 et
  inscrit leur rang en +2e. Table UI+11a0, effectif UI+11b8.
  `54313c` charge le sprite via +a, frame +c, animation +e, variante
  +28. Si +12 positif et `5def8c` vrai, la variante remplace la frame
  ou l'animation selon +e. Autre sélection de +28 si UI+964/+968
  désignent P/i et bit 1 de UI+cd1 actif.
- `55e1c8` prend x,y en +4,+6. Si `78bbfc` >0, `78baac` lit le
  rectangle 0 de la frame, ajoute ses offsets et transmet son étendue
  avec ancrage 0x14 (coin). Sinon largeur/hauteur via `78b830/78b868`
  tronquées et ancrage 3 (centre). Pour q=0,5 si `19ac290` non nul,
  sinon 1, le bit 0 de +38 impose tronc(UI[824]×(largeur/q)),
  le bit 1 impose tronc(UI[828]×hauteur×q).
- `6642c0` retranche les demi-dimensions tronquées pour le centre.
  Au coin résultant (a,b), paramètres 5,5 donnent par division entière
  **[a−2,a+largeur+2] × [b−2,b+hauteur+2]**, bornes incluses
  (`663d7c`, i32 à bouton+8,+c,+10,+14). Pour P=0, si l'octet
  pointé par `1982e88` est nul, élargir de 10 de chaque côté en X
  pour 52,79,83,85,87,91,99. Pour 40,42,44,46,48 élargir de 20 en X
  et remonter le haut de 20. Si le drapeau est actif et l'une des
  valeurs pointées par `1984980/1982198` vaut 320, élargir de 65 de
  chaque côté en X pour ces deux groupes, descendre le bas de 20 pour
  6 et 11. Sinon aucune de ces extensions.
- `5e05ac` visite les boutons en ordre inverse tant que UI+17a0[P]
  reste actif et combine les retours par OU. `49d20c` autorise P négatif
  ou UI+1814[P] non nul. `4cbf70` met +14 et l'état bouton+5c à zéro
  pour un bouton lié. `6649bc` part de 1, teste le pointeur 0 via
  `72a814/72a9c0/663d7c`, passe à 3 et appelle le délégué +b8.
  Maintien intérieur et `72a90c` vrai → 4. Sortie en maintien → 1.
  Relâchement détecté par `72a8ac` à l'intérieur → 5 ou 6, coordonnées
  en +7c/+80, délégué +c0, compteur +54 à 1 puis retour à 1.
  Les appels dépendent du bit bas du troisième argument, nul depuis
  `5e05ac`. `5def8c` reconnaît 3 et 4 via `664c70/664c94`.
  L'équivalence avec un survol souris ou un focus clavier reste à confirmer.

## Callbacks et variantes à tester

Ces chemins décrivent des branches accessibles, avec des gardes. Un clic
peut être refusé. Origine commune des indices et délégués, cas 0 de
`5e0850`. La sélection via +2e suit le schéma de `55e1c8`.

| i | Chaîne d'appels | Effet observé |
|---|---|---|
| 6 | 514f14 → 493f44 → 4ce0c4 | mode 0, écrit 0 à +294 du résultat de 457600 |
| 11 | 4cce64 → 493ebc → 4ce0c4 | mode 1, écrit 1 au même endroit, exige notamment UI+3c0 non nul |
| 7 | 4cc6d0 → 497640 | panneau 0x33, association visuelle à confirmer |
| 17 | 4e39bc → 636e78 | soumis entre autres à UI+ab9, masqué au départ |
| 52 | 4e3858 → 4cfbf8 | bascule UI+a28 sous conditions, tiroir gauche M |
| 40,42,44,46,48,50 | 4e501c, 4e5028, 4e5034, 4e5040, 4e504c, 4e5058 | sous UI+a28, appels 4d0208 puis 6c89b0 avec rang 0…5 si UI+17b4 nul |
| 79 | 4e3b1c → 4954b4 | bascule UI+a27, tiroir droit M |
| 83 | 4945ec → 497640 | panneau 0x0d |
| 85 | 493fcc → 4cc148 → 497640 | panneau 0x1e |
| 87 | 4d0708 → 494228 → 497640 | panneau 0x13 |
| 91 | 49e3a4 → 497640 | panneau 0x0c après fermetures via 4bcc38 |
| 99 | 493de0 | peut fermer les tiroirs via 4cfbf8 et 4954b4, puis chemin 4e590c |
| 92 | 5f148c | UI+12044 à 1 puis 6309e4(UI,0), fonction visuelle à confirmer |

6 et 11 vérifient UI+1164 nul, remettent UI+9cc à zéro sur succès
et utilisent la même clé de boutique. 52 et 79 consultent `6f7e3c`
lorsque UI+3b8 est renseigné. `4e3c54` réactive +14 et l'état +5c
à 1 pour un bouton lié masqué. `4bcc38` retire le panneau de +238…+240,
rétablit +1814 pour le précédent ([30 §3](30-interface-1to1.md)).

Dans `4954b4`, le choix des frames varie avec les tests sur `675070`,
UI+1200c et les conditions temporelles. Exemples lus dans cette fonction,
en hexadécimal, à traiter comme variantes et non comme IDs de fichiers :

- 85, champs +c/+28, couples 0x32/0x13d et 0xfc/0x1c8.
- 87, mêmes champs, couples 0x33/0x13e et 0x1b9/0x1ba.
- Dans la branche où `675070` diffère de 3 et le test d'événement échoue,
  une voie choisit pour 78+e l'animation 0x72 si UI+11fe8 nul, 0x42 sinon.
  L'initialisation de `5e0850` fixe aussi UI+a00 et UI+a04 à −500.

## Ce qui reste à confirmer

1. **Ressources et rectangles absolus.** Les lectures via UI+1190 et
   `6e17c8/6e1844` nécessitent les fiches chargées. FindStr sur les
   variantes HUD/hud en PNG et BSPRITE n'a pas relié d'atlas aux boutons.
   Relever après `5e0850` les champs des fiches de P=0, les dimensions
   de frames, les polices résolues et le rectangle bouton+8…+14 à deux
   résolutions. Les pourcentages de `HudLayout::new` ne sont pas validés.
2. **Barre haute.** 6 et 11 sont candidats M pour les deux +. Relever
   le mode +294 après chaque tap et le compteur qui varie. Ni les ancrages
   des soldes ni l'identité de 7, 16, 17 (niveau, VIP, avatar, menu)
   ne sont établis. Comparer deux niveaux à VIP constant, puis deux états
   VIP au même niveau. `571afc` et sa clé VIP ne suffisent pas à prouver
   l'appartenance à P=0. Même réserve pour Shop à `5b9ea4` qui rejoint
   `5c273c` et Customize à `59b8c4` qui rejoint `5c26e4`.
3. **Comparaison visuelle.** [30 §5](30-interface-1to1.md), capture
   938×522, confiance M ±2 px, donne barre (83,0)–(777,44), VIP
   (282,7)–(400,37), GOALS (14,442)–(83,511), badge (65,439)–(96,469)
   et icône STUFF (854,458)–(923,508). Vérifier sur [R20](../docs/archive/design/ui-reborn-controle-captures.md)
   #1, #5 et #21, puis tiroirs ouverts et fermés, avec une quête ajoutée.
   Six callbacks ne prouvent pas six icônes visibles simultanément.
   Les [références 58](58-references-originales.md) restent en tutoriel.
4. **Entrées et plateforme.** Aucune liaison établie pour zoom ±, plein
   écran, infobulle de survol, focus ou barre XP en bas. La recherche
   FullScreen rencontre aussi la publicité. Comparer le client ARM64 en
   village libre et les captures R20, puis tracer les états de pointeur
   lors d'un appui, d'une sortie et d'un relâchement. Vérifier la position
   de 8 et 9 avant d'affecter la formule XP au pied.
