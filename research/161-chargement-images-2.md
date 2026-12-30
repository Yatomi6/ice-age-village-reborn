# 161 — Images de chargement : extraction et limites d'affichage

## Résultat du lot

L'extracteur copie maintenant les ressources Android de chargement depuis l'APK
vers `cache/splash/loading/`. Aucun PNG, XML extrait, code Gameloft ou autre
contenu propriétaire n'est stocké dans le dépôt. Le client signale le chemin
d'extraction si son cache splash est absent ou illisible.
Le mode `--splash` passe maintenant par le contrôle des ancêtres de
`directory()` et refuse un cache situé sous Git avant toute écriture ; le test
`refuses_splash_cache_inside_the_repository` le vérifie.

La composition visuelle demandée n'est pas activée : les sources consultées ne
relient pas `loading_bg.png` ni les images du slideshow au premier écran de
chargement natif, et ne prouvent pas que le lancement ouvre P55. Afficher ces
assets comme un écran de démarrage serait donc une association inventée.

## Ressources extraites

`extract_splash` écrit désormais, sous `splash/loading/` :

- `loading_bg.png` ;
- `data_downloader_slideshow_image_1.png` à
  `data_downloader_slideshow_image_4.png` ;
- `data_downloader_background.9.png` et
  `data_downloader_background_nexus9.9.png`, variantes référencées par le
  layout Android ;
- `loadingbg.xml` et `progress_bar_blue.xml`, copiés comme ressources AXML
  binaires exactes.

L'archive testée contient les cinq PNG demandés, `friend_loading_bg.png`, le
layout et le drawable de progression. `friend_loading_bg.png` n'est pas copié :
aucun usage pertinent dans le trajet de démarrage n'est établi. Un membre
manquant/illisible produit un message avec son chemin APK ; l'import complet
continue à traiter les autres données selon son comportement existant.

`loadingbg.xml` décrit un conteneur plein écran, vertical et aligné en bas au
centre. Sa barre fait **200 dp** de large, sa hauteur est `wrap_content`, son
maximum vaut **100** et sa marge basse **16 dp**. Le `TextView` voisin est
blanc, **12 sp**, avec **8 dp** de padding et de marge basse. `progress_bar_blue.xml`
est une `layer-list` : fond blanc, puis couche `progress` clipée avec remplissage
bleu `#29acff`, bordure `#2395d1` de **1 dp** et rayons **2 dp**. Le fond
référencé par `loadingbg.xml` est `data_downloader_background`, pas
`loading_bg.png` ; ces valeurs décrivent ce layout APK, pas une vue prouvée au
boot.

`res/layout/loading.xml` est distinct : il est associé au `showLoadingScreen`
Java appelé par le natif, avec fond semi-transparent `#551b73aa`, texte blanc
**18 sp** et barre Android horizontale. La transmission des clés d'astuce à
`showLoadingScreen` est sourcée ; l'utilisation de cette superposition dans la
séquence du premier lancement ne l'est pas.

## Progression et contenu d'écran

Le corps de `FUN_00492a4c` donne :

1. `delta = (now - UI+0xcc8) * UI+0x11f18` ; une valeur négative est ramenée à
   zéro.
2. Le delta brut est écrit dans `UI+0xcc0` et `UI+0xcc4`. Si le delta dépasse
   **200**, `UI+0xcc0` et la valeur ajoutée à l'accumulation sont plafonnés à
   **200** (`UI+0xcc4` conserve le delta brut).
3. `now` est mémorisé dans `UI+0xcc8` et le delta plafonné est ajouté à
   `UI+0xcd0`.

`python3 tools/cases.py --dossier 0xcd0` ne trouve que `FUN_00492a4c` dans le
dump des 20 233 fonctions. Aucune conversion de cette accumulation en
pourcentage `0..100`, ni lien vers le `ProgressBar` Android, n'est démontré.
La barre n'est donc pas simulée ni remplie à une valeur inventée.

