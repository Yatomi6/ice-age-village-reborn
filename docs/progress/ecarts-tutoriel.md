# Tutoriel · Écarts signalés le 30 décembre 2026

**Mise à jour du 30 décembre 2026 :** le propriétaire a contrôlé **M1 et M2**
sur le client (cadenas *Amis* au départ, nursery vide sans œuf) et les a
**validés**. Ils sont retirés du reste à faire. La [refonte](../../research/103-boutique-refonte.md)
limite B1 à la catégorie active. B3, B5 et B6 ont un contrôle privé
sur le paresseux, en attente de comparaison et d’essai propriétaire.

La colonne centrale reprend l’essai du propriétaire. Elle indique quoi
comparer, sans fixer les valeurs à coder.
Chaque correction doit relier le chemin exécuté dans le binaire aux données
du profil et au rendu Rust. Consigner la preuve, le test, le résultat de la
comparaison privée et l’essai propriétaire avant de fermer une ligne.

| ID | Résultat à vérifier sur le parcours neuf | Premier contrôle technique |
|---|---|---|
| V1 | ~~Les animaux marchent dans le village. **Essai 30 déc. : les deux occupants marchent, mais ils traversent les éléments de la carte (habitats, etc.).**~~ **bon (essai du 30 décembre).** | [Deux circuits](../../research/92-marcheurs.md). Vérifier la réactivation après 006cc708, les cases admissibles et le chargement effectif de 46_007. |
| V2 | ~~Les oiseaux volent.~~ **bon (essai du 30 décembre).** | Identifier le créateur, la mise à jour et la couche de dessin. Ne pas présumer qu’ils utilisent le circuit V1. |
| V4 | ~~Les oiseaux ont une **ombre** au sol sous eux.~~ **bon (essai du 31 décembre, lot `v2-ombres-3`).** | Repérer le second dessin (sol) dans `00713b44` et sa planche. |
| V3 | ~~Aucun océan visible au zoom initial du tutoriel.~~ **pas un écart : l'océan est visible dans le jeu original (propriétaire, 30 décembre). Correctif de zoom retiré (revert `0ffc5f7`).** | Comparer carte du profil neuf, [caméra](../../research/91-camera.md) et [couches](../../research/91-couches.md) pendant tout le zoom. Éviter de masquer l’eau globalement. |
| M1 | ~~Amis affiche un cadenas au départ.~~ **validé propriétaire** | [HUD](../../research/79-hud-habitat.md). Remonter au critère de déverrouillage et vérifier aussi l’état débloqué. |
| M2 | ~~La nurserie vide n’affiche aucun œuf.~~ **validé propriétaire** | Distinguer icône et indicateur conditionnel. Vérifier vide puis occupée. |
| B1 | ~~Toutes les sections présentes à cette étape sont visibles, dont nouveautés, animaux et divertissements.~~ **bon (essai du 30 décembre).** | [P19](../../research/92-boutique.md). Résoudre la liste active, son ordre, les libellés et les états de sélection. |
| B2 | ~~Le catalogue affiche tous les animaux attendus au tutoriel.~~ **bon (essai du 30 décembre).** | [Filtrage et tri](../../research/83-p19.md) par 006aea64 et 006afecc. Vérifier la pagination et les emplacements. |
| B3 | ~~Les soldes réels figurent dans la barre supérieure.~~ **bon (essai du 30 décembre).** | [Soldes](../../research/98-soldes.md) visibles sur profil neuf. Contrôler le retour après dépense quand il sera accessible. |
| B4 | ~~Le fond derrière la boutique diffère du village seul.~~ **bon (propriétaire, lot `codex-fond-boutique` : panorama AMZ, dégradé, neige étirée, filtre de `00551f60`).** **Essai du 30 décembre : toujours présent après `22b3d8e`, `b4-eau-animee-4` et `2b49a56`.** | Tracer les passes de dessin autour de P19 et leur ordre. Identifier la couche exacte. Quatre lots sans pixel (`133`→`169`) : la piste restante est la **mesure sur une capture de l'original** (part d'eau, bande de ciel, période du motif, position du panneau), pas une nouvelle lecture du binaire. |
| B5 | ~~Un point d’exclamation surmonte le bouton d’information du paresseux.~~ **bon (essai du 30 décembre).** | [Marqueur](../../research/98-marqueur.md) visible au recto. Vérifier la réouverture de la liste. |
| B7 | ~~La croix de fermeture de la boutique n’est pas correcte au niveau UI.~~ **bon (propriétaire, lot `codex-croix-boutique` : croix découpée au disque, anneau au premier plan, facteur HD de `28_002`).** | Repérer la fiche du bouton dans P19 (19_019), sa frame, son ancrage et son ordre de dessin. |
| B6 | ~~Le bouton d’information retourne chaque carte et présente les statistiques de l’animal correspondant.~~ **bon (essai du 30 décembre).** | [Retournement](../../research/98-b6.md) et retour contrôlés sur le paresseux. Étendre le contrôle aux autres cartes dès B2. |
| H1 | ~~L’emplacement proposé pour l’habitat diffère de la proposition actuelle. **(rejeu du 30 déc. toujours `(8, 3)` : écart ouvert, U034–U036)**~~ **bon (essai du 30 décembre).** | [Recherche de place](../../research/81-marche-placement.md). Rejouer l’occupation et l’ordre de recherche depuis le profil neuf. |
| H2 | ~~La croix d’annulation est indisponible pendant cette pose guidée.~~ **bon (essai du 30 décembre).** | Vérifier séparément visibilité et zone cliquable, puis contrôler la pose libre. |
| H3 | ~~Pendant le tutoriel, on doit pouvoir déplacer l'habitat où l'on veut (choisir la case).~~ **bon (propriétaire, lot `codex-deplacement-batiments`, 1er janvier 2027) : glisser le terrain pour changer la proposition, toucher une autre case, poser et déplacer un objet déjà placé (Déplacer, coche/croix) ; rotation grisée sur la route.** |
| P1 | ~~Le panneau de recherche d’un compagnon affiche la vignette de l’animal.~~ **corrigé (essai du 30 décembre).** | [P6](../../research/88-p6.md). Résoudre le modèle et la frame dans le contexte de la sélection. |
| P2 | ~~Le rendement de l’habitat est affiché.~~ **corrigé (essai du 30 décembre).** | Suivre le calcul, l’unité et le format localisé depuis le modèle vers P6. |
| P3 | ~~Le temps de production est affiché.~~ **corrigé (essai du 30 décembre).** | Identifier l’origine du temps, le format et la fréquence de mise à jour de P6. |
| V5 | ~~~~La **barre supérieure du HUD** (XP, ressources, niveau) doit être visible à un moment du tutoriel : **après l’achat du paresseux**, **après la montée au niveau 2**. (Signalé par le propriétaire le 30 décembre 2026.)~~ **bon (propriétaire, lot `codex-barre-hud`).** | [HUD](../../research/79-hud-habitat.md), `UNKNOWNS` U029 : conditions d’affichage de la barre (`FUN_005e0850`, `FUN_005540c4`, `UI+0xa33`, `UI+0xa36`). Relever les champs du profil qui l’allument et le moment exact de son apparition. |
| V6 | ~~**Sid reste immobile** quand il faut cliquer sur la quête, après le niveau 2. (Signalé par le propriétaire le 30 décembre 2026.)~~ **bon (essai du 30 décembre).** | Le porteur doit rester arrêté pendant la fenêtre de dialogue : voir le relais [quete-bulle-sid-3](relais-quete-bulle-sid-3.md) §« À appliquer » (`herd.activate` relance Sid après `00499958`). |
| V7 | ~~Après le niveau 2, **la caméra ne doit pas bouger** pendant le dialogue entre Sid et Manny. (Signalé par le propriétaire le 30 décembre 2026.)~~ **bon (essai du 30 décembre).** | Vérifier le cadrage appliqué à l’ouverture du dialogue (`004e7784`, `006f611c` → `00499958` et le `FOCUS_LIFT` de `quest.rs`, `640 >> 2`) : la caméra doit rester sur le cadrage courant, seul le dialogue s’ouvre. |

Conserver aussi les contrôles antérieurs de U030 sur l’apparition des
deux occupants, leur orientation, les effets de pose et les raccords du sol.
Le retour du 30 décembre ne valide pas ces points.
