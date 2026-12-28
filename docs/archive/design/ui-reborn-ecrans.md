# Compléments de spécification UI Reborn — écrans secondaires (R14)

Complète [`ui-reborn.md`](ui-reborn.md) (R12) pour les écrans secondaires que
C5–C7 et C10–C13 devront construire. Les valeurs viennent des 28 captures
originales de `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`
(lecture seule, hors dépôt, voir [`inventaire-captures.md`](inventaire-captures.md))
ou, quand la capture manque, d'une **décision de design** explicitement
marquée **à confirmer**. Aucune valeur de gameplay n'est inventée : les
exemples de prix/compteurs cités sont ceux visibles sur la capture et servent
seulement d'unités de mise en page.

## 0. Repère, provenance et confiance

- Captures : 1168 × 730 px, bord extérieur 2 px `#0E1212`. Zone utile
  ≈ **1164 × 726 px** (rapport ~1,603). Les pourcentages ci-dessous sont
  calculés sur la capture pleine (1168 × 730) ; l'écart avec la zone utile est
  < 0,2 %.
- Positions : mesurées par boîtes englobantes de couleur (`magick` + script
  Python local hors dépôt, échantillonnage 3 px). Tolérance ±2 px.
- **Confiance** : élevée = couleur/boîte mesurée sur capture ; moyenne = zone
  estimée à l'œil sur capture ou libellé déduit ; faible = non observable
  (survol, appui, focus, transitions, sons, écrans absents).
- Le canvas de référence (938 × 522 de R11 vs 1168 × 730 des captures) reste
  à arbitrer (point ouvert R12). Les positions en % sont prévues pour être
  transposées à l'un ou l'autre.

### Tokens de palette (repris de `ui-reborn.md` §2)

| Token | Hex | Usage sur les écrans secondaires | Confiance |
|---|---|---|---|
| `orange.panel` | `#FF8D1B` | Boutique, inventaire, collections, IAP, onglet actif boutique | élevée |
| `orange.btn` | `#E07D12` / `#E67B18` | Boutons secondaires (Move, Put Away, Practice, Not Now, Go There) | moyenne |
| `blue.light` | `#29ACFF` | Nurserie, dialogues bleus, menu mini-jeu, popup contexte | élevée |
| `blue.medium` | `#2396C8` / `#2296C9` | En-têtes, onglets inactifs, cartes « EMPTY NEST », boutons Unlock | élevée |
| `green.btn` | `#57B800` (variantes `#55B400`–`#56B700`) | Boutons d'action (Get a Baby, Place, Play, FREE, Yes) | élevée |
| `green.panel` | `#57B800` | Dialogue quête grand panneau, confirmation, en-tête objectif | élevée |
| `green.dark` | `#2E8C00` (mesure ~`(46,140,0)`) | Bouton « Let's Go », variante foncée des boutons verts | moyenne |
| `purple.vip` | `#771F77` (dégradés `#3B0F3B` / `#540A54`) | Corps VIP, médaillon | élevée |
| `gold.vip` | `#DDAC00` | Cadre/médaillon VIP, bandeau Platinum Benefits | élevée |
| `white.card` | `#F1F1F1` / `#F2F2F2` / `#FAFAFA` | Fiches internes, onglets blancs, cartes | élevée |
| `ocean.map` | `#0E4882` (moyen `#124C86`) | Fond carte du monde | élevée |
| `red.close` | cercle blanc, contour + X rouge | Fermeture de tous les panneaux | moyenne |
| `text.dark` | bleu foncé (type `#1C6E9C`–`#2396C8`) | Texte sur fond blanc | moyenne |
| `text.light` | blanc / jaune | Texte sur fond saturé (orange, bleu, vert, violet) | élevée |
| `border.dark` | `#0E1212` | Bord fenêtre uniquement | élevée |

### Hiérarchie / z-order commun

Ordre d'empilement observé (R12 §4.8), à appliquer à tous les écrans
secondaires :

1. Scène du village (ou décor du mini-jeu) ;
2. personnage/illustration en débord ;
3. panneau principal (orange, bleu, vert ou violet) ;
4. fiches/cartes internes et onglets ;
5. boutons et champs ;
6. bouton de fermeture X rouge (coin supérieur droit du panneau) ;
7. HUD persistant (visible au-dessus des panneaux #15/#16) ;
8. modales de confirmation et états de résultat (au-dessus de tout, à
   confirmer pour les écrans non capturés) ;
9. overlays techniques (icône plein écran en bas à droite, hors panneau).

### États et interactions génériques

Les captures sont des images fixes : seuls les états **normal**, **actif** et
**verrouillé** sont observables (confiance élevée). Les états **survol**,
**appui**, **focus clavier** et **inactif** ne sont pas visibles : les règles
suivantes sont des **décisions de design à confirmer** (confiance faible)
pour rester cohérentes entre écrans :

| État | Rendu proposé (à confirmer) | Source |
|---|---|---|
| Normal | Rendu de la capture | capture |
| Survol souris | Léger éclaircissement du bouton/onglet (+8 % luminosité) et curseur main | décision de design |
| Appui | Assombrissement du bouton (-10 %) et décalage vertical 1 px | décision de design |
| Focus clavier | Contour clair 2 px (blanc ou or `#DDAC00`) autour de l'élément actif | décision de design |
| Inactif / interdit | Désaturation + opacité réduite (~60 %), clic ignoré | décision de design ; l'état « verrouillé » à cadenas est, lui, capturé (#10/#11) |

Clavier/souris (décisions de design à confirmer, car non observables) :

- **Souris** : clic gauche active le bouton/onglet/carte ; molette fait défiler
  les listes et grilles ; clic sur le X rouge ferme le panneau courant.
- **Clavier** : `Tab` / `Maj+Tab` parcourt les éléments focusables ; les
  flèches parcourent onglets, listes et grilles ; `Entrée`/`Espace` valident ;
  `Échap` ferme le panneau courant ou revient à l'écran précédent (pile de
  retour de C5, `FUN_0049e844` / `FUN_004bcc38`) ; à la fermeture, le focus
  est remis à faux (fiche C5).