La branche native P=1 est décrite dans `research/76-demarrage.md` §2.6 et
`research/156-chargement-images.md` §P=1 : la branche `0xb` charge `30_003`
frame 0, centrée, avec facteur horizontal basé sur la largeur **768**,
`scaleY=1` et alpha `0xff`; une seconde image est tirée au même point avec
modes 2/3. Si `UI+0x11fea != 0`, la variante `30_001` est choisie, mais sa
condition d'activation n'est pas établie. L'astuce est ancrée à `y = H - 40`.
Le dump ne contient pas le corps de `FUN_00561ab0`, et la
recherche confirme `aucune fonction à 0x00561ab0`; le dessin précis de la barre
et le panneau effectivement choisi au boot restent ouverts.
`FUN_00493a74` construit `MessageLoadingScreenHint<index+1>` et le préfixe
`MessageLoadingScreenHintTip` est transmis par le pont Java. La police exacte
de la couche Java demeure U024.

L'inventaire APK confirme les noms `data_downloader_slideshow_image_1..4`,
ainsi que `loading_bg.png` (**1136 × 638**) et les quatre images du slideshow
(**800 × 480** chacune), mais aucune référence statique disponible ne lie
l'image 4 (« Sid sautant », selon l'identification de `research/156`) à un
écran de lancement. Elle est extraite pour conservation hors Git, pas affichée.
`FUN_005e0850` (66 660 octets) est appelée par `FUN_00497640` et répertorie
des chaînes UI générales ; le graphe ne démontre pas l'usage des ressources du
downloader. `cases.py --str` ne trouve aucune des chaînes littérales
`data_downloader_slideshow_image_4`, `loading_bg.png` ou
`data_downloader_background` dans le dump natif. Cela ne couvre pas les
références d'IDs de ressources Android : aucune analyse des références DEX n'a
été effectuée dans ce lot, donc le rattachement de l'image 4 à un écran reste
inconnu.

## Ordre établi et inconnues

Pour une langue prise en charge et le chemin hors ligne,
`research/76-demarrage.md` §2.11 documente la séquence d'états
`1 → 2 → 3 → 4 → 5 → 3 → 7` : boot et
sélection de langue, chargement `SYSTEM`, vérification de mise à jour/connexion,
chargement gameplay puis village. Ce sont des transitions conditionnelles,
pas des durées. U028 demeure ouvert : aucun lien automatique du village à
`FUN_0048c6b4`/P55 n'est prouvé.

`FUN_0061ca5c` sait choisir `MainLoading1..4` en découpant une entrée de
progression `0..100` par page (pas 25; en village, page 0). Cette formule de
pagination ne prouve pas que `UI+0xcd0` soit cette entrée, ni l'ordre de ces
pages au premier lancement.

Ainsi, pour le client actuel lancé avec le mode demandé, le comportement
observable prévu par le code reste **logo extrait → aperçu P55**, sans nouvel
écran intermédiaire ; c'est un aperçu de développement, pas une preuve que le
jeu original suit cet ordre. L'ordre original `logo → chargement → P55` n'est
pas démontré. U014 conserve l'association des images, le pourcentage et
l'ordre visuel exact comme inconnus ; U024 conserve la police Java de l'astuce.

## Sources

- APK privé `~/apks/iav-orig-resign.apk` : membres `res/drawable/*` et
  `res/layout/loadingbg.xml` et `res/layout/loading.xml`; aucun contenu extrait
  n'est versionné.
- Export privé : `FUN_00492a4c`, `FUN_00493a74`, `FUN_00493108`,
  `FUN_005e0850`; recherche `0xcd0` dans le dump.
- `research/76-demarrage.md` §§2.10–2.15 : panneau P=1, états de démarrage,
  sélection d'astuce et transition P55 non établie.
- `UNKNOWNS.md` : U014, U024 et U028.