# FAQ — Ice Age Village: Reborn

Réponses courtes et factuelles aux questions fréquentes. Le parcours complet
est dans [docs/joueur.md](joueur.md) ; l'état réel du projet est tenu dans
[PROGRESS.md](../../PROGRESS.md).

## Le jeu et les assets

**Le dépôt contient-il le jeu ou ses fichiers ?**
Non. Le dépôt public ne contient aucun asset original : ni textures, ni sons,
ni polices, ni textes `.LANG`, ni tables, ni APK, ni sauvegardes. Le client
charge ces fichiers à l'exécution depuis un cache local que vous créez à partir
de votre propre APK.

**Puis-je jouer sans APK ?**
Non. Sans cache local importé depuis un APK possédé, le client n'affiche qu'un
écran « no textures found ». Voir [docs/joueur.md](joueur.md) section 3.

**Où trouver l'APK ?**
Le projet n'en fournit aucun et ne donne pas de source de téléchargement. Vous
devez utiliser un APK Ice Age Village que vous possédez légalement, de
confiance, conservé hors du dépôt.

**Est-ce un projet officiel de Gameloft ?**
Non. C'est un travail de recherche et de préservation à but non lucratif, non
affilié à Gameloft. *Ice Age Village* et ses éléments appartiennent à leurs
ayants droit respectifs.

**Sur quelles plateformes jouer ?**
Linux x86_64 avec affichage (X11 ou Wayland via XWayland) et OpenGL. Android
n'est pour l'instant qu'une sonde de diagnostic ([docs/android.md](../android.md)) ;
le client graphique Android reste à porter.

**Faut-il Internet pour jouer ?**
Non : le binaire et l'import APK travaillent hors ligne. Une connexion n'est
utile que pour récupérer le dépôt, les dépendances Cargo verrouillées ou les
outils AppImage.

**Le multijoueur en ligne est-il disponible ?**
Non, il est reporté (amis, visites, classements).

**Combien de place prévoir pour le cache ?**
Prévoyez un dossier privé avec de la place pour les blobs décompressés, les
fichiers AMZ et les sorties converties ; une archive peut tenir entière en
mémoire pendant l'import. Voir [docs/import.md](../import.md).

## Installation et import

**Quelle est la commande d'import ?**
`cargo run --locked --offline -p reborn-import -- "$HOME/apks/jeu.apk"`, avec
un cache absent ou vide en premier import. Un deuxième argument choisit un autre
dossier de cache. Détails : [docs/import.md](../import.md).

**L'import refuse mon dossier de cache.**
Le premier import exige une destination absente ou vide, et un cache reste
associé à l'APK qui l'a créé (même avec un nom de fichier identique). Pour
essayer une autre version ou repartir de zéro, indiquez un nouveau dossier vide.

**L'import a été interrompu.**
Relancez la même commande sans supprimer `.import-v1/` ni `blobs/`. Les groupes
manquants ou altérés sont réextraits et seuls les fichiers différents sont
remplacés. `index.json` n'est publié qu'à la fin : attendez la fin avant
d'ouvrir le jeu.

**Que signifient les entrées `failed` de `index.json` ?**
Ce sont des sprites sans texture décodable, notamment des en-têtes sans pixels
connus. C'est documenté dans le
[bilan d'extraction](../../research/16-extraction-complete.md). Les en-têtes dont
les dimensions ou tailles se contredisent restent volontairement signalés plutôt
que convertis avec des dimensions inventées.

**L'import automatique convertit-il les sons ?**
Non. Il produit textures, tables, langues et entrées AMZ, mais pas les WAV ni
le mapping des glyphes. Après l'import, lancez `tools/audio_extract.py` (avec
`ffmpeg`) pour `<cache>/audio/` et `tools/glyph_mapping.py` pour
`<cache>/fonts/glyph-map.json`. Les commandes sont dans
[docs/joueur.md](joueur.md) section 3.

**Faut-il `ffmpeg` ?**
Seulement pour extraire les sons `.mpc` en WAV. Sans lui, le client démarre
sans sons.

**Puis-je utiliser l'ancien pipeline manuel ?**
Oui. Le mode dossier `reborn-import dossier_extrait dossier_cache [iav_data.amz]`
reste disponible ; le pipeline historique complet (inventaire, extraction
AuroraX, etc.) est décrit dans [docs/linux.md](../linux.md) section 3.

**Comment vérifier que l'extraction est complète ?**
`python3 tools/verify_extraction.py` contrôle, avec les chemins par défaut,
que chaque asset de l'APK est bien retrouvé dans les caches locaux.

## Lancement et utilisation

**Comment lancer le client ?**
`./target/release/reborn-app "$HOME/iav-cache"`. Sans argument, le cache par
défaut est `~/iav-cache`. `./dev run [cache]` compile en debug et isole le
profil pour les branches `agent/*`.

**Comment quitter l'écran d'accueil ?**
`Entrée` ou `Espace` : une première pression écarte la phase de chargement, la
suivante entre dans le village.

**Où voir les commandes clavier ?**
Dans [docs/joueur.md](joueur.md) section 5. En résumé : `S` sauvegarde, `P`
boutique, `G` quêtes, `N` nurserie, `O` collections, `K` succès, `L`
déblocages, `M` mini-jeux, `C` récolte, `X` vend, `Z` range, `F` zoom, `Tab`
change de mode, `Échap` ferme un panneau.

