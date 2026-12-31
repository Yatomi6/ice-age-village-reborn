# 239 — Chargement : viewport 1863, police Roboto, plaque et ombre

Référence propriétaire hors dépôt :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-31_19-23-47-waydroid.png`,
1914×1048. Mesures au pixel sur la capture et sur **notre** rendu hors écran
(`demarrage_capture`, window 1863×1048).

## 1. Le dénominateur est 1863, pas 1914

- La capture porte **deux bandes noires** : x 0→24 et 1889→1913 (vérifié sur la
  ligne y 700 : `(0,0,0)` sur tout le bord). La zone de jeu réelle est
  **x 25→1888 = 1863 px**, la même que le bloc studios (research/179).
- Preuve : la plaque et la barre y sont centrées au pixel — centres 931 et
  931,5 pour un viewport centré à 931,5. Rapporter les fractions à 1914
  rétrécissait **tout** de 2,7 %.
- Une fenêtre 1280×720 a exactement le rapport de l'original (1,7777) : les
  fractions en largeur suffisent, et `loading_bg.png` étiré au viewport colle à
  la capture à **3,9/255 d'erreur moyenne** (zone 400×200 en haut de page).

## 2. Le fond : `loading_bg.png` seul, aucun voile plein écran

`data_downloader_background.9.png` (1024×577, opaque, centre bleu 71,141,192)
n'est **pas** peint : la capture égale le fond à 3,9/255 près. Le tirage plein
écran de ce 9-patch est supprimé.

## 3. La police : Roboto (police système Android)

- `loadingbg.xml` (AXML décodé) : la racine est un `LinearLayout`, l'enfant un
  **`TextView`** (`textSize` 12 sp, `textColor` -1 = blanc, `gravity` 81,
  `padding` 8 dp, `layout_marginBottom` 8 dp) puis un `ProgressBar`. Un
  `TextView` Android se dessine avec `sans-serif` = **Roboto**.
- L'APK ne contient **aucun TTF** ; le cache ne porte que
  `fonts/glyph-map.json` (glyphes bitmap 1_000/1_001, autres écrans). Le lot -2
  dessinait donc avec la police par défaut de macroquad =
  **`ProggyClean.ttf`** (monospace 8×8, `macroquad-0.4.16/src/ProggyClean.ttf`) :
  texte trop large, trop maigre, lettres monospacées.
- Source de la police : le **système Android de l'appareil de l'essai**,
  `/var/lib/waydroid/rootfs/system/fonts/Roboto-Regular.ttf` (2 372 548 o),
  copiée dans le cache local en `fonts/Roboto-Regular.ttf` et chargée par
  `load_ttf_font_from_bytes`. Absente : le texte n'est pas dessiné (pas de
  police de repli inventée, U070).
- Mesures après correction : texte **x 498→1384 (887 px)** contre 493→1384
  (892 px) sur la capture — 5 px d'écart (0,6 %) ; **capitale 14 px** de part et
  d'autre ; ligne de base à 966. Les formes sont les mêmes.

## 4. Plaque et ombre

- **Plaque** sombre derrière le texte : x 479→1383, y 932→984 du viewport =
  **905 × 53 px**, centrée, à 63 px du bas. Teinte et alpha obtenus par
  régression linéaire de la capture sur `loading_bg.png` agrandi : la sortie
  vaut 0,41 × fond + (28,7 | 40,8 | 41,7) → **alpha 0,59**, teinte
  **(49, 69, 71)**.
- **Ombre** du texte, lue dans `loadingbg.xml` : `shadowColor` = -16724737 =
  **#FF00CCFF** (cyan), `shadowDx` = 1,0, `shadowDy` = 1,0, `shadowRadius` =
  2,0. macroquad n'a pas de flou : rayon approché par 16 copies du texte sur un
  cercle de 2 px à alpha 0,02 (cumul ≈ 0,25 au centre ; la capture donne ~0,15
  sur un pixel d'ombre).

## 5. Tableau comparatif final (fenêtre 1863×1048 = viewport de l'original)

| Élément | Référence | Chez nous | Écart |
|---|---|---|---|
| Barre (x) | 509→1352 (844 px) | 509→1352 (844 px) | 0 |
| Barre (y) | 999→1020 (22 px) | 999→1020 (22 px) | 0 |
| Plaque | x 479→1382, y 932→984 | x 479→1383, y 932→984 | ≤ 1 px |
| Texte (ligne) | x 493→1384 (892 px) | x 498→1384 (887 px) | 5 px (0,6 %) |
| Capitale « P » | y 952→965 (14 px) | y 952→965 (14 px) | 0 |
| Ligne de base | 966 | 966 | 0 |
| Logo (encre) | x 1219→1547, y 117→469 | x 1219→1547, y 117→469 | ≤ 2 px |

## 6. Le logo « Ice Age Village » du coin haut droit

- La capture porte en haut à droite le logo du jeu, absent de notre rendu.
  Son encre y mesure x 1219→1547 (329 px) et y 117→469 (353 px) du viewport,
  détectée par différence avec `loading_bg.png`.
- L'asset est **`res/drawable/game_name_en.png` de l'APK** (188 × 204, encre
  185 × 201 à +2+2) — la variante suit la langue du device
  (`game_name_fr.png`, …) ; la capture est en anglais, comme `banner.txt`.
  Ni `splash/logo.png` (`data_downloader_spash_logo.png`, logo Gameloft « 25 »)
  ni `data_downloader_title_logo.png` (Gameloft) ne sont ce logo.
- Copié dans le cache local en `splash/game_name_en.png` et peint à
  **334 px de large** (17,928 % de 1863), à **313,6 px du bord droit**
  (16,833 %) et **113,4 px du haut** (6,087 %) ; la hauteur suit le rapport de
  l'asset (362 px). Sans le fichier, rien n'est peint.

## 7. Ouvert

- L'avance des glyphes reste celle du rastériseur de macroquad : 5 px de moins
  sur 892. Le corps (20 px à 1863) et la capitale sont justes.
- L'écart global (MAE 1,8 %) vient des contours du fond : le redimensionnement
  de `loading_bg.png` (1136×638 → 1863×1048) décale les arêtes d'environ 1 px.
- Le flou réel de l'ombre (rayon 2) n'est qu'approché par 16 copies.
- Léger halo du texte : voir U070 et U071.
