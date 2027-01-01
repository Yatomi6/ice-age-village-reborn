# 261 — Production des attractions sélectionnées

Le panneau 7 de 19_007 est dispatché par 0055e9c4, table 01659640
entrée 7, vers 005627dc. 00565854 retranche 7 à la fiche et indexe
0165a560. Vérification du chemin ordinaire du monde glace en ARM64.

- Fiche 9, 0056ecf0 exclut le type 2. Pour le type 1, 00592010
  mène à 005a4780 (icône 182), 005a4794 puis 005a8da4 (slot +100).
  005a8dcc–005a8e04 ajoute la part entière du bonus +27c. 005a90d4
  réutilise le gabarit 016607c6 de P6 et 005a9114 formate le nombre
  avec 00730534. 005aea54 mène à 005b7a0c–74, police 51f, palette
  1, centrage 3, opacité 255.
- Fiche 10, 0056ee2c–58 appelle 0061a748 avec la palette 1 comme
  005733e4 pour P6. Le temps restant de 0073dba0 est celui de
  l'objet choisi. Sa récolte remet à jour son origine (0073d19c).
- La fiche 11 est réservée au type 2 (0056ee60). Ne pas afficher
  les données d'une attraction sur une décoration.

Voir [98](98-compagnon-p6.md) et [235](235-collecte-attraction.md)
pour les gabarits et l'horloge, [238](238-decorations-bonus.md)
pour le bonus local. L'option de test d'XP demandée par le propriétaire
est extérieure aux tables de rendement. Elle ne modifie ni les seuils
ni la récompense en pièces.
