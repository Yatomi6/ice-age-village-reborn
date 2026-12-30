# 156 — Images et barre du démarrage

## Périmètre et statut

Enquête du lot `chargement-images`, à partir du dump privé `~/tmp/reborn-exports/all.txt`, de l'APK local `~/apks/iav-orig-resign.apk` et du cache `~/iav-cache`. Aucun asset ni extrait de code propriétaire n'est ajouté au dépôt. Les valeurs sont séparées des liens d'exécution qui restent à prouver.

## Ressources visuelles et layout Android

- L'APK contient `res/drawable/data_downloader_slideshow_image_4.png`, **800 × 480**. C'est l'asset qui correspond le mieux visuellement à « skydive » (Sid en plein saut vers un gland); c'est une identification visuelle, pas une preuve de l'écran/la branche qui l'affiche. L'APK contient aussi `res/drawable/loading_bg.png`, **1136 × 638**, montrant Sid suspendu au-dessus du paysage; son nom en fait un candidat au fond de chargement, mais aucune xréf du parcours de démarrage ne relie ces deux drawables à leur affichage effectif.
- `res/layout/loadingbg.xml` est un `LinearLayout` plein écran, vertical et ancré en bas au centre. Il référence `@drawable/data_downloader_background` comme fond — pas `loading_bg.png`. Son `ProgressBar` référence `@drawable/progress_bar_blue`, a `max=100`, une largeur de **200 dp**, une hauteur `wrap_content` et une marge basse de **16 dp**. Le `TextView` adjacent est blanc, **12 sp**, avec **8 dp** de padding et de marge basse. Ces valeurs viennent des attributs AXML et des IDs résolus dans `resources.arsc`; elles décrivent ce layout APK, pas encore la barre effectivement visible au premier lancement.
- `res/drawable/progress_bar_blue.xml` est une `layer-list`: la couche de fond est blanche avec un rayon de **2 dp**; la couche `progress` est un `clip` dont la forme est bleue (`#29acff`), bordée `#2395d1` sur **1 dp**, également avec un rayon de **2 dp**. Le drawable source le visuel de remplissage, mais pas la valeur courante ni son évolution.
- `res/layout/loading.xml` est un layout distinct : fond uni semi-transparent `#551b73aa`, texte blanc (18 sp) et `ProgressBar` de style Android horizontal. Il correspond à l'overlay décrit pour `GL2JNILib.showLoadingScreen`; il n'établit pas à lui seul que cet overlay est affiché sur le trajet du premier démarrage.
- Le cache présent contient `splash/logo.png` et `splash/background.json`, mais aucun des deux drawables APK candidats n'y est présent. `crates/reborn-import/src/main.rs::extract_splash` ne copie que le logo et le dégradé. Ajouter ces ressources au cache et relier leur affichage demanderait des chemins hors de la liste d'écriture du relais (`crates/reborn-import/src/main.rs` et le point d'entrée de `LoadingScreen` sont réservés/non autorisés pour ce lot).

## Panneau natif P=1, astuce et image de chargement

- `research/76-demarrage.md` §2.10 attribue à la branche `0xb` de `FUN_00561ab0` (P=1) l'atlas `/30`, id 6, résolu en `30_003`, frame 0. La largeur de frame **768** sert au facteur horizontal `largeur_logique / 768`; le dessin est centré en `(W/2, H/2)`, `scaleY=1`, alpha `0xff`. Une seconde image `30_003` est dessinée à la même position avec les modes 2/3. La variante `30_001` est choisie si `UI+0x11fea != 0`; la condition d'activation n'est pas établie. La note confirme que la branche `0xb` existe, mais que l'index réellement choisi au démarrage reste à déterminer.
- Le texte d'astuce est dynamique : `FUN_004a5bb0` lit la valeur 23 de `21_000` clé 847, puis `FUN_0072ac9c` tire un indice 0–22 avec MT19937 initialisé par `time(NULL)`. `FUN_00493a74` construit `MessageLoadingScreenHint<indice+1>`; le préfixe est `MessageLoadingScreenHintTip`. `FUN_0061db0c` passe les deux chaînes à `FUN_00746018` (`showLoadingScreen` côté Java). Dans la branche P=1, l'ancre de texte est centrée à `y=H-40`. Le tracé natif final vise `0x646018`, un `ret` dans ce binaire; la police exacte de la ligne Java reste U024.
- La note §2.10 signale le dessin d'une barre, mais ni son rectangle, ni son frame/fill, ni sa formule de pourcentage ne sont documentés. La relation avec le `ProgressBar` Android de `loadingbg.xml` n'est pas démontrée. `python3 tools/cases.py --addr 0x561ab0 --show --lines 40` confirme que le corps n'est pas dans le dump général; `analyzeHeadless` et `ghidraRun` ne sont pas accessibles via `PATH`, donc aucune nouvelle décompilation n'a été faite.

## Progression, écrans et sortie

- Dans `FUN_00492a4c`, le delta est `(now - UI+0xcc8) * UI+0x11f18`, ramené à zéro s'il est négatif puis plafonné à **200**; il est écrit à `UI+0xcc0/+0xcc4`, ajouté à l'accumulation `UI+0xcd0`, et l'instant est mémorisé dans `UI+0xcc8`. Le corps déclenche aussi une suite de drapeaux `019ac2a4..019ac2b2`, appelle `FUN_00493108` et transmet les clés d'astuce par le pont Java.
- Cette lecture prouve un delta de temps borné par mise à jour et l'accumulation, pas une vitesse en pourcentage ni la formule qui remplit le `ProgressBar`. Aucun lien démontré ne convertit `UI+0xcd0` ou les drapeaux de travail en valeur `0..100` de `loadingbg.xml`.
- Selon `research/76-demarrage.md` §2.11, la machine `FUN_004a5568` dispatch les états 1–11. Pour une langue prise en charge et le chemin hors ligne, le trajet documenté est `1→2→3→4→5→3→7` : le boot ferme le logo à la fin du chargement effectif; l'état 2 choisit `d78=4`; l'état 3 charge `SYSTEM` puis demande 4; l'état 4 masque le loading et demande 5; l'état 5 vérifie mise à jour/connexion et, hors ligne, demande un second état 3 avec `d78=7`; ce second état 3 charge le gameplay puis demande 7. Ce sont des conditions de transition, pas des durées fixes. Les états 8–11 utilisent des overlays Java en chemins alternatifs. Le lien automatique entre l'état 7 et `FUN_0048c6b4`/P55 reste ouvert dans U028.
- Les éléments disponibles ne prouvent pas l'ordre visuel exact `data_downloader_slideshow_image_4.png` → `loading_bg.png` → panneau P=1/`30_003` → éventuelles pages `MainLoading1..4` → P55, ni le signal de sortie de chaque vue. `FUN_0061ca5c` découpe bien une progression 0–100 en pages `MainLoading1..4` (pas 25), mais le gestionnaire qui les ordonne au démarrage reste inconnu.

## Conclusion et inconnues à intégrer

Ne pas ajouter ici de barre simulée, de minuterie, de valeur de progression ou d'asset de repli : l'association entre ressources, états et valeur visible n'est pas sourcée. Le propriétaire doit voir que le client actuel reste inchangé pour ces écrans; le travail est bloqué avant modification de l'interface, faute de chemin d'import autorisé et de preuve de liaison.

Proposition à intégrer par l'intégrateur : **étendre U014** pour demander les xréfs/conditions d'affichage de `data_downloader_slideshow_image_4.png`, `loading_bg.png` et P=1 au premier démarrage, l'ordre/durée des vues, et le rectangle/frame/fill de la barre native; **étendre U024** pour relier l'astuce à son layout et à sa police. Lever la question de progression uniquement après avoir prouvé quelle donnée produit le `0..100` transmis au drawable `progress_bar_blue` (ou à la barre native), et à quel rythme.

## Sources

- `research/76-demarrage.md` §§2.5–2.15 (APK/JNI, P=1, machine à états, logo, choix d'astuce).
- `UNKNOWNS.md` U014, U024, U026 et U028 (état d'ouverture; non modifié par ce lot, car réservé à l'intégrateur).
- Export privé : `FUN_00492a4c`, `FUN_00493108`, `FUN_004a5bb0`; machine à états et handlers documentés dans `research/76-demarrage.md` §2.11.
- APK privé : `res/drawable/data_downloader_slideshow_image_4.png`, `res/drawable/loading_bg.png`, `res/layout/loadingbg.xml`, `res/layout/loading.xml`, `res/drawable/progress_bar_blue.xml`, `resources.arsc`.
- `crates/reborn-import/src/main.rs::extract_splash` (cache actuel logo + gradient uniquement).