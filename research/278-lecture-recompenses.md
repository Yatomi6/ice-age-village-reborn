# Lecture des quêtes et récompenses du village

* 0073cb08 → 0071f160 → 006c89b0. Le clic vise le porteur de
  l’offre. La présence de Sid dans le second dialogue ne conditionne
  pas les clics ordinaires. P24 précède l’acceptation, P8 suit celle-ci.
* 006cd5c8, appelé depuis 0059a7f4, distingue +52 non nul (portrait,
  01671fe0, animations 31, 32, 33 pour les trois acteurs standard) de
  +52 nul (champ a de 21_003 ou 0x31 si nul). 006cd37c utilise 34_001.
* 006ce860 lit la clé de tâche, son animation +78, sa cible +7c et
  le progrès du statut. La branche ordinaire ne filtre pas selon les
  événements déjà simulés par le client. Voir recherches 176 et 178.
  Dans 21_004, CollectFamily1 combine les événements 9 et 18 sur
  la même entité, Coins1 a sa cible dans c et KungFuScrat1 a deux
  tâches dont une de mini-jeu. Afficher la ligne ne valide pas l’action.
* 005e0850 cas 9, 006cb96c et 0056259c. P9 associe la fin de la
  définition aux gains, une fois par quête. 00565a30 sélectionne les
  valeurs positives. 0165a4dc associe les fiches de 19_009 (fond,
  icône, montant) 10/11/12, 8/13/14, 9/15/16 aux pièces, XP et glands.
  00565af0 décale deux colonnes de la demi-différence des abscisses
  11 et 13. 00577c60, 0057820c et 00578330 via 0061bcbc et
  0061bddc donnent les frames 0, 4 et 10 de 24_000 (00543434).
  Portrait standard selon 0165b5b0. P9 du tutoriel conserve sa suite guidée.

Pour les événements, voir aussi [23](23-quest-rewards.md), notamment
006caac0 (achat), 00710a04 (production), 0070df88 (nourrir) et
006c6428. Pour Coins1, le décodage actuel de 21_004 rectifie le nom de
champ historique de la recherche 23. Le montant cible correspond à c
(+7c, mode f0=2), pas à e. Les statuts commencés et non terminés
restent destinataires des récoltes indépendamment du dernier P8 consulté.
