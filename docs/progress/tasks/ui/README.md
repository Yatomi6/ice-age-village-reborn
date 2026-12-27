# Interface du client Rust · file de travail C34–C80

Transmettre **un fichier Cxx.md entier par modèle** avec accès au dépôt local. Chaque fichier indique le résultat, les cas de recette, les sources, les chemins réservés, la branche et la remise. Les modèles n’ont besoin d’aucun historique de discussion. Le [coordinateur](COORDINATION.md) est le seul à attribuer et intégrer. Les fiches décrivent du travail à faire.

## Reprise du 28 décembre

Suivre [le tableau](../../board.md) et les fiches R01–R06 et RG1 en tête de file. [Diagnostic et critères de recette](../../ui-revue.md). Conserver les attributions en cours.

## Ordre initial C34–C80 (historique)

1. Confier [C35](C35.md) à la personne chargée des références, [C36](C36.md) à celle chargée du client. [C34](C34.md) est la tâche Collections déjà ouverte, à attribuer une seule fois.
2. Après C36, [C37](C37.md) stabilise les composants. Prioriser ensuite [le HUD](C38.md), [le menu](C39.md), [la boutique](C40.md), [les collections](C43.md) et [la nurserie](C46.md) selon les prérequis. Les enquêtes C72–C74 peuvent démarrer dès C35.
3. Attribuer tous les autres lots selon la table. Ne pas exécuter simultanément deux fiches qui écrivent le même fichier. C76 et C77 doivent être réexaminées sur la dernière version avant C78.
4. Exiger une recette distincte [Linux](C78.md) et [Android](C79.md) avant [le bilan](C80.md). L’absence de matériel ou de référence se consigne comme limite.

## Lire la couverture

Les numéros P proviennent de la carte C21. Les numéros de capture viennent de l’inventaire du 26 décembre. Chaque numéro a un responsable principal. Il peut aussi être utilisé par les autres lots pour leurs parcours transversaux. Les lacunes, alias et variantes restent à instruire, y compris les écrans sans numéro. La couverture du plan ne mesure pas la conformité du client.

| Fiche | Objet | Type | Prérequis | P | Captures |
|---|---|---|---|---|---|
| [C34](C34.md) | Préparation des collections | audit | C21, C28, C33 | — | — |
| [C35](C35.md) | Références et scénarios reproductibles | audit | C21, C29, C30 | — | — |
| [C36](C36.md) | Navigation, pile de fenêtres et saisie | client | C22 | — | — |
| [C37](C37.md) | Composants, images et typographie | client | C36 | — | — |
| [C38](C38.md) | HUD du village et raccourcis | client | C28, C29, C35, C37 | 0 | 1, 3, 5, 21 |
| [C39](C39.md) | Pause et reprise | client | C30, C37 | 12 | — |
| [C40](C40.md) | Boutique et navigation du catalogue | client | C31, C32, C37 | 13 | 6, 7, 8, 9 |
| [C41](C41.md) | Confirmation et achat en monnaie virtuelle | client | C40 | 43, 112 | — |
| [C42](C42.md) | Inventaire, rangement et vente | client | C37 | 21, 33 | 15 |
| [C43](C43.md) | Collections et progression | client | C33, C34, C37 | 30 | 16 |
| [C44](C44.md) | Complétion et réception des récompenses | client | C43 | 23, 37, 70 | — |
| [C45](C45.md) | Succès, niveaux et déblocages | client | C25, C37 | — | — |
| [C46](C46.md) | Nurserie et incubation | client | C37 | 4, 19 | 10, 11, 12, 13 |
| [C47](C47.md) | Éclosion et famille complète | client | C46 | 2 | 14 |
| [C48](C48.md) | Entités, habitats et améliorations | client | C38 | 6, 109 | 2 |
| [C49](C49.md) | Décors, placement et édition | client | C42, C48 | 7 | — |
| [C50](C50.md) | Collecte et indicateurs du monde | client | C48 | 85, 86 | — |
| [C51](C51.md) | Extensions et changement de monde | client | C38, C41 | 20, 78 | 24, 25 |
| [C52](C52.md) | Arbre central, projets et bâtiments spéciaux | client | C48 | 10, 47 | — |
| [C53](C53.md) | Journal des quêtes et guidage | client | C37 | — | — |
| [C54](C54.md) | Dialogues de quête et remise | client | C53 | 9, 24 | 4, 22, 23 |
| [C55](C55.md) | Tutoriel et première session | client | C38, C40, C46, C53 | — | — |
| [C56](C56.md) | Démarrage, chargement et erreurs | client | C37 | 1, 39, 42, 53, 62 | 20 |
| [C57](C57.md) | Paramètres et langues | client | C39 | 27, 46 | — |
| [C58](C58.md) | Aide, crédits, support et notices | client | C39 | 25, 26, 34, 91, 108, 114, 115 | — |
| [C59](C59.md) | Alertes et confirmations génériques | client | C37 | 17, 40, 49, 55, 79 | — |
| [C60](C60.md) | Variantes de fenêtres partagées | audit | C35, C59 | 41, 44, 58 | — |
| [C61](C61.md) | Bonus quotidien, calendrier et événements | client | C37 | 22 | — |
| [C62](C62.md) | Statut VIP | client | C37 | 103 | 17 |
| [C63](C63.md) | Catalogue d’offres et achats externes | client | C62 | 90 | 18, 19 |
| [C64](C64.md) | Identité et statut du village | client | C38 | 51 | — |
| [C65](C65.md) | Carte, communauté et visites | client | C38, C64 | 18, 57 | 28 |
| [C66](C66.md) | Messagerie et connexion sociale | client | C65 | 28, 45, 82, 83 | — |
| [C67](C67.md) | Conflits de sauvegarde et restauration | client | C56, C59 | 59, 60, 61, 63, 64 | — |
| [C68](C68.md) | Consentement et restrictions | client | C56, C59 | 14, 98, 99, 113 | — |
| [C69](C69.md) | Cinéma et contenus optionnels | client | C59 | 56, 84 | — |
| [C70](C70.md) | Accès aux mini-jeux et règles | client | C37 | 48, 88 | 26, 27 |
| [C71](C71.md) | Mini-jeux, pause, résultats et records | client | C70 | 52, 68, 69, 89 | — |
| [C72](C72.md) | Panneaux de rôle incertain | audit | C35 | 3, 5, 8, 11, 29, 35, 36, 80, 104, 111 | — |
| [C73](C73.md) | Rendus délégués et alias | audit | C35 | 92, 93, 94, 95, 96, 100, 101, 102, 106, 107, 110 | — |
| [C74](C74.md) | Identifiants sans dessin propre | audit | C35 | 15, 16, 31, 32, 38, 50, 54, 65, 66, 67, 71, 72, 73, 74, 75, 76, 77, 81, 87, 97, 105 | — |
| [C75](C75.md) | Transitions, superpositions et retours sensoriels | client | C38, C39, C59 | — | — |
| [C76](C76.md) | Audit multilingue et formats | audit | C35, C37, C57 | — | — |
| [C77](C77.md) | Contrôle des lacunes et corrections complémentaires | audit | C60, C72, C73, C74 | — | — |
| [C78](C78.md) | Recette Linux et profils de rendu | audit | C34 à C77 et leurs fiches filles | — | — |
| [C79](C79.md) | Recette Android ARM64 | audit | C78 | — | — |
| [C80](C80.md) | Bilan de couverture et décision de livraison | audit | C78, C79 | — | — |
