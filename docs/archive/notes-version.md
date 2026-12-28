# Notes de version — prochaine release (Linux et Android)

**Statut : release à venir, non publiée.** Aucun tag n'a été créé à ce jour.
Ce document décrit uniquement ce qui est présent dans le dépôt et vérifié par
les commandes listées en fin de page. Le journal complet est dans
[CHANGELOG.md](../../CHANGELOG.md), la procédure de publication dans
[release.md](../release.md).

Version Linux : `0.2.0` (issue de `Cargo.toml`, reprise par
`packaging/linux/package.sh`). L'APK Android déclare pour l'instant
`versionName="1.0"` et `versionCode="1"` dans
`packaging/android/AndroidManifest.xml`.

## Ce que contient la release

| Paquet | Nom | Cible |
|---|---|---|
| Archive portable | `Reborn-0.2.0-x86_64.tar.gz` | Linux x86_64 |
| AppImage | `Reborn-0.2.0-x86_64.AppImage` | Linux x86_64 |
| APK | `reborn-arm64.apk` | Android 8+ (API 26), `arm64-v8a` |
| Empreintes | `SHA256SUMS` | les trois paquets |

Les paquets sont construits par le workflow `Release`
(`.github/workflows/release.yml`) : sur un tag `v*`, il vérifie le dépôt,
construit et contrôle les artefacts, puis les joint à la GitHub Release. Un
lancement manuel (`workflow_dispatch`) construit et vérifie de la même manière
mais ne publie rien. Le paquet Pacman
(`reborn-app-0.2.0-1-x86_64.pkg.tar.zst`) existe côté scripts
(`./dev package arch`) mais n'est pas publié par le workflow.

## Linux

Le client `reborn-app` démarre sur un écran d'accueil puis un village
isométrique. Sont branchés dans le client :

- chargement des textures, polices et glyphes depuis un cache local importé
  par l'utilisateur ;
- village, HUD et panneaux boutique, quêtes, nurserie, collections, succès,
  déblocages et mini-jeux (Kung Fu Scrat, Sid's Egg Rescue) ;
- audio (banques, musiques, canaux) réglable en jeu (`F8`, `=`, `-`) et par
  variables d'environnement ;
- sauvegarde au format original `IceAgeMap` avec progression locale
  `IceAgeMap.reborn.json`, écriture transactionnelle et reprise après
  interruption ;
- extensions visuelles JSON rechargées à chaud (`REBORN_MODS`, `F5`) ;
- diagnostics `F2`/`F3`/`F4` et journalisation `REBORN_LOG`/`REBORN_LOG_FILE`.

Commandes et limites d'installation : [linux.md](../linux.md) et
[joueur.md](joueur.md). L'AppImage n'est pas signée ; sans FUSE, la lancer avec
`APPIMAGE_EXTRACT_AND_RUN=1`. Le paquet Arch n'est pas produit par la CI.

## Android

L'APK `org.reborn.app` contient un lanceur, l'import Rust et le client
Macroquad :

1. sélection d'un APK Ice Age Village possédé localement (aucune permission de
   stockage globale ni accès réseau) ;
2. conversion dans le stockage privé de l'application (lecteur ZIP Java,
   reprise par `reborn-import`, index et contrôles avant publication) ;
3. bouton **Jouer** : le client démarre dans le processus `:game`, en paysage,
   avec les sauvegardes sous `files/iav-save`.

L'APK est signé à chaque build avec une clé de debug éphémère : la signature
change donc d'un build à l'autre et une mise à jour en place peut échouer.
Détails, plafonds de conversion et procédure de test :
[android.md](../android.md).

## Import des assets

Aucun asset propriétaire n'est fourni. Le cache local se crée à partir de
l'APK possédé par le joueur :

```sh
cargo run --locked --offline -p reborn-import -- "$HOME/apks/jeu.apk"
```

L'import automatique produit textures, tables, langues et entrées AMZ. Les
sons `.mpc` en WAV et le mapping des glyphes restent deux étapes séparées
(`tools/audio_extract.py`, `tools/glyph_mapping.py`). Référence complète :
[import.md](../import.md).

## Vérifications effectuées avant cette note

- `./dev changelog` génère la liste des commits dans `dist/CHANGELOG.md`
  (hors Git) ; le présent document et [CHANGELOG.md](../../CHANGELOG.md) sont la
  version curatée.
- `./dev agent check` (`tools/check.sh`) : garde-fou des index, contrôle des
  liens Markdown, build, tests Rust, Clippy et tests Python d'infrastructure.
- Paquets Linux construits localement hors dépôt et relancés (archive,
  AppImage avec et sans FUSE), contenus contrôlés par liste blanche
  (binaire, `.desktop`, icône, `PKGBUILD`).
- APK ARM64 construit et vérifié localement : alignement, signature V2/V3,
  package et activité de lancement, entrées ZIP autorisées, descripteurs DEX,
  ELF64 AArch64 et exports JNI.
- Workflows `Android APK` et `Release` : YAML validé localement, exécution
  hébergée non constatée depuis ce dépôt.

## Limites connues

- **Pas de validation matérielle Android.** Aucun appareil ou émulateur en
  ligne lors des vérifications : l'installation réelle, l'import via le
  sélecteur de documents, le rendu du jeu, le tactile, l'audio et la reprise
  après veille ne sont pas validés (tâche P7).
- **Fidélité 1:1 incomplète.** Les écrans, ancrages, échelles et durées ne sont
  pas tous comparés pixel par pixel à l'original ; l'état par domaine est tenu
  dans [PROGRESS.md](../../PROGRESS.md) et [ROADMAP.md](../../ROADMAP.md).
- **Sauvegardes.** Le format original est lu et réécrit à l'identique, mais
  l'acceptation par le jeu original après modification de tous les champs n'est
  pas validée.
- **Paquets.** AppImage et archive ne sont pas signées et ne sont pas garanties
  identiques octet par octet (clé Android éphémère, métadonnées variables).
- **Dépendances.** `./dev audit` échoue sur l'alerte `RUSTSEC-2025-0035`
  (`macroquad 0.4.16`), sans version corrigée disponible.
- **En ligne.** Le multijoueur (amis, visites, classements) reste reporté.
- **Documentation.** [docs/joueur.md](joueur.md) et [docs/faq.md](faq.md)
  décrivent encore Android comme une simple sonde de diagnostic et indiquent
  qu'aucune release n'est publiée ; ce point sera corrigé dans une tâche
  documentaire ultérieure.