**Comment couper ou baisser le son ?**
`F8` bascule muet/son et `=`/`-` règlent le volume. Au lancement,
`REBORN_NO_AUDIO` désactive l'audio, `REBORN_AUDIO_VOLUME` (0 à 1) règle le
volume maître et `REBORN_AUDIO_MUTE` démarre muet.

**Peut-on déplacer un objet déjà placé ?**
La façade actuelle n'expose pas de déplacement d'objet : les flèches déplacent
seulement le curseur de placement, utilisé pour acheter une boutique à une case
donnée.

**Faut-il une souris ?**
Non pour les panneaux et les actions principales, mais la souris sert au
placement (clic gauche), au déplacement de la vue (clic droit + glisser) et au
zoom (molette). Tout l'affichage exige un écran et OpenGL.

**Les mini-jeux donnent-ils des récompenses ?**
Le menu `M` ouvre Kung Fu Scrat et Sid's Egg Rescue en mode entraînement ; les
barèmes de récompense chiffrés ne sont pas décodés, donc aucune récompense
chiffrée n'est attribuée. Voir [PROGRESS.md](../../PROGRESS.md).

**Comment ajouter un mod visuel ?**
`REBORN_MODS=docs/mod-example.json` et `F5` après l'accueil pour recharger.
Un manifeste contient `schema` égal à 1, un `id` unique, `enabled` et des
champs facultatifs de couleurs et de bannière ; maximum 16 manifestes de
16 Kio. Aucun script ni changement de progression. Détails :
[docs/infrastructure.md](../infrastructure.md).

**Quelles langues sont disponibles ?**
Les 16 fichiers de langue de l'APK sont extraits vers `<cache>/lang`. Le client
charge le français (`22.pak_001.bin`) s'il est présent, sinon l'anglais
(`22.pak_000.bin`). Certains libellés n'ont pas encore de texte décodé et
retombent sur une valeur par défaut.

## Sauvegardes

**Où sont mes sauvegardes ?**
Par défaut dans `~/iav-save/IceAgeMap`, modifiable via `REBORN_SAVE`. La touche
`S` enregistre la carte au format original, son compagnon
`IceAgeMap.reborn.json` (progression locale Reborn) et le profil
`IceAgePlayerVO` s'il existe. Gardez ces fichiers ensemble.

**Les sauvegardes sont-elles compatibles avec le jeu original ?**
Le format original est lu et réécrit au format `iav_save.bin`. L'acceptation
par le jeu original après modification de tous les champs n'est pas encore
validée ; c'est un point de statut suivi dans [PROGRESS.md](../../PROGRESS.md).

**Le client refuse d'ouvrir ma sauvegarde.**
Soit un autre client utilise le même dossier, soit le journal de transaction
`.reborn-pending/journal.json` est endommagé. Fermez les autres instances,
copiez le dossier complet avant toute intervention et utilisez un dossier
distinct par profil. La procédure de retour arrière sur une copie est dans
[docs/infrastructure.md](../infrastructure.md).

**Puis-je partager un même dossier de sauvegarde entre deux lancements ?**
Non : le client réserve le dossier parent de `REBORN_SAVE` pour la session et
pose un verrou. Utilisez un dossier par profil.

## Dépannage

**« no textures found » : que faire ?**
Vérifiez que `<cache>/textures` contient des PNG et que le chemin passé au
client est le bon. Sinon, relancez l'import dans un dossier vide. `Échap` ferme
cet écran.

**Aucun son ne sort.**
Vérifiez `ffmpeg`, la présence de `<cache>/audio/manifest.tsv` et des WAV,
`REBORN_NO_AUDIO`, `REBORN_AUDIO_MUTE`, la touche `F8` et le volume système.

**Textes ou glyphes incomplets.**
Générez `<cache>/fonts/glyph-map.json` avec `tools/glyph_mapping.py` et
vérifiez les fichiers de `cache/lang/`.

**Le client ne s'ouvre pas ou plante.**
Lancez `REBORN_LOG=debug ./target/release/reborn-app "$HOME/iav-cache"` : les
journaux partent sur la sortie d'erreur, ou dans `REBORN_LOG_FILE`. `./dev run`
écrit un rapport local `dist/crash-*.log` en cas de sortie non nulle. Vérifiez
aussi la présence d'un affichage et d'OpenGL et la version de glibc.

**Les diagnostics à l'écran.**
`F3` affiche les temps d'image, objets, caméra et sélection (`REBORN_DEBUG=1`
dès le départ), `F4` les rectangles et ancrages des sprites, `F2` le HUD du
village. Voir [docs/infrastructure.md](../infrastructure.md).

**Pourquoi certains écrans diffèrent-ils de l'original ?**
Le projet est en cours : chaque domaine n'a pas encore été comparé pixel par
pixel ni validé en jeu. Le tableau de statut et ses niveaux de confiance sont
dans [PROGRESS.md](../../PROGRESS.md).

## Contribuer

**Comment contribuer ou signaler un problème ?**
Consultez [CONTRIBUTING.md](../../CONTRIBUTING.md), le tableau des tâches
[docs/progress/board.md](progress/board.md) et le guide de reprise
[docs/developpement.md](../developpement.md). Chaque tâche est décrite par une
fiche dans `docs/progress/tasks/` et le prompt standard
[docs/prompts/worker.md](prompts/worker.md).

**Puis-je committer mes assets ou ma sauvegarde pour aider ?**
Non. Aucun APK, asset extrait, table, texte `.LANG`, son, sauvegarde ou secret
ne doit entrer dans Git : le dépôt est public. Les tests utilisent des données
synthétiques.
