# Problèmes ouverts — liste unique

Liste consolidée des problèmes signalés par le propriétaire, **sans distinction
de date**. Les deux listes d'origine ([30 décembre](problemes-2026-12-30.md),
[1er janvier](problemes-2027-01-01.md)) restent pour l'historique ; cette page
les remplace.

Règle d'or inchangée : aucune valeur inventée, `UNKNOWNS.md` quand la source
manque.

**Liste détaillée du 2 janvier 2027 (31 points)** : un dossier par problème
dans [`docs/problemes/`](../problemes/README.md) — texte, champs à compléter
et emplacements des captures original / actuel (hors dépôt).

## Ouverts — liste du 2 janvier 2027 (31 points)

Liste complète donnée par le propriétaire, **un dossier par point** dans
[`docs/problemes/`](../problemes/README.md) (texte exact, champs à compléter,
emplacements des captures original / actuel hors dépôt) :

1 textures · 2 personnages de quêtes absents · 3 portraits de dialogue ·
4 tuto (bulle + Sid en bas) · 5 sélection par tout le corps · 6 overlay pendant
le maintien · 7 gain de récolte avec image et montant · 8 récolte de Kung Fu
Scrat à la première pose · 9 monnaie des pièces de mini-jeu · 10 transition
Scrat → bateau (niveau 11) · 11 glaciers à l'horizon · 12 deux singes pirates ·
13 dialogue du bateau sous le niveau 30 · 14 décorations des nouveaux
territoires (11) · 15 onglet Amis / Scrat's Nook · 16 Kung Fu Scrat jouable,
récompenses et cycle rare · 17 venue de Scrat en bas de l'écran · 18 premier
achat de territoire « Gratuit » · 19 debug de niveau qui ne bloque rien ·
20 onglet Collection · 21 boutique au clic glissé · 22 onglet spécial débloqué ·
23 VIP · 24 collecte frenzy · 25 niveaux de famille complète (18) ·
26 montée de niveau → boutique sur l'entité · 27 Buck au niveau 21 ·
28 bonhomme de neige par la quête de Louis · 29 glace du monde dino (25) ·
30 monde des dinosaures · 31 carte finie et caméra bornée.

## Ouverts (signalés le 2 janvier 2027, 1re liste)

### S. Tuto : caméra et panneau de Sid au moment de la bulle

Au moment où l'on doit **cliquer sur la bulle de quête**, l'affichage du
**panneau de dialogue de Sid** n'est pas bon : la **caméra est trop haute** —
la **bulle de quête** doit apparaître **en bas de la caméra** et le **panneau de
dialogue plus au centre**.

### W. Overlay de déplacement pendant l'appui

Quand on **déplace une entité** et qu'on **reste appuyé** pendant le
déplacement, l'**overlay** (flèche verte / pivotement / croix rouge) **ne doit
pas être visible**.

### Z. Carte cassée au niveau des océans

La **carte est complètement cassée** au niveau des **océans**.

## Corrigés — essai propriétaire en attente (2 janvier 2027, 4e passe)

### P. Attractions et bâtiments affichés à 50 % — corrigé (cache)

Cause : l'import des blocs CDN du 1er janvier 23:35 avait **écrasé 34 feuilles**
du cache par leurs versions 2015, deux fois plus petites (paroi peinte :
180 × 170 → 96 × 91). Le code d'échelle est sourcé et inchangé
(`UI+0x11e50` = 0,5 par `004c786c`, facteur 1,33 par `006e21f8`). Feuilles
restaurées depuis `~/iav-cache`. Note :
[relais-echelle-cache](relais-echelle-cache.md).

## Corrigés — essai propriétaire en attente (2 janvier 2027, 3e passe)

### U. Monticules de neige — corrigés

Échelle de rendu et de clic : `zoom × UI+0x11e50` avec `UI+0x11e50 = 0,5` au
village (`004c78b8`/`004c7aa8`), et ressources créditées au tap (+1 partiel,
+10 final). **3e passe (recherche 283)** : la pastille permanente est retirée —
l'original n'en accroche pas ; à la place, le tap joue l'animation de gain
(`00712240` → `004e15ac` : animation 16 pour les glands, 17 pour le gland rare
des paliers 299/300/301-303-304, ramassage automatique pour les pièces) avec
laquelle le montant s'affiche. Le gland rare est gardé dans un solde distinct
(`snow_balance`), sans conversion en cœurs ni en XP. Les tailles 1..3 viennent
de `46_001` (croissance). Notes :
[relais-monticules-neige-2](relais-monticules-neige-2.md),
[283](../../research/283-cartes-et-reperes.md).

## Corrigés — essai propriétaire en attente (2 janvier 2027, 2e passe)

### T. Bulles de quête : seuil de zoom — corrigé

`0073dc34` : la bulle de quête et son icône sont éteintes quand
`DAT_019ac320` (le zoom) est ≤ **0,85**. **2e passe** : le propriétaire voyait
encore les bulles trop dézoomé ; le seuil est relevé à **1,2**
(`QUEST_BUBBLE_MIN_ZOOM`, décision propriétaire, 0,85 restant la valeur de
`0073dc34`). `quest_marker_rect()` rend `None` sous ce seuil, donc le clic ne
touche plus une bulle invisible.

### V. Pastilles de récolte — corrigées

