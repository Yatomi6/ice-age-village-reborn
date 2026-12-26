# Releases Linux et Android

Le workflow GitHub Actions `Release` construit les paquets depuis le commit
pointé par un tag `v*`, vérifie les artefacts puis les joint à une GitHub
Release. Un lancement manuel (`workflow_dispatch`) effectue les mêmes
constructions et vérifications, mais ne publie rien.

Chaque release contient :

- `Reborn-<version>-x86_64.tar.gz`, archive portable Linux ;
- `Reborn-<version>-x86_64.AppImage`, paquet Linux vérifié par un smoke test
  sous Xvfb ;
- `reborn-arm64.apk`, APK ARM64 signé avec une clé de debug temporaire et
  contrôlé par `packaging/android/build.sh` (alignement, signature, contenu
  ZIP, DEX, ELF et exports JNI) ;
- `SHA256SUMS`, empreintes des trois paquets.

## Construire et publier

Créer et pousser un tag de version, par exemple :

```sh
git tag v0.2.0
git push origin v0.2.0
```

La release est créée après réussite des vérifications, avec les notes générées
par GitHub. Pour tester sans publication, lancer `Release` depuis l'onglet
Actions avec `workflow_dispatch`, puis télécharger l'artefact `release-assets`
(disponible sept jours).

Les builds utilisent le checkout du tag, Rust stable, Temurin JDK 27, le SDK
Android Platform 33, Build Tools 34.0.0 et NDK 27.2.12479018. Ils commencent
par `./dev setup android` et `./dev check`. Les scripts de paquetage écrivent
dans le répertoire temporaire du runner ; le cache Android, le profil de
l'utilisateur et le dépôt ne servent pas d'entrée aux artefacts.

## Contenu et vérification

L'archive Linux est comparée à une liste stricte de quatre fichiers : le
binaire, le fichier `.desktop`, l'icône du projet et le `PKGBUILD`. Le contenu
de l'AppImage extraite est limité à `AppRun`, au binaire et aux deux fichiers
de présentation du projet ; un smoke test lance ensuite le client avec un
atlas synthétique isolé. Le vérificateur Android rejette les entrées ZIP
inattendues : seules le manifeste, les ressources Android compilées, le DEX,
les deux bibliothèques ARM64 et `resources.arsc` sont admis.

Aucun APK source, cache local, asset original, table extraite, texte `.LANG`,
son ou sauvegarde n'est téléchargé ni copié dans les paquets. Sans cache local,
le client Linux ne présente pas les visuels du jeu ; importer les ressources
depuis un APK possédé reste une opération locale distincte (voir
[Linux](linux.md) et [Android](android.md)).

Les commandes, versions d'outils et sources sont définies par le dépôt et le
workflow ; les builds ne dépendent donc pas des données présentes sur le poste
d'un développeur. Les paquets ne sont toutefois pas garantis identiques octet
par octet : l'APK reçoit une clé de debug temporaire à chaque build, et les
outils d'empaquetage peuvent intégrer des métadonnées variables. Vérifier les
empreintes livrées avant installation :

```sh
sha256sum --check SHA256SUMS
```

La signature APK est une signature de développement, pas une identité de
distribution persistante. Une nouvelle version peut ne pas s'installer par
dessus une APK signée par une clé différente ; aucune clé privée de publication
n'est configurée. L'AppImage et l'archive ne sont pas signées.
