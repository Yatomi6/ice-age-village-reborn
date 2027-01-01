# Problèmes ouverts — liste unique

Liste consolidée des problèmes signalés par le propriétaire, **sans distinction
de date**. Les deux listes d'origine ([30 décembre](problemes-2026-12-30.md),
[1er janvier](problemes-2027-01-01.md)) restent pour l'historique ; cette page
les remplace.

Règle d'or inchangée : aucune valeur inventée, `UNKNOWNS.md` quand la source
manque.

## Ouverts

### C. Monticules de neige

Les **monticules de neige** du village ne sont pas là (manquent à l'image).

### E. Déplacement des décorations : zone et bonus

Pendant le **déplacement d'une décoration**, il faut afficher :
- sa **zone d'influence** ;
- les **bonus** qu'elle octroie, au global, pour chaque bâtiment de sa zone.

### 13. Fenêtre de dialogue de Sid trop basse

La fenêtre de dialogue de Sid (« Viens qu'on connecte nos cerveaux… ») est
**mal positionnée** : elle doit être plus **haut**.

### 15. Fenêtre bleue « vie de famille »

Elle n'est **pas assez grande**, et le fond doit être **un peu grisé** à ce
moment-là.

### O. Renommage du village après le tutoriel : interface

L'**interface de changement de nom du village** (panneau `0x33`, `19_051`) qui
s'ouvre **après le tutoriel** n'est **pas bien faite** : rendu et ergonomie à
reprendre (cadre, champs, textes, boutons), d'après l'original.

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
| **Boutons GO** des quêtes + affichage de la quête du tutoriel | prompt `codex-quetes-go` |
| **Kung Fu Scrat** : jetons, interfaces, mini-jeu | prompt `codex-kung-fu-scrat` |
| **Grands contenus** : bateau pirate, onglet Amis, Dino World | prompt `codex-grands-contenus` |
| **Dino World** U091–U094 : scène, bascule, sauvegarde, Buck, quêtes | prompt `codex-dino-world-3` |
| **Boutique d'événement** (**U085**) : 36 animaux 2015 invisibles | à décoder |

## Inconnues ouvertes principales

**U085** (boutique d'événement), **U091–U094** (Dino World), **U095–U097**
(cinématiques), **U081/U082** (DLC, schéma 3.4.0), **U084** (3ᵉ solde), **U077 /
U078** (vignette, prix), **U080**.
