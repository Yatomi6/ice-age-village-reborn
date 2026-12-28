# Design system UI — Ice Age Village: Reborn (R12)

Spécification déduite des 28 captures originales inventoriées dans
[`inventaire-captures.md`](inventaire-captures.md). Les captures restent hors
dépôt ; ce document ne contient que des mesures et des couleurs.

**Provenance et confiance** : toutes les valeurs viennent d'une mesure
directe des PNG (histogrammes et boîtes englobantes `magick` / décodeur PNG
Python local). Confiance **élevée** pour les couleurs exactes et les positions
mesurées (±2 px) ; **moyenne** pour les tailles de police et les rayons
estimés visuellement ; **faible** pour tout ce qui n'est pas visible sur une
image fixe (durées, survol, sons).

## 1. Résolution et repère

| Élément | Valeur | Source | Confiance |
|---|---|---|---|
| Taille des captures | 1168 × 730 px | IHDR des 28 PNG | élevée |
| Bord fenêtre | 2 px `#0E1212` sur les 4 côtés | pixels (0,0) et (2,360) | élevée |
| Zone utile | ~1164 × 726 px, rapport ~1,603 | mesure | élevée |
| Canvas de référence R11 | 938 × 522 (rapport 1,797) | `docs/progress/ui-1to1.md` | à arbitrer |

> **Point ouvert** : le canvas 938×522 de R11 n'a pas le même rapport que
> les captures 1168×730. Les positions ci-dessous sont exprimées en pixels
> de la capture **et** en pourcentage de la zone utile, pour rester
> transposables. L'arbitrage du canvas de référence revient à
> l'orchestrateur.

## 2. Palette

Couleurs dominantes mesurées par histogramme (les valeurs sont celles des
pixels majoritaires, donc le cœur des aplats, pas les dégradés) :

| Rôle | Hex | Où c'est mesuré | Confiance |
|---|---|---|---|
| Orange panneau (boutique, inventaire, cadre VIP) | `#FF8D1B` | 22-04-58, 22-06-42, 22-07-22 | élevée |
| Orange bouton secondaire | `#E07D12` / `#E67B18` | 22-07-13 (cadre) | moyenne |
| Bleu clair panneau (nurserie, dialogues, menu jeu) | `#29ACFF` | 22-05-46, 22-04-41 | élevée |
| Bleu moyen (en-tête, onglets inactifs, accents) | `#2396C8` / `#2296C9` | 22-05-46, 22-06-42, 22-10-06 | élevée |
| Vert bouton principal (« Get a Baby », « FREE », « Play ») | `#57B800` (variantes `#55B400`–`#56B700`) | 22-09-34, 22-10-06, fiches STUFF | élevée |
| Vert dialogue quête (grand panneau) | `#57B800` | 22-09-34 | élevée |
| Violet VIP (panneau) | `#771F77` (dégradés `#3B0F3B` / `#540A54`) | 22-07-13 | élevée |
| Or / accents VIP | `#DDAC00` | 22-07-13 | élevée |
| Blanc cartes et fiches | `#F1F1F1` / `#F2F2F2` / `#FAFAFA` | 22-06-42, 22-05-46 | élevée |
| Blanc chaud scène glace | `#F5F7FE` | 22-03-58 | élevée |
| Bleu foncé carte du monde | `#0E4882` (moyen `#124C86`) | 22-10-19 | élevée |
| Texte sur carte/clair | `#77xxxx` bleu foncé + blanc | 22-10-19 | moyenne |
| Texte libellé onglet actif | bleu foncé sur blanc ; blanc sur bleu/vert | 22-06-42, 22-05-46 | moyenne |
| Bord / contour | `#0E1212` (bord extérieur) ; contours sombres sur les textes | 28 PNG | élevée |

Règles visuelles déduites :

- Les grands panneaux sont **saturés et plats** (orange, bleu, vert, violet)
  et portent un fin liseré clair ou sombre ; les fiches internes sont
  **blanches cassées** pour faire ressortir les illustrations.
- Les boutons d'action sont **verts** ; les actions secondaires ou de
  déplacement sont **orange** ; le bouton de fermeture est toujours un
  **cercle rouge/blanc avec X**, placé au coin supérieur droit du panneau.
- Les prix et récompenses utilisent des **icônes monnaie** (pièce or, gland
  marron, cœur, poisson, ticket, étoile/badge violet).

## 3. Typographie