La hauteur de la pastille (`production_badge`, `egg_badge`) est abaissée via
`BADGE_DROP` (`movement.rs`), partagée avec la pastille d'œuf : **4 px** au
premier essai, **10 px** après le retour « toujours un tout petit peu trop
hautes » (2 janvier).

### Y. Pourcentages du déplacement — corrigés

Les bulles de bonus `MessageBuilding_Bonus` sont abaissées via
`DECO_BUBBLE_DROP` (hors source : demande du propriétaire) : **6 px** au premier
essai, **24 px** après le retour « toujours affichés bien trop haut »
(2 janvier).

## Corrigés — essai propriétaire en attente (2 janvier 2027)

### C. Monticules de neige — MVP livré (voir **U** pour les retours)

Les **amas de neige** interactifs sont implémentés : spawn sur les parcelles
ouvertes (plafond 10, intervalles et croissance lus dans `21_000`, gate niveau
joueur ≥ 3, hors pause/panneau/tutoriel), dessin `46_001` (tailles 1–3,
dissipation), tap avec pièces/gland, incrément de la quête type 20 et retrait.
L'entrée QA « Amas de neige » du menu debug (`F1`, onglet Progression) permet
de les poser pour l'essai. Limites : U101, U102. Note :
[relais-monticules-neige](relais-monticules-neige.md).

### E. Déplacement des décorations : zone et bonus — corrigé (voir **X**, **Y**)

Pendant le **déplacement d'une décoration**, la **zone d'influence** (empreinte
+ 3 tuiles, `#29adff` alpha 0,2 en 5 passes) et les **bulles de bonus**
`MessageBuilding_Bonus` (police `1_001`, ombre) s'affichent au-dessus de chaque
bâtiment receveur, avec le bonus cumulé à la position proposée ; la pose depuis
boutique/inventaire suit le même chemin. La transposition de `bonus_for` sur
les décors non carrés est corrigée. Limites : U100. Note :
[relais-deco-zone-bonus](relais-deco-zone-bonus.md).

### 13. Fenêtre de dialogue de Sid — corrigée (voir **S** pour le tuto)

La bulle P55 `QuestGiver` utilise la règle de hauteur de `00619f8c` (ligne
comptée en plus, marge 30), garde le centre mesuré 227/640, rattache sa queue et
ne mord plus la flèche orange (plafond −75 u). Le texte anglais retrouve ses
3 lignes. Limites : U104. Note :
[relais-sid-dialogue-haut](relais-sid-dialogue-haut.md).

## Fermés (validés par le propriétaire)

- **X** — zone d'influence des décorations : contour bleu sans remplissage (2 janvier).
- **Q** — achat de l'oiseau à gros bec : fonctionne.
- **R** — quêtes réalisables sans avoir vu leur bulle : fonctionne.

- **A** — bouton « Enlever » : alerte, grille, inventaire, cartes P13 (A1, A2).
- **B** — extensions de territoire : achat d'une parcelle adjacente, panneau
  **P14** (`19_020`), contour bleu de la parcelle visée.
- **D** — achat des animaux : spécial, ami, onglet Amis.
- **F** — interface des animaux : empreintes, libellé et vignette du bébé.
- **G** — objets non débloqués dans la boutique (voile bleu, cadenas).
- **H** — quêtes et PNJ après le tutoriel : quêtes suivantes dévoilées, bulles
  par porteur, objectifs du village, récompenses P9.
- **J** — bonus d'une décoration dans sa fiche P7, en **bleu** (ex-`N`).
- **K** — sélection au contour visible.
- **L** — interface complète pour **tous** les animaux.
- **M** — interface « famille réunie » : libellé « Récompense » et ligne
  `MessageFamilyComplete_Info`.
- **N** — pourcentage de la décoration : teinte et police (`0x51a`, `LABEL_TINT`).
- **I** — éclosion : cœurs en frottant les œufs, alignement pièces / nombre.
- **15** — fenêtre bleue « vie de famille » : taille de P24 et voile plein écran.
- **O** — renommage du village après le tutoriel : panneau `0x33` repeint au
  profil HD (cadre, champ, croix, boutons).
- Points d'origine : flèches vertes/orange, police des catégories, barre du haut
  (V5), visibilité du HUD, montée de niveau, nom du bébé, nurserie, Manny et
  Sid, onglet de quête « 1 » et indice glissant, clic sur la bulle pendant le
  dialogue, Sid immobile, pastille de récolte, chargement, attraction, etc.

## Chantiers en cours / à lancer

| Chantier | État |
|---|---|
| **Boutons GO** des quêtes + affichage de la quête du tutoriel | intégré le 2 janvier (`7a784c0`) |
| **Kung Fu Scrat** : jetons, interfaces, mini-jeu | prompt `codex-kung-fu-scrat` |
| **Grands contenus** : bateau pirate, onglet Amis, Dino World | prompt `codex-grands-contenus` |
| **Dino World** U091–U094 : scène, bascule, sauvegarde, Buck, quêtes | prompt `codex-dino-world-3` |
| **Boutique d'événement** (**U085**) : 36 animaux 2015 invisibles | à décoder |

## Inconnues ouvertes principales

**U085** (boutique d'événement), **U091–U094** (Dino World), **U095–U097**
(cinématiques), **U081/U082** (DLC, schéma 3.4.0), **U084** (3ᵉ solde), **U077 /
U078** (vignette, prix), **U080**. Inconnues des correctifs du 2 janvier :
**U099–U104**.
