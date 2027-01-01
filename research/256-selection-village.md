# 256 — Sélection, clic et récolte en village

Complément à [254](254-deplacement-batiments.md). Dump et ARM64 privés.

- 004ad228/328 et 004ad490/5b8 utilisent le point touché. Le geste
  de pose suit donc le déplacement du pointeur dans le monde, avec
  conservation du point de prise à la souris. Seul le panoramique du
  village libre soustrait ce déplacement au centre. 006f0d04 corrige
  aussi le débordement horizontal du groupe de commandes.
- Pour la souris, l’appui et la levée doivent viser le même bouton de
  pose (006642c0, voir [128](128-h2-croix.md)). L’égalité stricte des
  coordonnées était une contrainte du client. Sur P6 et P7, le mot 20
  des boutons de 19_006 et 19_007 donne la frame appuyée de 28_000
  (comme en [157](157-b7-croix.md)). En village libre la croix répond
  aussi sur son carré visible, déterminé par les bounds de la frame.
- 00710858–0071089c (P6 ou P7) et 007142c8–007142e8 (P7) comparent
  l’objet à UI+710 et appellent 0073de04. Sur le village standard
  (+11fe8 nul), huit dessins du corps teinté aux composantes flottantes
  3e23d70a, 3f2d9168, 3f800000, décalés de deux fois le zoom par axe,
  diagonales puis axes. 0073f140 modes 4 puis 1, même mélange alpha.
- 00714820, 0071490c–007149fc puis 0065c1ac projettent le losange de
  pose valide en 29adff, alpha tronqué de 0,5 × 255, sous les flèches.
- 0070f1f4 état 2 et 0073dba0 déterminent la disponibilité. Au clic
  libre sur une production prête, priorité à 00710a04 sur l’ouverture
  de fiche. Paiement et XP selon [24 §3.4](24-economy.md), profil sans
  VIP, étapes du premier habitat jusqu’au premier bébé. 0073d19c
  relance le seul minuteur de l’objet récolté, voir [235](235-collecte-attraction.md).