- Police arrondie, grasse, sans empattement (lisible comme une police
  d'affichage type « cartoon »). Les assets de police réels sont dans le
  cache local (voir `research/09-fonts.md`) ; ce document ne fixe pas de
  nom de police.
- Styles observés (tailles estimées à l'œil sur 1168 px de large,
  confiance moyenne) :
  - **Titre d'écran** (« NURSERY », « INVENTORY », « VIP ») : ~26–32 px,
    gras, blanc avec contour/ombre, centré dans la barre de titre.
  - **Titre de fiche** (nom d'objet) : ~16–20 px, gras bleu
    (`#2396C8`) sur fond blanc.
  - **Corps / consigne** : ~16–18 px, blanc ou jaune sur fond bleu/vert,
    ou bleu foncé sur blanc.
  - **Sous-titre / compteur** (« X/Y Unlocked », « 30 ») : ~13–15 px.
  - **Mention « FREE »** : ~16 px gras blanc sur bandeau vert.
- Hiérarchie : titre > consigne > nom d'objet > prix/détail. Les textes
  centrés dominent ; les fiches alignent titre centré et prix centré.

## 4. Composants

### 4.1 HUD du village

Présent sur #1, #5, #21 (neige et jungle). Composition mesurée
approximativement (confiance moyenne) :

- **Barre supérieure** : badge joueur (avatar + niveau « 10 »), bouton
  « VIP » doré, compteurs de pièces (ex. 5,176,810) et de glands (4,092)
  dans des pastilles sombres avec icône monnaie et bouton vert « + », icône
  de message à droite.
- **Colonne latérale gauche** : boutons de quête (icône mammouth + badge
  chiffré 6), bouton GOALS en bas à gauche avec badge.
- **Colonne latérale droite** : boutons SHOP, NURSERY, COLLECTION, FRIENDS,
  OPTIONS, STUFF (bouton STUFF en bas à droite sur une plaque bleue).
- **Boutons de collecte dans le monde** : pastilles carrées avec icône
  (pièce, gourde, poisson, etc.) et badge chiffré, reliées à un bâtiment
  par la position.
- **Tiroir gauche** (#3) : panneau vertical bleu avec 5 icônes de filtre.

### 4.2 Panneau « boutique / inventaire » (orange)

- Gabarit : **panneau orange arrondi** à droite, **colonne d'onglets
  verticaux bleus** à gauche. Mesure #6 (22-04-58) : orange
  `(319,103)–(1073,658)` soit **x 27,3–91,9 %**, **y 14,1–90,1 %**.
- Onglets : bleu clair actif (avec icône ronde et libellé + « X/Y
  Unlocked »), bleu foncé inactifs ; texte blanc. Un chevron permet de faire
  défiler les onglets quand il y en a plus de 4 (#8).
- Contenu : fiches blanches horizontales (boutique) ou grille 3 colonnes
  (STUFF, inventaire). Chaque fiche : illustration à gauche, nom bleu
  centré, pastille « i » d'information, bouton prix vert avec icône
  monnaie ; en bas d'onglet un compteur.
- Inventaire (#15) : grille de cases orange avec illustration, quantité
  « xN » sous l'image, bouton vert « Place ».
- Onglets horizontaux blancs « INVENTORY / COLLECTIONS » au-dessus (#15,
  #16), onglet actif en blanc sur bandeau bleu.

### 4.3 Panneau bleu (nurserie, dialogue, menu mini-jeu)

- En-tête bleu moyen et corps bleu clair `#29ACFF` avec coins arrondis.
  Mesure #10 (22-05-46) : bleu clair `(335,25)–(1069,600)` soit
  **x 28,7–91,5 %**, **y 3,4–82,2 %** hors X rouge.
- Titre blanc centré, consigne jaune ou blanche centrée.
- Cartes internes : soit blanches avec bouton vert, soit bleu vif
  (`#2396C8`) pour les cartes « EMPTY NEST » et les boutons « Unlock ».
- Pied : deux cases blanches « Families Completed » / « Families Available »
  avec grand chiffre bleu.

### 4.4 Panneau vert (quêtes / confirmation)

- Grand panneau vert `#57B800` (#22 : `(375,165)–(1087,594)`, soit
  **x 32,1–93,1 %**, **y 22,6–81,4 %**), personnage à gauche en débord
  hors panneau, texte blanc centré, bouton vert foncé arrondi (« Let's
  Go »).
- Étape objectif (#23) : en-tête vert, bandeau blanc pour l'objectif avec
  icône à gauche, boutons orange (« Go There! ») et vert (« Skip for N »).
- Confirmation (#24) : petit panneau vert centré, deux boutons côte à côte
  (orange « Not Now », vert « Yes »).

### 4.5 Panneau VIP

- Cadre orange `#E07D12` `(91,43)–(1067,458)`, corps violet `#771F77`
  `(86,395)–(1046,631)` ; médaillon « VIP » violet/or au-dessus ;
  bandeau beige « Platinum Benefits » avec bouton « + » vert ; liste
  d'avantages centrée en blanc.

### 4.6 Fiches d'achat en argent réel

- En-tête avec onglet « Costs real money » + solde de la monnaie courante
  en haut à droite.
- Grille 3 × 2 de fiches blanches : illustration, nom, quantité, bonus
  (« +4 % more » orange), bandeau vert « FREE » pleine largeur.
- Personnage (Scrat/sidekick) en bas à droite, en débord du panneau.

### 4.7 Popup de contexte sur bâtiment

- Petite carte bleu clair à droite du bâtiment, flèche/pointe vers la
  scène : titre bleu (nom du bâtiment), bouton vert principal, ligne de
  deux boutons orange (Move / Put Away) avec coût ou minuterie, X rouge.

### 4.8 Fermeture et z-order

- **X rouge** dans un cercle blanc avec contour rouge, ancré au coin
  supérieur droit du panneau, présent sur presque tous les panneaux.
- Ordre d'empilement observé : scène village → personnage/illustration →
  panneau → fiches internes → boutons → X rouge → HUD persistant (le HUD
  reste visible au-dessus des panneaux #15/#16).

### 4.9 Chargement et progression

- Écran plein cadre avec illustration de biome, bandeau d'astuce centré en
  bas (bleu ou vert), barre de progression fine en bas de l'écran.
- Barre de progression aussi présente dans le mini-jeu d'éclosion (#14).

## 5. Géométrie mesurée (capture 1168 × 730)

| Écran | Zone | Boîte px (x0,y0–x1,y1) | % zone utile (≈1164×726) | Confiance |
|---|---|---|---|---|
| STUFF (#6) | panneau orange | 319,103–1073,658 | 27,3–92,1 / 14,2–90,6 | élevée |
| STUFF (#7) | panneau orange | 319,103–1073,658 | idem | élevée |
| Inventaire (#15) | panneau orange | 84,145–1067,510 | 7,2–91,7 / 20,0–70,2 | élevée |
| Collections (#16) | panneau orange | 129,50–1026,594 | 11,1–88,1 / 6,9–81,8 | moyenne |
| Nurserie (#10) | panneau bleu clair | 335,25–1069,600 | 28,8–91,8 / 3,4–82,6 | élevée |
| Dialogue quête (#22) | panneau vert | 375,165–1087,594 | 32,2–93,4 / 22,7–81,8 | élevée |
| VIP (#17) | cadre orange | 91,43–1067,458 | 7,8–91,7 / 5,9–63,1 | élevée |
| VIP (#17) | corps violet | 86,395–1046,631 | 7,4–89,9 / 54,4–86,9 | élevée |
| IAP pièces (#18) | panneau orange | 81,109–1062,685 | 7,0–91,2 / 15,0–94,3 | élevée |
| Carte (#28) | océan | plein cadre | — | élevée |

Les boîtes incluent le liseré arrondi et les débords d'illustration ; elles
servent de gabarit, pas de position définitive des modules d'atlas.

## 6. États et interactions

| État | Indice visible | Confiance |
|---|---|---|
| Onglet actif | fond clair + libellé blanc / contraste inversé | élevée |
| Onglet inactif | fond plus foncé | élevée |
| Fiche verrouillée | cadenas sur l'image + bouton « Unlock » | élevée |
| Minuterie | texte « HH:MM:SS until ready / before leaving » + bouton « Instant Finish » | élevée |
| Quantité | « xN » sous l'illustration (inventaire) | élevée |
| Coche / terminé | coche verte sur la fiche (collections #16) | élevée |
| Bouton désactivé / survol / appui | non observable sur images fixes | — |
| Transitions, sons | non observables (voir `research/30-interface-1to1.md`) | — |

## 7. Ce que Reborn doit respecter (critère 1:1)

1. Reproduire les quatre familles de panneaux (orange, bleu, vert, violet)
   avec leurs couleurs mesurées et leur composition (colonne d'onglets,
   fiches blanches, boutons verts, X rouge).
2. Garder le HUD persistant au-dessus des panneaux, identique sur les deux
   biomes.
3. Conserver les libellés via les clés `.LANG` existantes (ne jamais coder
   les textes en dur) ; ce document ne fixe que les styles, couleurs et
   gabarits.
4. Utiliser les modules d'atlas du cache local (`24_004`, `24_000`,
   `24_001`, `24_002`) plutôt que des formes vectorielles approximatives ;
   l'inset 9-slice reste à confirmer (voir `docs/progress/ui-1to1.md`).
5. Valider chaque écran par comparaison pixel à pixel avec une capture de
   référence à la même résolution.

## 8. Points ouverts

- Arbitrer le canvas de référence (938×522 vs 1168×730) et figer les
  pourcentages ci-dessus sur ce canvas.
- Mesurer les tailles de police exactes et les rayons de coins sur une
  capture 1:1 sans mise à l'échelle de fenêtre.
- Relever les écrans non couverts (options, succès, événements, collections
  détaillées) et les états survol/appui/clavier.
- Confirmer les modules d'atlas exacts pour chaque composant (lien
  libellé/écran ↔ module non fourni par les tables `21_0xx`, voir
  `research/30-interface-1to1.md`).
