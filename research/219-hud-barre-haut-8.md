# 219 — Barre du HUD : boîtes mesurées par masque de couleur, `619 / 800` confirmés

- **Méthode** : la référence hors dépôt (`screenshot-2026-12-30_22-48-26-waydroid.png`)
  fait exactement 1455 × 110 px (c'est déjà la découpe de la barre, pas un
  écran 1863 × 1048) ; `unit = 1048/640 = 1,6375` px par unité. Boîtes obtenues
  par **masque de couleur** sur les pixels bruts (`magick … rgb:`, composantes
  connexes 8-connexes), pas par transitions d'une ligne : vert `g−r>40 ∧ g−b>40`
  (boutons « + »), bleu `b>170 ∧ b−r>60` (plaques), or `r−b>80` (pièce, gland).
- **Boîtes mesurées → unités (÷ 1,6375)** : étoile de niveau `x 0…90, y 0…70`
  → 0…55 / 0…43 ; corps bleu de la plaque nom `x 32…364, y 7…75`
  → 20…222 / 4…46 ; disque d'avatar `x 698…803, y 0…104` → 426…490 (l. **65**) ;
  barre pièces `x 889…1116, y 18…68` → 543…682 / 11…42 ; barre glands
  `x 1200…1401, y 18…68` → 733…856 / 11…42 ; boutons « + » `24_004` 45
  `x 1102…1154` et `1387…1439, y 17…69` → 53 px = **32,4 u** (frame 33 × 34 :
  échelle 1,0 confirmée sur un troisième élément), centres **689** et **863** ;
  pièce `x 839…896, y 13…76` → 512…547 / 8…46 ; gland `x 1156…1191`
  → 706…727.
- **Les positions de table sont justes** : les corps mesurés tombent **dans**
  les frames avec leurs marges transparentes — plaque 269 (7, 0) 232 × 57 :
  corps 20…222 / 4…46 (marges 13 / 17 u et 4 / 11 u) ; fond 3 (683, 0),
  bounds (−219, 0, 428, 57) → 464…892, pièce et glands mesurés 512…879 ;
  montants 59/60 (`bar_amount_center`) 619 / 800, texte clair mesuré
  **623 / 794** (± 4 u). Le relevé « 608 / 792 » de research/211 visait le
  fond bleu des barres-monnaie (612 / 794 u), pas le texte : **il est
  infirmé**. Aucun décalage par fiche cherché dans `word[26]` / `word[10]` /
  `delta` / groupe `103` n'existe : rien à corriger, `bar_amount_center` est
  conforme. Test `the_top_bar_amount_centers_match_the_reference`.
- **U052 (module vs bounds), lu dans le dump** : `FUN_0078bf34` (0x0078bf34)
  n'est qu'un thunk de 8 octets vers `FUN_0078bf88` (0x0078bf88, 529 lignes,
  dispatcheur de modules). `FUN_0078bdb4` (0x0078bdb4, 44 lignes) calcule
  `param_3 = bounds − *(float*)(sprite+0x254) · module_w · param_5` (et idem
  en y avec `module_h`, `param_6`), lit `module_w`/`module_h` dans les tables
  de frame `+0x108`/`+0x110` (octets) ou `+0x60`/`+0x68` (mots) selon
  `+0x2c2 bit 2`, puis applique le **signe** de cet écart selon `param_11`
  bits 0/1 : **les bounds servent à l'alignement**, la taille transmise est
  `module · scale`. La mise à l'échelle éventuelle du module vers les bounds
  se ferait donc dans `FUN_0078bf88` (aucune lecture de ce corps ce lot :
  budget d'appels épuisé) → **U052 reste ouvert côté source**.
- **Ce que la mesure impose, elle** : `24_004` frame 464 a un module de
  46 × 48 dans des bounds de 66 × 66 ; le disque de la référence mesure
  **65 u** (106 px, ± 1 u) = les **bounds** (66 u), ni le module (46 u = 75 px)
  ni l'image d'avatar `42_003` 0 (72 u = 118 px). Le peintre d'origine étire
  donc le module aux bounds pour cette frame ; le client peint aujourd'hui le
  module à 46 × 48 (U052 ouvert). Prochain lot : lire `FUN_0078bf88` sur le
  rect de destination, puis exposer `module` / `bounds` de la frame au
  peintre de la barre. Aucune taille inventée ce lot.
