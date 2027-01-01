> **Liste remplacée** par [problemes-ouverts.md](problemes-ouverts.md) (liste unique, sans distinction de date). Page gardée pour l'historique.

# Problèmes signalés le 1er janvier 2027

Retours du propriétaire après les lots `codex-menu` et `codex-deplacement-batiments`.
Règle d'or inchangée : aucune valeur inventée, `UNKNOWNS` quand la source manque.

## Fermés le 1er janvier

- ~~Flèches vertes parasites dans le dialogue de Sid~~ → **plus là**.
- ~~Flèche orange pointant sur la bulle de quête~~ → **plus là**.
- ~~Police des libellés de catégories de la boutique~~ → **corrigée**.

Le **dialogue de Sid** garde donc deux points ouverts (voir
`problemes-codex.md` §1) : fenêtre trop basse, Sid pas en bas de l'écran.

## Nouveaux problèmes

### A. Bouton « Enlever » — **lot intégré le 1er janvier** (lot `enlever-objet`, `0b45f73` : rappel `004de6e0`, grille libérée, objet ajouté à l'inventaire, cartes de P13, bouton Placer). **Restent deux défauts, signalés par le propriétaire :**

Le bouton **Enlever** (retirer un objet placé) **ne fonctionne pas** et ne
**met rien dans l'inventaire**. L'objet retiré doit partir dans l'inventaire
(onglet de collections / P13).

#### A1. Alignement de l'interface de l'inventaire — **RÉSOLU** (lot `enlever-objet` 2, `9dff028` : grille décalée comme le panneau, découpée au cadre, baguettes peintes après la grille ; validé « c'est tout bon »)

« L'UI pour l'interface de l'inventaire est **mal alignée** : les items sont dans
leur case mais **les cases ne sont pas dans l'UI de l'inventaire**. »
Les cartes (images, noms, prix) sont dessinées aux bonnes positions, mais le
**cadre / les cases** de P13 sont décalés par rapport à l'interface.

#### A2. Un animal replacé conserve ses animaux — **RÉSOLU** (même lot, `9dff028`)

Quand un **animal (habitat) est sorti de l'inventaire pour être replacé** dans
le village, il faut qu'il **ait préservé ses animaux** (sa famille) — l'habitat
replacé doit retrouver les occupants qu'il avait avant d'être enlevé.

### B. Extensions de territoire

**Impossible d'acheter les extensions de territoire** (parcelles hors de la
grille de départ). À décoder : le panneau/le bouton, le prix, la grille, les
limites.

### C. Monticules de neige

