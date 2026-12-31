# Relais · lot `chargement-taille-3`

## Ce qui a été fait

- **La cause du « toujours pas bon »** : trois défauts, tous corrigés.
  1. les fractions étaient rapportées à **1914** (largeur de l'image) au lieu du
     **viewport de jeu 1863 px** (bandes noires x 0→24 et 1889→1913) : tout
     était 2,7 % trop petit et le fond mal aligné ;
  2. le texte était dessiné avec la police par défaut de macroquad
     (**ProggyClean**, monospace) au lieu de **Roboto**, la police système
     Android de la `TextView` de `loadingbg.xml` ;
  3. il manquait la **plaque sombre** derrière le texte (alpha 0,59, teinte
     49/69/71) et l'**ombre cyan** du `TextView` (`shadowColor` #FF00CCFF,
     dx/dy 1, `shadowRadius` 2), et le 9-patch
     `data_downloader_background.9.png` était étiré plein écran alors que la
     capture montre le fond seul.
- Mesures : `research/239-chargement-taille-3.md` (tableau comparatif).
- **La police est chargée depuis le cache** : `<cache>/fonts/Roboto-Regular.ttf`,
  copiée de `/var/lib/waydroid/rootfs/system/fonts/Roboto-Regular.ttf` (le
  système de l'appareil de l'essai ; aucun TTF dans l'APK). Absente, le texte
  n'est pas dessiné (U070).

## Vérification

```bash
# capture hors écran de notre écran de chargement (aucun Xvfb requis : DISPLAY=:0)
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/nous.png \
  REBORN_TEST_W=1863 REBORN_TEST_H=1048 REBORN_TEST_PROGRESS=0 \
  cargo test --locked -p reborn-app demarrage_capture -- --ignored --nocapture
```

Résultat : barre 844 × 22 px à x 509→1352 / y 999→1020 (identique à la
capture), plaque à 1 px, capitale 14 px identique, ligne de texte 887 px contre
892 px (0,6 %), ligne de base 966 identique.

```bash
cargo test --locked -p reborn-app demarrage   # 9 passed
./dev check                                   # OK, 85 tests Python
```

## Limites

- L'avance de macroquad reste 0,6 % plus étroite que celle d'Android.
- Le flou de l'ombre (rayon 2) est approché par 16 copies à alpha 0,02.
- `~/iav-cache` n'a pas reçu la police (seul `/var/tmp/reborn-p55.qVWSpREh`).

## Pour le propriétaire

Copier la police une fois si le cache change :

```bash
cp /var/lib/waydroid/rootfs/system/fonts/Roboto-Regular.ttf <cache>/fonts/
```

## Ajout : le logo du jeu en haut à droite

Le comparatif plein écran montrait un manque de plus : le logo **« Ice Age
Village »** du coin haut droit, présent sur la capture. C'est
`res/drawable/game_name_en.png` de l'APK (188 × 204), copié en
`splash/game_name_en.png` du cache et peint à 334 px de large à 113,4 px du haut
et 313,6 px du bord droit (mesuré par différence avec `loading_bg.png`).

Écart global après correction : **MAE 1,8 %** (contours du fond, ±1 px), RMSE
0,066 contre 0,077 avant. 10 tests `demarrage` verts.
