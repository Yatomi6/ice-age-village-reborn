# 162 — Écrans observés au chargement, séquence et données manquantes

## Résultat du lot

Le client affiche maintenant, dans le cache d'essai du propriétaire, la séquence
observée « logos studios sur blanc → écran de chargement → P55 ». Cette séquence
est une observation du propriétaire, pas une preuve de l'ordre natif. Aucun PNG
ni texte propriétaire n'est ajouté au dépôt. Le texte observé est fourni au
client par le sidecar privé `splash/loading/banner.txt` ; sans ce fichier, le
client ne fabrique pas de valeur de remplacement et reste en diagnostic.

## Logos studios

Le propriétaire décrit deux logos regroupés sur fond blanc, centrés, occupant
environ 40–60 % de la hauteur, sans texte ni bouton. L'image utilisée reste
`cache/splash/logo.png`, extraite de l'APK. Le rectangle opaque retenu
`(216, 220, 568, 188)` et sa provenance sont fournis par le propriétaire ; la
hauteur cible implémentée est 50 % de l'écran, au milieu de la plage observée.
Les extensions de rendu sont désactivées pendant les phases de logos et de
chargement pour ne pas y ajouter d'interface.

Le fond bleu de `logo_background_color.xml` n'est pas supprimé de l'extraction.
`research/76-demarrage.md` §2.7 documente le `LogoViewPlugin` Android distinct
avec `gi_layout_logo.xml`, son dégradé et une fermeture conditionnée par le
chargement natif. L'affichage blanc décrit ici vient de l'essai propriétaire ;
le lien exact entre cette composition et le plugin Android reste à vérifier.

## Écran de chargement et ressources

L'extracteur copie neuf ressources APK dans le cache privé. Le nouveau rendu
charge `loading_bg.png` et `data_downloader_background.9.png` depuis ce cache ;
aucun contenu extrait n'est versionné. `loadingbg.xml` décrit un conteneur
vertical plein écran ancré en bas au centre : barre de **200 dp**, `max=100`,
marge basse **16 dp**, et texte blanc **12 sp** avec padding et marge basse de
**8 dp**. `progress_bar_blue.xml` fournit le fond blanc, le remplissage
`#29acff`, la bordure `#2395d1` de **1 dp** et les coins de **2 dp**.

Lecture de l'AXML extrait : `loadingbg.xml` contient `LinearLayout`,
`ProgressBar` et `TextView`, sans `ImageView` ni attribut `scaleType`. Il ne
détermine donc pas le mode d'échelle de `loading_bg.png`. Le client dessine les
deux images sur le viewport complet parce que c'est la composition décrite par
le propriétaire ; le redimensionnement de `loading_bg.png` et le traitement
nine-patch exact restent à confirmer. La hauteur Android est `wrap_content` ;
le client emploie provisoirement le minimum de **4 dp** dérivé du rayon de 2 dp,
pas une hauteur native prouvée. La conversion dp→pixels sur Linux n'est pas
établie.

`loading.xml` reste un layout Android distinct, utilisé par le pont
`GL2JNILib.showLoadingScreen` et documenté dans `research/76-demarrage.md`
§2.11. Le client choisit ici le fond `data_downloader_background` référencé par
`loadingbg.xml`, pas le panneau Java comme preuve d'un état natif au boot.
La phrase visible provient du propriétaire, n'a pas été trouvée littéralement
dans `resources.arsc` ni dans les `.LANG` du cache et reste uniquement dans le
sidecar de cache privé. Le code ne contient donc aucun repli textuel.

## Progression native et barre Android

Le dump `~/tmp/reborn-exports/all.txt` établit :

- `FUN_00492a4c` calcule `(now - UI+0xcc8) * UI+0x11f18`, ramène les valeurs
  négatives à zéro, plafonne le delta ajouté à `UI+0xcd0` à **200** et mémorise
  `now` dans `UI+0xcc8`.