- Les libellés viennent toujours des clés `.LANG` / tables locales ; aucun
  texte n'est codé en dur.

## 1. Boutique (SHOP)

Captures : #6 (22:04:58, onglet New), #7 (22:05:02, Decorations), #8
(22:05:11, Friends), #9 (22:05:35, Animals). Écran absent : détail d'objet et
confirmation d'achat (voir plus bas, à confirmer).

### Géométrie mesurée

| Zone | px (x0,y0–x1,y1) | % x | % y | Confiance |
|---|---|---|---|---|
| Titre « SHOP » (haut gauche) | ~48–168, 8–58 | 4,1–14,4 | 1,1–7,9 | moyenne |
| Barre devises (3 pastilles + `+` verts) | ~300–1005, 8–58 | 25,7–86,0 | 1,1–7,9 | moyenne |
| Colonne d'onglets verticaux | ~48–310, 70–690 | 4,1–26,5 | 9,6–94,5 | moyenne |
| Onglet actif (bandeau orange + badge rond) | ~40–340, 340–430 | 3,4–29,1 | 46,6–58,9 | moyenne |
| Panneau orange | 319,103–1073,658 | 27,3–92,1 | 14,2–90,6 | élevée (R12 #6) |
| Fiche blanche ligne 1 | ~340–893, 210–390 | 29,1–76,5 | 28,8–53,4 | moyenne |
| Bloc prix vert ligne 1 | ~895–1070, 210–390 | 76,6–91,6 | 28,8–53,4 | moyenne |
| Pastille « i » (bas droite de la fiche) | ~855–895, 320–360 | 73,2–76,6 | 43,8–49,3 | moyenne |
| Fiche + prix ligne 2 (même gabarit, décalé) | y ~500–680 | 29,1–91,6 | 68,5–93,2 | moyenne |
| Bouton X rouge | ~1045–1119, 25–99 | 89,5–95,8 | 3,4–13,6 | moyenne |
| Icône plein écran (overlay) | ~1095–1145, 595–645 | 93,8–98,0 | 81,5–88,4 | moyenne |

- Panneau orange : coins arrondis, liseré sombre fin ; 2 fiches visibles par
  page, disposition verticale avec espace orange entre les fiches.
- Colonne d'onglets gauche : liste verticale de libellés (ex. « New »,
  « Animals », « Fun Stuff », « Decorations », « Friends »), fond bleu clair
  pour les onglets inactifs, **bandeau orange** pour l'onglet actif avec
  icône ronde et compteur « X/Y Unlocked » sous le libellé (#6). Défilement
  par chevrons/zone déroulante quand plus de 4 catégories (#8) — mécanisme
  exact à confirmer.
- Fiche : illustration à gauche (~45 % de la largeur de la fiche), nom centré
  en bleu (`text.dark`, gras), pastille « i » ronde verte à droite, bloc prix
  vert (sous-panneau) avec icône monnaie (gland marron, pièce or, cœur rose
  selon l'onglet #8/#9) et montant blanc ; exemple visible : 80 glands (#6),
  1 / 2 / 26 (#8).
- Certaines fiches portent un badge de déblocage (cadenas / « Niveau ») :
  visible sur les fiches verrouillées des fiches C10, non mesuré ici →
  **à confirmer**.
- Barre de devises en haut : pastille pièce (5,176,810), gland (4,092), cœur
  (81) avec bouton `+` vert ; même style que le HUD village.

### Palette et z-order

- Panneau `orange.panel`, onglet actif `orange.panel` + badge `blue.medium`/
  `purple.vip`, onglets inactifs `blue.light`→`blue.medium` (dégradé),
  fiches `white.card`, nom `text.dark`, bloc prix `green.btn`, fermeture X
  rouge, scène village visible autour du panneau.
- Z-order : scène → panneau orange → onglets (à gauche, sous le panneau) →
  fiches → boutons prix/pastille i → X rouge → HUD persistant.

### États

- Onglet actif : bandeau orange + badge, compteur blanc (#6–#9) ; onglet
  inactif : bleu.
- Fiche verrouillée : à confirmer (captures #6–#9 ne montrent que des
  fiches avec prix).
- **Détail d'objet** (nom + description localisés, C10) : non capturé →
  **à confirmer**. Décision de design proposée : modale/panneau centré
  (50–75 % x, 25–75 % y) au-dessus du panneau orange, fiche blanche avec
  illustration, nom bleu, description, prix et bouton vert d'achat.
- **Confirmation d'achat** (PC-11, C10) : non capturée → **à confirmer**.
  Décision de design : petit panneau vert centré sur le gabarit de #24
  (x 24–77 %, y 22–55 %), deux boutons (orange « annuler », vert « oui »),
  X rouge ; aucun achat implicite au clic dans le monde.
- Survol/appui/focus : voir §0 (à confirmer).

### Clavier / souris

- Souris : clic onglet = changement de catégorie ; molette/glisser sur la
  liste = défilement des fiches (et des onglets si > 4, #8) ; clic fiche ou
  pastille « i » = détail ; clic prix = achat/confirmation ; X = fermer.
- Clavier (à confirmer) : `Tab` entre onglets et fiches, `↑`/`↓` dans la
  liste d'onglets et de fiches, `←`/`→` entre onglets, `Entrée`/`Espace`
  active, `Échap` ferme (retour au village).

## 2. Inventaire et collections

Captures : #15 (22:06:42, Inventaire), #16 (22:06:45, Collections).

### Géométrie mesurée

| Zone | px | % x | % y | Confiance |
|---|---|---|---|---|
| Onglet « INVENTORY » (actif) | ~87–507, 30–110 | 7,4–43,4 | 4,1–15,1 | moyenne |
| Onglet « COLLECTIONS » (inactif) | ~520–955, 30–110 | 44,5–81,8 | 4,1–15,1 | moyenne |
| Panneau orange Inventaire | 84,141–1071,681 | 7,2–91,7 | 19,3–93,3 | élevée |
| Panneau orange Collections (haut) | 84,144–1071,516 | 7,2–91,7 | 19,7–70,7 | élevée |
| Barre « Reward » (Collections) | ~75–1077, 540–618 | 6,4–92,2 | 74,0–84,7 | moyenne |
| Carte Inventaire (col 1) | 99,150–300,351 | 8,5–25,7 | 20,5–48,1 | élevée |
| Carte ligne 2 (col 1) | 99,411–300,612 | 8,5–25,7 | 56,3–83,8 | élevée |
| Colonnes Inventaire (x0–x1) | 99–300, 321–522, 546–747, 771–969 (5e coupée) | 8,5–25,7 ; 27,5–44,7 ; 46,7–64,0 ; 66,0–83,0 | — | élevée |
| Bouton « Place » vert (sous carte) | y 355–402 (cœur mesuré 378–399) | largeur = carte | ~48,6–55,1 (ligne 1) ; 87,1–90,0 (cœur ligne 2) | moyenne |
| Cartes animal (Collections) | 285–483, 492–693, 699–900 ; y 159–402 | 24,4–41,4 ; 42,1–59,3 ; 59,8–77,1 | 21,8–55,1 | élevée |
| X rouge | ~1040–1115, 55–130 | 89,0–95,5 | 7,5–17,8 | moyenne |
| Icône plein écran | ~1095–1145, 595–645 | 93,8–98,0 | 81,5–88,4 | moyenne |

- Inventaire : panneau orange plein cadre central avec coins arrondis ; grille
  de **4 colonnes visibles + 5e partiellement coupée** (défilement horizontal)
  et 2 lignes visibles. Chaque carte = fond blanc, nom bleu en haut sur une
  ligne (tronqué si long), illustration centrale, quantité « xN » bleue sous
  l'image, bouton vert pleine largeur « Place ». Gouttière horizontale
  ~2,1 %, verticale ~8,7 % (pitch carte 261 px).
- Collections : panneau orange supérieur avec carrousel horizontal de
  cartes ; carte « Starter Pack » d'exemple (#16) : 3 cartes animal côte à
  côte (Sloth avec **coche verte** = terminé ; Beaver et Beaky Birdie avec
  bouton prix vert et icône pièce, ex. 2,000 / 3,000) puis titre « Starter
  Pack » et sous-titre blancs centrés sous les cartes ; ligne suivante (partie
  droite, coupée) pour le pack suivant → défilement horizontal à confirmer.
  Barre blanche « Reward : » en bas avec icônes monnaie et quantités
  (ex. x5,000 pièce, x1 gland, x1 poisson).
- Onglets horizontaux blancs au-dessus, fond bleu ciel : onglet actif blanc
  avec texte bleu foncé, onglet inactif texte bleu plus clair ; le panneau
  blanc extérieur englobe onglets + panneau orange (#15/#16).

### Palette et z-order

- Panneaux `orange.panel`, cartes `white.card`, nom `text.dark`, boutons
  `green.btn`, coche verte (#16), barre récompense `white.card` + `text.dark`/
  bleu, X rouge, onglets blancs sur fond `blue.light`.
- Z-order : scène → panneau blanc extérieur + onglets → panneau orange →
  cartes blanches → boutons verts/coche → X rouge → HUD persistant.

### États

- Onglet actif/inactif : contraste du texte et léger relief (actif surélevé).
- Carte terminée : coche verte remplace le bouton prix (#16) ; carte à
  débloquer : bouton prix vert.
- Inventaire vide, objet sélectionné, aperçu de placement, détail de
  collection, suppression/quantité nulle : non capturés → **à confirmer**.
- Survol/appui/focus : §0.

### Clavier / souris

- Souris : clic onglet ; molette/glisser horizontal pour la grille et le
  carrousel ; clic « Place » ; X ferme.
- Clavier (à confirmer) : `Tab`/flèches dans la grille, `Entrée`=`Place`,
  `Échap`=fermer/retour.

## 3. Nurserie et élevage

Captures : #10 (22:05:46, 3 nids), #11 (22:05:51, 2 nids vides + 1
verrouillé), #12 (22:06:08, œuf en cours), #13 (22:06:12, bébé prêt).

### Géométrie mesurée

| Zone | px | % x | % y | Confiance |
|---|---|---|---|---|
| Panneau bleu global | 335,25–1069,606 | 28,7–91,8 | 3,4–83,0 | élevée (R12) |
| En-tête bleu moyen | ~325–1070, 25–93 | 27,8–91,6 | 3,4–12,7 | moyenne |
| Corps bleu clair | 333,93–1071,606 | 28,5–91,7 | 12,7–83,0 | élevée |
| Nid 1 (carte blanche) | 339,255–573,546 | 29,0–49,1 | 34,9–74,8 | élevée |
| Nid 2 (carte bleu moyen) | 591,258–819,546 | 50,6–70,1 | 35,3–74,8 | élevée |
| Nid 3 (carte bleu moyen) | 834,258–1062,546 | 71,4–90,9 | 35,3–74,8 | élevée |
| Boutons verts (sous nids) | y 550–600 (cœur 570–594) | largeur ≈ carte | 75,3–82,2 (cœur 78,1–81,4) | moyenne |
| Case pied « Completed » | 333,630–690,708 | 28,5–59,1 | 86,3–97,0 | élevée (R12) |
| Case pied « Available » | 708,630–1068,708 | 60,6–91,4 | 86,3–97,0 | élevée (R12) |
| X rouge | ~1045–1119, 25–99 | 89,5–95,8 | 3,4–13,6 | moyenne |

- Panneau bleu arrondi avec en-tête bleu moyen portant le titre blanc centré
  (« NURSERY ») et un sous-titre jaune centré (#10).
- 3 nids côte à côte à largeur ~20 % de l'écran, hauteur ~40 %, gouttière
  ~1,5 % ; carte blanche pour un nid « EMPTY NEST » (#10) ou bleu moyen pour
  un nid verrouillé (#10/#11), avec cadenas et bouton vert « Unlock » ; badge
  violet sur certains nids (#11).
- Pied : deux cases blanches côte à côte avec libellé bleu et grand chiffre
  bleu (« Families Completed 1 » / « Families Available 4 », #10).
- Variante œuf (#12) : une carte porte le nom de l'animal (ex. « LONGDAN
  TIGER »), l'œuf centré, le compte à rebours « 11:59:58 until ready » et le
  bouton vert « Instant Finish ».
- Variante bébé prêt (#13) : message blanc/jaune centré « Hatch your babies
  before they wander off and get lost! », compte à rebours « 35:59:57 before
  leaving » et bouton vert « Get a Baby ».
- Les durées et coûts affichés (compte à rebours, coût Unlock, Instant
  Finish) viennent des tables locales et de la sauvegarde ; **aucune valeur
  n'est fixée par ce document**.

### Palette et z-order

- En-tête `blue.medium`, corps `blue.light`, cartes `white.card` ou
  `blue.medium`, boutons `green.btn`, badges `purple.vip`, texte blanc/jaune,
  chiffres pied `blue.medium`, X rouge.
- Z-order : scène village → panneau bleu → cartes nid → boutons/cadenas/badges
  → pied → X rouge → HUD persistant.

### États

- Nid vide (`EMPTY NEST` + « Get a Baby »), verrouillé (cadenas + « Unlock »),
  incubation (œuf + compte à rebours + « Instant Finish »), bébé prêt
  (« before leaving » + « Get a Baby ») : tous capturés (#10–#13).
- Panneau de détail de famille (animal, stade, récompense ; C11), choix du
  parent, confirmation d'achat Instant Finish : non capturés → **à confirmer**.
  Décision de design : réutiliser une modale bleu/violet centrée 30–70 % x,
  20–75 % y au-dessus du panneau.
- Survol/appui/focus/inactif : §0.

### Clavier / souris

- Souris : clic bouton d'action d'un nid, clic carte pour le détail (à
  confirmer), X ferme.
- Clavier (à confirmer) : `Tab`/flèches entre les 3 nids, `Entrée` action,
  `Échap` ferme.

## 4. Carte du monde, voisins et social

Captures : #28 (22:10:19, carte du monde). Écran « Friends » complet non
capturé (voir à confirmer).

### Géométrie mesurée

| Zone | px | % x | % y | Confiance |
|---|---|---|---|---|
| Fond océan | plein cadre | 0–100 | 0–100 | élevée |
| Avatar/niveau (haut gauche) | ~21–120, 9–99 | 1,8–10,3 | 1,2–13,6 | moyenne |
| Bandeau central haut | ~456–678, 0–60 | 39,0–58,0 | 0–8,2 | moyenne |
| Compteurs haut droite (cœur, maison, sac) | ~1020–1164, 15–100 | 87,3–99,7 | 2,1–13,7 | moyenne |
| Étiquette village joueur | ~93–342, 348–393 | 8,0–29,3 | 47,7–53,8 | moyenne |
| Étiquette « Visit New Village » | ~273–564, 492–540 | 23,4–48,3 | 67,4–74,0 | moyenne |
| Étiquette voisin (« 149 Scrat's Nook ») | ~714–966, 495–540 | 61,1–82,7 | 67,8–74,0 | moyenne |
| Bouton haut droite supplémentaire | ~1023–1164, 243–270 | 87,6–99,7 | 33,3–37,0 | moyenne |
| Boutons bas (amis, manette) | ~515–700, 640–705 | 44,1–59,9 | 87,7–96,6 | moyenne |
| Flèches navigation bas gauche/droite | ~249–330, 642–720 ; miroir à droite | 21,3–28,3 | 87,9–98,6 | moyenne |

- Fond `ocean.map` plein cadre, îles et ruches/villages nommés, chacun avec
  une étiquette blanche (nom + niveau du joueur, ex. « Yatomi niveau 36 »)
  ou un bouton d'action (« Visit New Village »).
- HUD simplifié : avatar/niveau en haut à gauche, bandeau central, compteurs
  (cœur 81, maison, sac) en haut à droite ; pas de barre de devises complète.
- Boutons bas : accès amis et commande/manette au centre ; flèches de
  déplacement/défilement de la carte aux coins bas.
- Panneau **social / liste d'amis** : non capturé → **à confirmer**.
  Décision de design (C12) : gabarit panneau bleu (`blue.light` + en-tête
  `blue.medium`) de §4.3 de `ui-reborn.md`, liste verticale d'entrées blanches
  avec bouton vert « Visit »/« Visite », état vide explicite et localisé,
  X rouge ; aucun appel réseau (multijoueur reporté).

### Palette et z-order

- Fond `ocean.map`, étiquettes/boutons `white.card` + `text.dark`, HUD
  compteurs sombres + icônes, boutons bas blancs/bleus, pas de panneau
  opaque central sur la carte.
- Z-order : carte/océan → îles/ruches → étiquettes villages → HUD simplifié
  → boutons bas → panneau social éventuel (au-dessus) → X rouge.

### États

- Village courant présent (étiquette du joueur), villages visitables,
  « Visit New Village » : capturés (#28).
- Aucun voisin (état vide), chargement social, visite d'un voisin : non
  capturés → **à confirmer** (repli documenté dans C12, pas de donnée réseau
  inventée).
- Zoom/déplacement par glisser et molette : **à confirmer** (décision de
  design : molette = zoom centré sur le curseur, glisser = panoramique,
  flèches bas = déplacement discret).
- Survol/appui/focus : §0.

### Clavier / souris

- Souris : clic étiquette = sélection/voyage ; glisser = déplacer la carte
  (à confirmer) ; clic boutons bas = social/manette ; flèches = défilement.
- Clavier (à confirmer) : flèches déplacent la sélection entre villages,
  `Entrée` ouvre/visite, `Échap` ferme le panneau social ou revient.

## 5. Mini-jeux et écran de résultat

Captures : #14 (22:06:15, mini-jeu d'éclosion), #27 (22:10:06, menu Kung Fu
Scrat / « SLICE PIRANHAS! »). L'écran de résultat n'est pas capturé.

### Géométrie mesurée (menu, #27)

| Zone | px | % x | % y | Confiance |
|---|---|---|---|---|
| Panneau bleu clair | 336,153–1044,693 | 28,8–89,4 | 21,0–94,9 | élevée |
| En-tête/bord bleu moyen | ~325–1052, 142–701 | 27,8–90,2 | 19,5–96,2 | moyenne |
| Image règle 1 + légende | ~420–650, 165–315 | 36,0–55,7 | 22,6–43,2 | moyenne |
| Image règle 2 + légende | ~748–978, 165–315 | 64,0–83,7 | 22,6–43,2 | moyenne |
| Carte aperçu blanc | 354,375–1026,501 | 30,3–87,8 | 51,4–68,6 | élevée |
| Bouton orange « Practice (no reward) » | ~342–678, 600–645 (cœur 612–642) | 29,3–58,0 | 82,2–88,4 | moyenne |
| Bouton vert « Play for 1 » | ~693–1035, 600–645 (cœur 615–642) | 59,3–88,6 | 82,2–88,4 | moyenne |
| Pastilles bas (ticket, gland) | ~498–1074, 645–705 | 42,6–92,0 | 88,4–96,6 | moyenne |
| X rouge | ~1015–1090, 95–170 | 86,9–93,3 | 13,0–23,3 | moyenne |

- Panneau bleu clair arrondi avec 2 vignettes de règles côte à côte en haut
  (image + légende blanche majuscule : « SLICE PIRANHAS! » / « AVOID SPIKY
  FISH! »), carte aperçu blanche centrale avec personnage et son nom (ex.
  « Rat »), puis 2 boutons côte à côte : orange (« Practice (no reward) ») et
  vert (« Play for 1 [ticket] »).
- En pied, pastilles blanches avec icônes et compteurs (ex. ticket 3, gland
  4,297) ; le coût/la récompense vient des tables locales, rien n'est fixé ici.
- Mini-jeu en cours (#14) : 3 œufs dans un nid sur la scène, barre de
  progression horizontale en bas de l'écran (couleur bleu clair). Zone de jeu
  et barre : positions exactes non mesurées → **à confirmer** (décision de
  design : plateau plein cadre, barre en bas ~x 6–94 %, y ~93–97 %).
- **Écran de résultat** : non capturé → **à confirmer** (C13 mentionne un
  exemple « +3 »). Décision de design : modale centrée sur gabarit bleu/vert
  (x 25–75 %, y 22–70 %), titre localisé, score et récompense issus des
  tables (masqués si non décodés, PC-20), boutons « Rejouer » et « Retour ».

### Palette et z-order

- Panneau `blue.light` + bord `blue.medium`, vignettes orange/vert, carte
  `white.card`, bouton orange `orange.btn`, bouton vert `green.btn`, X rouge.
- Z-order : scène/biome → panneau menu → vignettes/carte aperçu → boutons →
  pastilles pied → X rouge ; en jeu : décor → éléments de jeu → barre de
  progression → (résultat en modale au-dessus, à confirmer).

### États

- Menu avec ticket disponible (« Play for 1 »), aperçu personnage, bouton
  Practice : capturés (#27).
- Compteur de tickets insuffisant, bouton Play désactivé, pause en partie,
  résultat, récompense : non capturés → **à confirmer**. Décision de design :
  bouton Play inactif selon §0 si solde insuffisant (règle réelle à confirmer
  dans le noyau, aucune formule inventée).
- Survol/appui/focus : §0.

### Clavier / souris

- Souris : clic Practice/Play, X ferme ; en jeu, souris/doigt pour trancher
  (à confirmer selon le noyau A1/A2).
- Clavier (à confirmer) : `Tab`/flèches entre boutons, `Entrée` lance,
  `Échap` met en pause ou quitte.

## 6. Menu pause, options, langue, aide

Captures : **aucune** (écran absent des 28 captures). Toutes les géométries
ci-dessous sont des **décisions de design à confirmer** ; aucune valeur n'est
mesurée. Libellés et comportements provisoires viennent de la fiche C5 et des
clés `.LANG` qu'elle cite.

- **Ouverture** : `Échap` met le jeu en pause et ouvre le panneau ; le focus
  est remis à faux à la fermeture (fiche C5).
- **Panneau pause (à confirmer)** : modale centrée de type panneau bleu
  (`blue.light` + en-tête `blue.medium`, §4.3 de `ui-reborn.md`), proposition
  x 30–70 %, y 12–88 %, coins arrondis, titre localisé, X rouge en haut à
  droite, pile de retour conforme à `FUN_0049e844` / `FUN_004bcc38`.
- **Entrées** (libellés via `.LANG` de C5, aucune chaîne en dur) :
  `MainResume` (Reprendre), `MainHelp` (Aide), `MainOptions` (Options),
  `MainLanguage` (Langue), `MainAbout` (À propos/crédits), `MainSettings`
  (Réglages), `MainSounds` (Sons), `MainNotifications` (Notifications),
  `MainConnect` (Connexion), `MainReset` (Réinitialiser), `MainQuit`
  (Quitter). Liste verticale de boutons de largeur ~70–80 % du panneau,
  hauteur relative ~8 %, espacement ~1,5 % ; bouton principal (Reprendre) en
  vert, autres en bleu/orange secondaire (à confirmer).
- **Sous-écrans** (aide `21_026`, langue, options, crédits `21_021`,
  contacts `21_027`) : réutiliser le même gabarit avec un bouton retour
  localisé ; chaque entrée ouvre un panneau au-dessus dans la pile de retour.
  Contenu et champs numériques des tables `21_021`/`21_026`/`21_027` :
  confiance basse, **ne pas figer** (fiche C5).
- **Palette** : `blue.light`/`blue.medium`, boutons `green.btn` et
  `orange.btn`, texte `text.light`, X rouge. z-order : scène village gelée →
  voile d'assombrissement éventuel (à confirmer) → panneau pause → X rouge.
- **États** : tous les états interactifs (survol/appui/focus/inactif) sont
  non observables → §0. Entrée indisponible (ex. connexion sans backend) :
  affichée inactive ou repli documenté dans C5, pas d'invention.
- **Clavier/souris** : `Échap` ferme/reprend ; `↑`/`↓` déplace le focus,
  `Entrée` active, `Tab`/`Maj+Tab` boucle ; souris = survol + clic ; sons
  `sfx_ui_open`/`close`/`back`/`select`/`confirm`/`denied` et `m_title` au
  retour titre (fiche C5).

## 7. VIP, IAP et bonus quotidien

Captures : #17 (22:07:13, VIP Platinum), #18 (22:07:22, boutique pièces
IAP), #19 (22:07:25, boutique glands IAP). Bonus quotidien et événements :
**non capturés** → à confirmer.

### Géométrie mesurée

| Zone | px | % x | % y | Confiance |
|---|---|---|---|---|
| VIP : cadre orange global | 88,40–1072,612 | 7,5–91,8 | 5,5–83,8 | moyenne |
| VIP : médaillon violet/or | ~480–690, 35–150 | 41,1–59,1 | 4,8–20,5 | moyenne |
| VIP : bandeau « Member Level: Platinum » | ~340–830, 240–330 | 29,1–71,1 | 32,9–45,2 | moyenne |
| VIP : bandeau doré « Platinum Benefits » | 102,372–1011,387 (cœur) | 8,7–86,6 | 51,0–53,0 | élevée (R12) |
| VIP : corps violet avantages | 114,483–1047,639 | 9,8–89,6 | 66,2–87,5 | élevée |
| VIP : bouton `+` vert | ~1015–1055, 365–405 | 86,9–90,3 | 50,0–55,5 | moyenne |
| VIP : X rouge | ~1045–1120, 60–135 | 89,5–95,9 | 8,2–18,5 | moyenne |
| IAP : panneau orange | 78,105–1068,690 | 6,7–91,4 | 14,4–94,5 | élevée |
| IAP : onglet blanc « Costs real money » | ~80–365, 88–140 | 6,8–31,3 | 12,1–19,2 | moyenne |
| IAP : solde pièces (haut droite) | ~745–975, 18–60 | 63,8–83,5 | 2,5–8,2 | moyenne |
| IAP : cartes 3×2 (x0–x1) | 84–390 ; 411–720 ; 741–1050 | 7,2–33,4 ; 35,2–61,6 ; 63,4–89,9 | — | élevée |
| IAP : ligne 1 (y) | 147–339 | — | 20,1–46,4 | élevée |
| IAP : ligne 2 (y) | 414–606 | — | 56,7–83,0 | élevée |
| IAP : boutons verts « FREE » (ligne 1) | y 366–399 | largeur = carte | 50,1–54,7 | élevée |
| IAP : boutons verts « FREE » (ligne 2) | y 633–666 | largeur = carte | 86,7–91,2 | élevée |
| IAP : personnage en débord (bas droite) | ~1010–1164, 470–730 | 86,5–99,7 | 64,4–100 | moyenne |
| IAP : X rouge | ~1040–1115, 55–130 | 89,0–95,5 | 7,5–17,8 | moyenne |

- **VIP** : cadre orange/doré supérieur avec Scrat à gauche et mammouth à
  droite en débord, titre blanc « Congratulations! You have reached the
  highest level! », médaillon « VIP » violet/or au sommet, ligne « Member
  Level: » et niveau ; bandeau doré « Platinum Benefits » avec bouton `+`
  vert ; corps violet listant les avantages en blanc centré. Les libellés
  viennent des clés `VIP_*` et tables `21_022`–`21_025` (fiche C6) ; ne pas
  figer les seuils/paliers non décodés.
- **IAP** : panneau orange avec onglet blanc « Costs real money » en haut à
  gauche, solde de monnaie courante en haut à droite ; grille 3 × 2 de cartes
  blanches (illustration, nom bleu, quantité/avantages, et « +N % more! » en
  orange #18), chacune surmontant un bandeau vert « FREE » pleine largeur.
  #19 reprend le même gabarit avec des glands. Aucun paiement réel n'est
  simulé (fiche C6).
- **Bonus quotidien et événements** : non capturés → **à confirmer**.
  Décision de design : bonus quotidien en modale centrée bleu/vert réutilisant
  le gabarit de #24, état réclamé/non réclamé persisté (`IceAgeDailyBonus`) ;
  événements en panneau listant titre/description localisés (`21_014`,
  `21_016`, `21_017`). Champs numériques non décodés : « à confirmer ».
- **États IAP** (achat, annulé, terminé, échec connexion) : non capturés →
  **à confirmer** ; à afficher comme messages localisés sans paiement réel.

### Palette et z-order

- VIP : cadre `gold.vip`/`orange.panel`, corps `purple.vip`, bandeau
  `gold.vip`, bouton `green.btn`, texte blanc, X rouge.
- IAP : panneau `orange.panel`, onglet/cartes `white.card`, nom `text.dark`,
  bonus `orange.btn`, boutons `green.btn`, X rouge.
- Z-order : scène village → panneau (VIP/IAP) → médaillon/bandeau/cartes →
  boutons/X → personnage en débord → HUD persistant.

### Clavier / souris

- Souris : clic onglets IAP, cartes/bonus ; X ferme ; molette si liste
  (VIP avantages, à confirmer).
- Clavier (à confirmer) : `Tab`/flèches entre cartes, `Entrée` active,
  `Échap` ferme.

## 8. Statut, nom du village, dialogue et popups de contexte

Captures : #2 (22:04:17, popup bâtiment), #3 (22:04:38, tiroir gauche),
#4 (22:04:41, dialogue quête bleu), #22 (22:09:34, dialogue vert étape 1),
#23 (22:09:36, étape 2), #24 (22:09:41, confirmation), #26 (22:10:03, popup
jeu). Panneaux **statut du village** et **nom du village** : non capturés →
à confirmer.

### Géométrie mesurée

| Zone | px | % x | % y | Confiance |
|---|---|---|---|---|
| Dialogue vert #22 (panneau) | 375,162–1095,600 | 32,1–93,8 | 22,2–82,2 | élevée |
| Personnage en débord (gauche) | ~100–400, 150–650 | 8,6–34,2 | 20,5–89,0 | moyenne |
| Dialogue bleu #4 (panneau) | 335,25–1069,600 | 28,7–91,5 | 3,4–82,2 | élevée (R12) |
| Objectif étape #23 (panneau vert) | 354,150–1095,435 | 30,3–93,8 | 20,5–59,6 | élevée |
| Bandeau objectif blanc #23 | ~380–960, 205–300 | 32,5–82,2 | 28,1–41,1 | moyenne |
| Bouton orange « Go There! » #23 | ~383–700, 315–380 | 32,8–59,9 | 43,2–52,1 | moyenne |
| Bouton vert « Skip for N » #23 | 870,309–1071,375 | 74,5–91,7 | 42,3–51,4 | élevée |
| Confirmation #24 (panneau vert) | 279,162–903,402 | 23,9–77,3 | 22,2–55,1 | élevée |
| Bouton orange « Not Now » #24 | ~320–570, 330–385 | 27,4–48,8 | 45,2–52,7 | moyenne |
| Bouton vert « Yes » #24 | 594,354–867,384 (cœur) | 50,9–74,2 | 48,5–52,6 | moyenne |
| Popup contexte #2/#26 (carte bleu clair) | ~660–990, 180–500 | 56,5–84,8 | 24,7–68,5 | moyenne |
| Tiroir latéral gauche #3 | ~48–310, 90–690 | 4,1–26,5 | 12,3–94,5 | moyenne |
| X rouge (panneaux/dialogues) | coin supérieur droit du panneau | — | — | élevée (principe) |

- **Dialogue quête #22** (étape 1) : grand panneau vert citron arrondi,
  personnage à gauche en débord, texte blanc centré, bouton vert foncé
  arrondi « Let's Go » en bas du panneau (décision de position : centré
  x ~55–75 %, y ~72–80 %, à confirmer).
- **Étape objectif #23** : en-tête vert avec titre blanc, bandeau blanc pour
  l'objectif (icône à gauche, ligne « N / M — consigne »), boutons côte à
  côte orange (« Go There! ») et vert (« Skip for N »), X rouge.
- **Dialogue bleu #4** : panneau bleu clair, illustration mammouth à gauche,
  ligne blanche (« 10 / 400 — Feed the animals »), bouton vert « Skip for 10
  [gland] », X rouge.
- **Confirmation #24** : petit panneau vert centré, texte blanc centré
  (« Would you like to go to Ice World? »), deux boutons côte à côte orange
  (« Not Now ») et vert (« Yes »), X rouge.
- **Popup contexte bâtiment #2/#26** : petite carte bleu clair à droite du
  bâtiment avec pointe/flèche vers la scène ; titre bleu (nom du bâtiment),
  bouton vert principal (« Get Companion – 70 » / « Play game! »), ligne de
  deux boutons orange (« Move » avec coût, « Put Away » avec minuterie),
  X rouge. En #26, le bouton vert est au-dessus des deux orange.
- **Tiroir latéral gauche #3** : panneau vertical bleu avec 5 icônes de
  filtre (bâtiment, gland, pomme, plante, mammouth) et bouton GOALS.
- **Panneau statut du village** : non capturé → **à confirmer**. Décision de
  design (C7) : gabarit panneau bleu (§4.3), titre `MessageVillageStatus_Title`,
  catégories `.LANG` (Animal, Safety, FunBuilding, Size, Reputation,
  Decoration) en lignes avec valeurs réelles de l'état ; aucune valeur
  numérique inventée.
- **Écran nom du village** : non capturé → **à confirmer** (C7). Décision de
  design : modale centrée bleu/vert (x ~30–70 %, y ~30–65 %), titre
  `MessageVillageName_*`, champ texte, boutons valider (vert) et annuler
  (orange), X rouge ; persistance `IceAgeVillage` (sémantique des champs à
  confirmer, confiance moyenne).

### Palette et z-order

- Dialogues : panneau `green.panel` ou `blue.light`, personnage en débord,
  texte blanc/jaune, bouton principal `green.btn` ou `green.dark`, bouton
  secondaire `orange.btn`, X rouge. Popup contexte : carte `blue.light`,
  titre `blue.medium`/`text.dark`, boutons `green.btn` et `orange.btn`.
- Z-order : scène village → personnage/illustration en débord → panneau →
  bandeau objectif/boutons → X rouge → HUD persistant.

### États

- Dialogue étape 1 → étape 2 : capturé (#22/#23) ; confirmation : #24.
- Statut/nom/social : états (édition, validation, erreur de nom vide/vide)
  non capturés → **à confirmer** ; validation clavier `Entrée`, annulation
  `Échap` (décision de design).

### Clavier / souris

- Souris : clic boutons (Let's Go, Go There!, Skip, Yes/Not Now, Move, Put
  Away, Play game!), clic icône de filtre du tiroir, X ferme.
- Clavier (à confirmer) : `Entrée` valide le bouton principal, `Échap`
  ferme/annule, `Tab`/flèches entre boutons ; dans le champ nom du village,
  saisie clavier directe, `Entrée` valide, `Échap` annule.

## 9. Tableau récapitulatif (écrans / captures / statut)

| Écran | Capture(s) | Couverture |
|---|---|---|
| Boutique (liste, onglets, grille) | #6–#9 | mesuré |
| Boutique détail + confirmation d'achat | aucune | à confirmer (décision de design) |
| Inventaire | #15 | mesuré |
| Collections | #16 | mesuré (détail de collection à confirmer) |
| Nurserie (nid vide/verrouillé/œuf/bébé prêt) | #10–#13 | mesuré |
| Carte du monde | #28 | mesuré |
| Social / Friends complet | aucune | à confirmer |
| Menu mini-jeu | #27 | mesuré |
| Mini-jeu en cours | #14 | partiel (positions à confirmer) |
| Résultat mini-jeu | aucune | à confirmer |
| Pause / options / langue / aide / crédits | aucune | à confirmer (décision de design) |
| VIP | #17 | mesuré |
| IAP pièces/glands | #18/#19 | mesuré |
| Bonus quotidien / événements | aucune | à confirmer |
| Dialogue quête (vert, bleu) | #4/#22/#23 | mesuré |
| Confirmation modale | #24 | mesuré |
| Popup contexte bâtiment / tiroir | #2/#3/#26 | mesuré (estimé) |
| Statut du village / nom du village | aucune | à confirmer (décision de design) |

**Limites générales** : une seule résolution (1168 × 730), un seul jeu de
captures, aucune animation/transition/son/état interactif observable, aucun
écran options/statut/nom/bonus/événement/résultat/social complet. Les
libellés, valeurs de gameplay et seuils restent portés par les tables locales
`.LANG` / `21_0xx` et la sauvegarde ; ce document ne fixe que la géométrie,
la palette, la hiérarchie et les états.
