# Problèmes ouverts — liste unique

Liste consolidée des problèmes signalés par le propriétaire, **sans distinction
de date**. Les deux listes d'origine ([30 décembre](problemes-2026-12-30.md),
[1er janvier](problemes-2027-01-01.md)) restent pour l'historique ; cette page
les remplace.

Règle d'or inchangée : aucune valeur inventée, `UNKNOWNS.md` quand la source
manque.

## Ouverts

Aucun point de la liste du propriétaire n'est ouvert au 2 janvier 2027 : les
cinq derniers signalements sont corrigés et attendent l'essai du propriétaire.

## Corrigés — essai propriétaire en attente (2 janvier 2027)

### C. Monticules de neige — MVP livré

Les **amas de neige** interactifs sont implémentés : spawn sur les parcelles
ouvertes (plafond 10, intervalles et croissance lus dans `21_000`, gate niveau
joueur ≥ 3, hors pause/panneau/tutoriel), dessin `46_001` (tailles 1–3,
dissipation), tap avec pièces/gland, incrément de la quête type 20 et retrait.
L'entrée QA « Amas de neige » du menu debug (`F1`, onglet Progression) permet
de les poser pour l'essai. Limites : U101, U102. Note :
[relais-monticules-neige](relais-monticules-neige.md).

### E. Déplacement des décorations : zone et bonus — corrigé

Pendant le **déplacement d'une décoration**, la **zone d'influence** (empreinte
+ 3 tuiles, `#29adff` alpha 0,2 en 5 passes) et les **bulles de bonus**
`MessageBuilding_Bonus` (police `1_001`, ombre) s'affichent au-dessus de chaque
bâtiment receveur, avec le bonus cumulé à la position proposée ; la pose depuis
boutique/inventaire suit le même chemin. La transposition de `bonus_for` sur
les décors non carrés est corrigée. Limites : U100. Note :
[relais-deco-zone-bonus](relais-deco-zone-bonus.md).

### 13. Fenêtre de dialogue de Sid — corrigée

La bulle P55 `QuestGiver` utilise la règle de hauteur de `00619f8c` (ligne
comptée en plus, marge 30), garde le centre mesuré 227/640, rattache sa queue et
ne mord plus la flèche orange (plafond −75 u). Le texte anglais retrouve ses
3 lignes. Limites : U104. Note :
[relais-sid-dialogue-haut](relais-sid-dialogue-haut.md).

### 15. Fenêtre bleue « vie de famille » — corrigée

La taille de P24 (`19_024`, `28_002` au profil HD 1,33) est vérifiée par test ;
le **voile plein écran blanc alpha `0x66`** de `005f68d0`/`FUN_00740224` est
posé avant les fiches de P24 et P8. Limites : U103. Note :
[relais-fenetre-famille](relais-fenetre-famille.md).

### O. Renommage du village après le tutoriel — corrigé

Le panneau `0x33` est repeint au profil HD (cadre `28_002`, champ), avec la
croix disque `f70`/`f71` dans l'anneau, le titre `1_000` et le bouton
`MainContinue` en `1_003`, un champ aligné à gauche avec curseur et sélection,
la répétition clavier, Ctrl+C/V/X, et Échap qui annule. Limites : U099. Note :
[relais-renommage-ui](relais-renommage-ui.md).

## Fermés (validés par le propriétaire)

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