- `tools/champs.py ... 0x11f18 --ecritures --origines 2` trouve deux écritures
  à **1** : `FUN_004a5bb0` et `FUN_0052f40c`. La première est dans le handler de
  boot documenté en §2.11 de `research/76-demarrage.md` ; la seconde écriture
  est trouvée, mais son exécution n'est pas établie par cette recherche.
- `python3 tools/cases.py --dossier 0xcd0` ne trouve que `FUN_00492a4c`.
  `FUN_00495fd0` transmet `UI+0xcc4` (le delta brut) à `FUN_00688b60`, pas
  directement `UI+0xcd0`.

La lecture de `classes2.dex` trouve `ProgressBar.setProgress` dans
`d$c.run` (qui lit le champ `b` après l'appel à `d.c`) et dans le runnable
`GameInstaller$l.run`. `d.n` construit `d$c` puis le poste sur le thread UI ;
`GL2JNILib.showLoadingScreen` appelle `d.m`. Ces faits montrent des chemins
Java vers `ProgressBar`, mais ne relient pas la valeur du champ `b` à
`UI+0xcd0`. Aucune conversion de cette accumulation en `0..100`, aucun seuil de
fin de chargement et aucun lien entre cette barre et le panneau natif P=1 ne
sont démontrés.

Le rendu Linux fait donc une **hypothèse de présentation**, pas une
réimplémentation prouvée : temps monotone × taux `1`, plafonné à `200`, puis
`min(accumulation, 200) / 200 × 100`. La barre atteint ainsi 100 % après 200 ms
dans ce client ; ce n'est pas une durée de chargement native. La limite 200
dans `FUN_00492a4c` porte sur le delta par mise à jour, pas sur une fin d'écran.

## Durées, inconnues et validation

- `research/76-demarrage.md` §2.12 établit que le logo original est fermé lors
  de la transition effective vers l'écran 3, sans durée fixe. Le minimum Linux
  de **1 000 ms** est un choix de lisibilité demandé pour l'essai propriétaire,
  pas une valeur du jeu ; il ne remplace pas le fait natif établi par U026.
- L'enchaînement direct vers P55 provient de l'observation du propriétaire. La
  machine d'états native reste `1→2→3→4→5→3→7` sur le chemin hors ligne, et le
  lien automatique du village à P55 demeure ouvert (U028).
- **À proposer à l'intégrateur** : étendre U014 pour l'association des images,
  le scale/nine-patch, la hauteur, le seuil et la conversion de barre ; U017
  pour les clés/traductions de la phrase observée ; U024 pour la police Android
  exacte ; U026 pour distinguer la fermeture native sourcée du minimum Linux
  de 1 000 ms.
- Vérifications effectuées : `cargo run --locked -p reborn-import -- --splash
  ~/apks/iav-orig-resign.apk /var/tmp/reborn-p55.qVWSpREh` réussit et les neuf
  ressources extraites correspondent octet pour octet à l'APK ; deux tests
  ciblés valident les phases et la géométrie, `cargo test --locked -p
  reborn-app` passe 116 tests et `cargo test --locked -p reborn-import` passe
  11 tests.
  Aucune capture ni comparaison visuelle de l'original n'a été effectuée ; le
  propriétaire doit juger le rendu depuis le cache privé.

## Sources

- Propriétaire : composition observée des logos, plein écran de chargement,
  texte fourni hors APK et commande de preview P55.
- APK privé : ressources `res/drawable/*`, `res/layout/loadingbg.xml`,
  `res/layout/loading.xml`, `classes2.dex` et `resources.arsc` ; aucune donnée
  extraite n'est versionnée.
- Dump privé : `FUN_00492a4c`, `FUN_004a5bb0`, `FUN_00495fd0`,
  `FUN_0052f40c`, recherche des écritures de `UI+0x11f18`.
- `research/76-demarrage.md` §§2.7, 2.11–2.12 ;
  `research/161-chargement-images-2.md` ; `UNKNOWNS.md` U014, U017, U024,
  U026 et U028.