# 208 — montée de niveau (0xb) : mesure sur la capture du propriétaire

**Source (hors dépôt)** : `/tmp/pi-clipboard-7a5d70b3-2ebe-4644-8e81-99b7a28f09a2.png`,
1914 × 1048. Zone utile `x 25..1888` → **1863 × 1048**, rapport 16:9 (bords =
cadre Waydroid, `-fuzz 8% -trim` donne `1863x1048+25+0`). Mesure par masques de
couleur + composantes connexes (ImageMagick `-connected-components` puis
parcours des pixels bruts en Python), fractions de la zone utile, ± 0,3 % (± 5 px).

| Grandeur | Modèle (`research/162`, 167) | **Mesuré** |
|---|---|---|
| boîte du panneau (bordure blanche) | 783 × 591 centré | `x 230..1684`, `y 364..1016` → **1455 × 652** |
| part de l'écran couverte | 81,56 % × 92,34 % | **78,05 % × 62,21 %** |
| ancrage vertical | centré (marges 24 / 25 px) | **haut à 34,73 %**, ancré en bas |
| mot `LEVEL` (orange `235,178,89`) | fiche 4, `36_004` | `x 565..1127`, `y 217..335` (glyphes), contour blanc à ±15 px |
| chiffres du niveau | fiches 5–7 | `x 1248..1349`, `y 218..335` (le `2`) |
| planche | `28_002` 183 | non identifiable seule : 5 cartes blanches `178 × 166`, `x 466..636` puis pas de 202 px, `y 643..809` |
| bouton `CONTINUE` (vert) | `28_000` 27, `168 × 71` | **`396 × 105`**, `x 757..1152`, `y 879..983` |
| étincelles | 11 fiches `24_001`, crème | **2** blanches à 4 branches : `80 × 108` (255,400)–(335,508) et `58 × 94` (621,723)–(679,817) |
| **élément bleu** | « aucun dans `19_011` » | **oui** : intérieur du panneau `(65,162,223)` sur **1424 × 605** (`x 245..1668`, `y 398..1002`), + étoiles bleues plein écran en fond |

Autres mesures : titre centré (`(28,99 + 71,07)/2 = 50,03 %`) ; `CONTINUE`
centré (`49,89 %`) ; textes blancs `You're really good at this!` (`y 440..514`)
et `Unlocked` (`y 599..639`) ; `x1` / `x60` sous les deux premières cartes.

**Conclusion** : la mesure **contredit** le modèle sur la hauteur du panneau
(−30 points), sur son ancrage et sur le bleu. Le fond `30_001` étiré
(`783/960 × 591/640`) n'est donc pas ce que l'on voit. Rien n'est réécrit au-delà
de la mesure : `level_up.rs` porte les constantes `MEASURED_*` et deux tests
déterministes ; l'émetteur du fond bleu, celui de la bordure blanche et la
frame de la planche restent des inconnues.