Les **monticules de neige** du village **ne sont pas là** (manquent à l'image).

### D. Acheter des animaux : spécial et ami — **RÉSOLU** (lot `achats-animaux`, `0a4c706` : onglet Amis atteignable, achat famille/spécial/ami, pose des bâtiments, solde débité ; validé par le propriétaire)

Il n'est **pas possible d'acheter d'animaux** :
- ni les animaux **spéciaux** ;
- ni les animaux **amis** — et **l'onglet Amis n'est même pas accessible**.

(La boutique libre n'a raccordé que la première famille disponible, cf. U065.)

### E. Déplacement des décorations : zone et bonus

Pendant le **déplacement d'une décoration**, il faut afficher :
- sa **zone d'influence** ;
- les **bonus** qu'elle octroie, au global, pour chaque bâtiment de sa zone.

### F. Interface des animaux (empreintes, bébé paresseux) — **partiel** (lot `interface-animaux`, `1d8deee` intégré : empreintes qui suivent le nombre d'animaux, libellé et image du bébé, fiche 3 de P6 ; **reste : l'achat du bébé depuis l'interface de l'habitat ne marche pas**)

1. Le **nombre d'empreintes** reste **bloqué à 1**, même après l'achat du bébé
   ou l'éclosion : il doit suivre le **nombre d'animaux présents dans l'habitat**.
2. **L'achat du deuxième bébé paresseux** ne marche pas depuis l'interface.
3. Le libellé affiche **« Paresseux »** au lieu de **« Bébé … »**.
4. L'**image** est celle de l'**adulte** au lieu du **bébé** — dans l'interface
   **et** dans la boutique.

### G. Objets non débloqués dans la boutique — **RÉSOLU** (lot `boutique-verrous`, `5d42b0a` : voile bleu, cadenas, titre blanc, bouton vert retiré, animaux bonus de collection masqués ; validé par le propriétaire « a parfaitement réussi »)

Les bâtiments, décorations, etc. **non débloqués** n'ont pas la même interface
que dans l'original : il y a un **voile bleu avec un cadenas** sur leur vignette.
Capture de référence (hors dépôt) : `/tmp/ref-serre-boutique.png`
(original : `/tmp/pi-clipboard-1c2592e9-1a33-4c2c-904c-b49bcc84b20f.png`).

### H. Quêtes et PNJ après la fin du tutoriel

- Les **nouvelles quêtes** ne sont **pas dévoilées** (la suivante n'apparaît pas
  quand la précédente est finie).
- Les **nouveaux animaux PNJ** n'**apparaissent pas** dans le village.

### I. Éclosion : cœurs et pièces

- En **frottant les œufs** pendant l'éclosion, il n'y a **pas de cœurs**.
- Les **pièces ne sont pas en face de leur nombre** (décalage).

### J. Bonus d'une décoration dans son interface — **lot `deco-selection-animaux` : seule partie gardée (bonus de décoration), essai propriétaire à venir**

Quand on **clique sur une décoration** posée, son interface doit afficher son
**bonus en pourcentage**. Capture de référence (hors dépôt) :
`/tmp/ref-deco-bonus.png`
(original : `/tmp/pi-clipboard-56b0e921-9342-4178-803e-475dbe630e77.png`).

À rapprocher du problème **E** (zone d'influence et bonus pendant le
déplacement) : même source (le bonus de la décoration), deux affichages.

### K. Sélectionner en touchant l'entité visible — **retiré (1er janvier) : seul le bonus de décoration (J) est gardé**

Pour **sélectionner une entité** (habitat, décoration, animal…), il ne faut pas
avoir à cliquer **juste en un point précis** : un clic **sur ce qui est visible
d'elle** — son **contour** — doit la sélectionner.

Aujourd'hui la sélection se fait sur une zone ou un point trop étroit
(`hit_animal`, `guide_target_polygon`, `disc_hit`). À rapprocher de **U002**
(picking : comment un clic ouvre la fiche de l'objet) : le test doit suivre
l'**empreinte visible** de l'entité (polygone du sprite, cadre de la ficelle,
ou zone de collision au sol selon la source) et non un point.

### L. Interface complète de tous les animaux — **retiré (1er janvier : l'achat d'un bébé et d'un ami cassé ; le lot L est annulé)**

Le **paresseux** semble être le **seul animal** à avoir son **interface
complète** : il faut que **tous les animaux** aient la leur (nom localisé,
image, statistiques, rendement, boutons, etc. — ce que P6/P7/P30 affichent pour
le paresseux).

À vérifier : les tables `21_001` (animaux) et leurs clés `.LANG`
(`ElementName_Ani_*`), les fiches `19_0xx` du panneau de l'habitat, et le
câblage actuel du client qui ne traite que la première espèce.

### M. Interface « famille réunie » : bonus de pièces — **RÉSOLU** (lot `famille-reunie`, `41f2981` : fiches 8 et 9 de P2, libellé « Récompense » et ligne `MessageFamilyComplete_Info`, validé par le propriétaire)

L'**interface de la famille réunie** (`companion::Reunion`, `19_002`) n'affiche
**pas les chiffres du bonus de pièces** — la ligne de bonus de la famille
complète manque (clés `.LANG` `MessageFamilyComplete_Title`,
`MessageFamilyComplete_Desc` `%s`, `MessageFamilyComplete_Info` `+%d/%s`
présentes dans `22.pak_000`). À décoder : la source du bonus (rendement de la
famille complète) et son affichage dans P30/P9 de la réunion.

### N. Pourcentage de la décoration : couleur et police — **RÉSOLU** (lot `deco-pct-bleu`, `594c788` : ligne peinte en bleu `LABEL_TINT` avec la police `0x51a`, validé par le propriétaire)

Dans l'**interface d'une décoration** (fiche P7), le **pourcentage de bonus**
n'est pas affiché avec la bonne police : il apparaît **blanc** au lieu d'être
**bleu** (la teinte bleue des fiches 9/10 de P7, utilisée pour la ligne
« BONUS +N% »). À vérifier : la police et la couleur exactes de l'original
(`005f28ec`, branche `sVar4 == 2`, `text_layer_tinted`, teinte `LABEL_TINT`)
et corriger l'affichage. Voir problème **J** (le bonus lui-même) et
`research/265-bonus-decoration-fiche.md`.

## État des lots en cours / à lancer

- Restent sur la tranche 1 : **dialogue de Sid** (fenêtre + Sid en bas),
  **Manny et Sid du mauvais côté / pas assez gros**.
- À proposer : A, B, C, E, F, H, I, J, K, L.
