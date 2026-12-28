# 75 — Audit des projets Ghidra et des dossiers UI

28 décembre 2026, base `e4bd6c2a55e3462c01c44aa3d20432cee1b05287`. Ce document sert de point d’entrée pour les agents sans installation de Ghidra. Il sépare les vérifications de provenance effectuées aujourd’hui des conclusions historiques. Aucune nouvelle fonction du jeu n’a été décompilée pendant cet audit.

## Provenance contrôlée

Chaque projet a été copié séparément dans un espace temporaire privé et ouvert avec Ghidra 12.2 en lecture seule, analyse automatique désactivée. Le contrôle a lu les métadonnées du programme, sans modifier les originaux. Chaque résultat final a été vérifié sur la ligne de sortie du script et sur l’absence d’erreur. Les premiers essais C27, C31 et C33 ont été relancés après correction d’un appel à l’API de métadonnées.

Les 16 projets indiquent le même SHA-256 que le fichier local vérifié, la même architecture AArch64, la même base et 25 blocs mémoire. Les notes 26, 32, 64, 66, 71 et 73 citent cette même empreinte. Celle citée dans la note 68 concerne l’archive de ressources 19. Sa concordance avec le fichier local a été vérifiée séparément.

| Copies | Fonctions répertoriées par Ghidra |
|---|---:|
| b2, c31, c33, e4, e7, i1, k1, n1, n1b, r1 | 58 515 |
| c27, c31_s1 | 58 516 |
| c19 | 58 524 |
| c23 | 58 525 |
| c33_s1 | 58 530 |
| c21 | 58 535 |

Les bases ont des états d’analyse différents. Un décompte supérieur ne permet pas de choisir le dossier le plus fiable. Les résultats portent sur l’identité enregistrée du programme et la lisibilité des projets. Ils ne certifient ni la validité de chaque annotation ni la couverture fonctionnelle d’un écran.

## Lecture des dossiers

| Domaine | Documents à consulter ensemble | Limite de la preuve |
|---|---|---|
| Routes et variantes | [Carte C21](64-ui-panneaux.md), [socle](65-ui-socle.md), [C72](../docs/archive/progress/ui-c72.md), [C73](../docs/archive/progress/ui-c73.md), [C74](../docs/archive/progress/ui-c74.md) | Un numéro de panneau ne correspond pas nécessairement à un écran autonome. Une entrée sans dessin propre peut utiliser une vue partagée. |
| Géométrie, textes, atlas | [Format](05-bsprite-v5.md), [glyphes](25-glyph-mapping.md), [rendu](32-rendu-animations.md), [composition](37-reborn-render.md) | Le format du fichier ne fournit pas la police choisie, les contraintes ou l’ordre des couches de toutes les vues. |
| HUD et pause | [HUD](68-hud-1to1.md), [menu](66-panneau-ui.md), [bilan SRC04](../docs/archive/progress/ui-src04.md) | Les ressources non identifiées, les métriques et les durées provisoires gardent leur statut. |
| Boutique et animaux | [Catalogue et stock](33-boutique-inventaire.md), [P13](71-panneau-p13.md), [animaux](19-vip-animal-tiers-npcs.md) | P13 documente notamment des éléments d’inventaire et de collections. Il ne valide pas toute la navigation par catégories de C40 ni les poses individuelles des animaux. |
| Village et animations | [Règles](26-village-rules.md), [familles](29-familles-elevage.md), [animation](32-rendu-animations.md) | La lecture d’une séquence et la sélection de l’action d’un habitant sont deux questions distinctes. Les couches et la caméra dynamique restent partiellement documentées. |
| Nurserie | [P30](73-panneau-p30.md), [arbitrage C34](74-p30-preparation.md), [C46](../docs/archive/progress/ui-c46.md) | Le contenu documenté de P30 relève de la nurserie et de l’éclosion. L’association exacte des états métier et des vues reste partielle. |
| Collections et inventaire | [Données](14-collections.md), [progression](31-collections-evenements.md), [P13](71-panneau-p13.md), [C43](../docs/archive/progress/ui-c43.md) | Écarter P30 comme preuve de la galerie. La route exacte entre P13, P19 et P30 reste ouverte. Ne pas déplacer un écran sur le seul nom d’une entrée. |
| Amis et visites | [C21 §4](64-ui-panneaux.md), [socle](65-ui-socle.md) | Destination sociale indéterminée. La redirection locale vers les succès ne prouve aucune équivalence. Données de test fictives uniquement. |
| Quêtes et tutoriel | [Quêtes](12-quests.md), [dialogues](38-dialogues-quetes.md), [revue du client](../docs/archive/progress/ui-correctifs.md) | L’origine des textes ne prouve pas l’ordre des étapes. La fenêtre initiale du client relève du tutoriel. |
| Autres écrans | [Mini-jeux](28-mini-jeux-dino.md), [événements](31-collections-evenements.md), [C72](../docs/archive/progress/ui-c72.md) | Les rôles identifiés ne prouvent pas la disponibilité de services, de contenus ou de variantes sur la plateforme courante. |

## Couverture documentaire de la carte

La carte 64 contient 116 identifiants distincts de 0 à 115. Le total est un inventaire de lignes. Les 113 entrées de l’archive 19 décrivent un autre ensemble. Aucun rapprochement automatique par ordinal.

| Complément au dossier C21 | Nombre | Identifiants concernés |
|---|---:|---|
| Dossiers détaillés 68, 66, 71 et 73 | 4 | 0, 12, 13, 30 |
| Rapport [C72](../docs/archive/progress/ui-c72.md) | 10 | 3, 5, 8, 11, 29, 35, 36, 80, 104, 111 |
| Rapport [C73](../docs/archive/progress/ui-c73.md) | 11 | 92, 93, 94, 95, 96, 100, 101, 102, 106, 107, 110 |
| Rapport [C74](../docs/archive/progress/ui-c74.md) | 21 | 15, 16, 31, 32, 38, 50, 54, 65, 66, 67, 71, 72, 73, 74, 75, 76, 77, 81, 87, 97, 105 |
| Carte générale, sans l’un des compléments ci-dessus | 70 | 1, 2, 4, 6, 7, 9, 10, 14, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 33, 34, 37, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 68, 69, 70, 78, 79, 82, 83, 84, 85, 86, 88, 89, 90, 91, 98, 99, 103, 108, 109, 112, 113, 114, 115 |

Le classement est obtenu par union des identifiants des tableaux C72, C73 et C74 après suppression des doublons, puis rapprochement des quatre dossiers détaillés. Il indique où lire la suite. Il ne mesure pas un taux de complétion. Les numéros restants peuvent avoir des mentions dans d’autres notes.

## Règle de transmission

Les agents de la [file UI](../docs/archive/progress/board.md) disposent de ces synthèses dans Git. Ils peuvent vérifier le comportement du client et les ressources locales fournies sans ouvrir Ghidra ni comparer des captures. Une donnée absente, une contradiction et un choix du client sont trois situations distinctes. Si la preuve manque, isoler la conclusion non démontrée et poursuivre les contrôles indépendants. Aucun dossier ici ne certifie une identité visuelle globale.
