# 171 — mesure de la montée de niveau (0xb) sur les captures

- **Recherche** : aucune capture du panneau `0xb` n'existe. Les 28 PNG du 26 décembre
  (`screenshots/` à la racine du dépôt principal, 1168 × 730, fenêtre entière) montrent :
  village, boutique, `SHOP`/`Animals`/`Furniture`, nurserie (4 états), inventaire,
  collections, panneau `VIP`, boutique de pièces, « CRYSTALS ARE A MOTH'S BEST FRIEND »,
  carte du monde, publicités, « Kung Fu Server », « SLICE PIRANHAS! ». **Aucun écran de
  montée de niveau.**
- **Protocole de recherche** (reproductible, hors dépôt) : balayage des 280 PNG de
  `~/Pictures/Screenshots/` et des 28 de `screenshots/`, comptage ImageMagick des pixels
  orange `(235,178,89)` puis crème `(229,220,190)` et bleu `(65,162,223)` sur une planche
  réduite 160 × 100. Classement puis planche-contact 4 × 7 relue visuellement : les seuls
  gros blocs orange sont le panneau `VIP` et les fiches `SHOP`, pas un cadre crème à bord
  noir.
- **Conséquence** : la consigne « mesure le panneau 0xb » est **impossible** aussi
  longtemps que l'original n'est pas capturé à cet écran. Rien n'est codé : ni le fond
  `30_001` (783 × 591, marges 24/25 px), ni les étincelles `24_001`, ni le mot `LEVEL`
  orange, ni le bouton `CONTINUE` ne gagnent de valeur mesurée.
- **Ce qu'il faut produire pour débloquer le lot** : une capture de l'original (émulateur,
  jeu APK) au moment exact où le panneau `0xb` est ouvert — 1 capture suffit, idéalement en
  960 × 600 — puis relancer la même mesure (boîte du panneau, part d'écran couverte, boîtes
  `LEVEL`, chiffres, planche, `CONTINUE`, étincelles, **et tout élément bleu**).
- **Question ouverte déjà inscrite au lot 3** : les étoiles bleues `(65,162,223)` /
  `(114,191,245)` n'ont aucun émetteur trouvé dans le dump (six recherches négatives) ; la
  capture devra dire si elles existent vraiment à l'écran, ce qui trancherait entre
  « modèle incomplet » et « éléments jamais émis ».
