# Guide de reprise

Depuis la racine, lancer `./dev help`, `git status -sb`, `./dev agent status`, `./dev agent conflicts`, puis `./dev doctor`. Consulter [les règles communes](../AGENTS.md), les consignes de la crate et [les notes de tâche](progress/README.md). Ne jamais recopier une sauvegarde ou un cache dans Git.

## Installer et vérifier

Linux x86_64, Git, Bash, Python 3.10+, rustup, compilateur C, curl et outils GNU sont requis. Sur Arch, prévoir base-devel, alsa-lib, libx11, libxi, libglvnd et zip. Sur Ubuntu, installer build-essential, libasound2-dev, libx11-dev, libxi-dev, libgl1-mesa-dev et zip. La CI utilise la branche stable Rust. Cargo.lock verrouille les dépendances. Les paquets système et le compilateur peuvent évoluer.

| Commande | Effet |
|---|---|
| `./dev setup` | Installe Rust stable, rustfmt et Clippy via rustup puis récupère les dépendances verrouillées. |
| `./dev doctor` | Vérifie outils, bibliothèques et manifeste Cargo. Les ressources et SDK facultatifs apparaissent séparément. |
| `./dev build`, `./dev test`, `./dev check` | Compilation, tests ou suite complète avec garde Git, liens Markdown locaux, format des modules techniques, Clippy et Python. |
| `./dev guard` | Inspecte les noms et le contenu de l’index Git, y compris les ajouts forcés. Les motifs couvrent plusieurs jetons connus et clés privées. Relire le diff pour les formats inconnus. |
| `./dev setup hooks` | Active la garde avant commit pour les worktrees de ce dépôt, si aucun hook existant ne serait remplacé. Annuler avec `git config --local --unset core.hooksPath` si la valeur est encore .githooks. |
| `./dev deps` | Simule une mise à jour des dépendances compatible avec les contraintes Cargo. |
| `./dev audit` | Contrôle strict des alertes RustSec, licences et sources. Le premier lancement télécharge cargo-deny avec somme de contrôle. |
| `./dev docs` | Génère target/doc et le graphe Mermaid des crates dans dist/architecture.md. |
| `./dev changelog [base]` | Génère dist/CHANGELOG.md depuis une référence Git ou le dernier tag v* antérieur. |
| `./dev run [cache]` | Démarre le client avec trace Rust, journal et rapport dist/crash-* en cas de sortie non nulle. Ces fichiers restent locaux. |
| `./dev smoke` | Après compilation, teste 120 images et le mod exemple dans un profil temporaire. Affichage requis, ou `xvfb-run -a ./dev smoke`. |
| `./dev bench [cache] --mode 0 --frames 600` | Ajoute une mesure avec date et commit à dist/bench.jsonl. Comparer les résultats à environnement constant. |
| `./dev cache --help` | Gestion de copies versionnées. Voir [sauvegardes et mesures](infrastructure.md). |

## Travailler à plusieurs

1. L’intégrateur choisit une base et répartit les chemins. Créer chaque tâche avec `./dev agent start nom [base]`. Ouvrir le chemin affiché. Les branches agent/* utilisent automatiquement un profil indépendant via ./dev. Les lancements directs de Cargo ne bénéficient pas de cette isolation.
2. `./dev agent status` affiche les worktrees et leurs changements. Pour comparer deux tâches, `./dev agent conflicts` mesure les changements de chacune depuis sa propre base commune avec main. Il inclut index, modifications locales et fichiers non suivis. Une tâche sans différence est écartée. Les comparaisons avec main utilisent toujours la base de la paire. `--mine` limite le rapport à la branche active. `--all` rétablit la comparaison historique de chaque paire, également utilisée si main est absent. Le code de sortie 1 indique un chemin commun, même si les lignes pourraient fusionner. Les dépendances fonctionnelles et les branches sans worktree restent à examiner en revue.
3. Vérifier avec `./dev agent check`, consigner le résultat dans docs/progress/nom.md et commiter uniquement les chemins convenus. `./dev agent finish` valide une branche propre, vérifie ses propres chevauchements et donne le SHA à remettre. En cas de chevauchement, convenir ensemble de la fusion avec le coordinateur.
4. Depuis main propre, après revue du SHA, `./dev agent integrate nom SHA` vérifie le SHA complet remis puis fusionne les commits locaux de la tâche dans un worktree temporaire. Les tests y tournent avant toute avance de main. Un conflit, un échec ou une modification de la base interrompt l’intégration. Les modifications non commitées dans la tâche sont exclues. Aucune publication ou suppression de la branche source. Ne pas travailler dans le dossier temporaire.
5. Le coordinateur met à jour PROGRESS.md, vérifie les commits à publier du dépôt public et contrôle les fichiers ignorés avant tout retrait. Nettoyer uniquement les worktrees terminés et propres avec `git worktree remove <chemin>`.

## Paquets et CI

- `./dev package` produit dist/Reborn-*-x86_64.AppImage. Les outils AppImage sont téléchargés avec vérification SHA-256. Le client dépend des bibliothèques système, d’une glibc compatible et des données locales. Utiliser de préférence le build Ubuntu pour la diffusion Linux. Tester sans FUSE avec `APPIMAGE_EXTRACT_AND_RUN=1 ./dev smoke dist/Reborn-*.AppImage`.
- `./dev package arch` lance makepkg sans installer de paquet et génère un .pkg.tar.zst avec lanceur. Le PKGBUILD est alimenté par le script avec le binaire local.
- Android requiert un JDK 17+ et les outils en ligne de commande du SDK dans ANDROID_HOME ou ~/android-sdk. `./dev setup android` installe la cible Rust, la plateforme 33, Build Tools 34.0.0 et le NDK 27.2.12479018 via sdkmanager. Lire les licences demandées par le SDK.
- `./dev android` construit et vérifie le client et l’importeur ARM64 sans ressources propriétaires. La sortie par défaut est `~/iav-build/android/reborn-arm64.apk`. Définir `REBORN_ANDROID_OUT_DIR` hors dépôt pour la déplacer. La clé de test est éphémère. Le contrôle statique peut réussir sans appareil, auquel cas le rapport indique que le lancement a été ignoré.
- Les workflows Linux et Android tournent sur push et pull request. Un lancement manuel Linux inclut aussi l’APK via le workflow Android réutilisable. Le workflow Release prépare les paquets Linux, l’APK et les sommes SHA-256. Seul un push de tag `v*` publie la release GitHub. Les artefacts de CI excluent caches de jeu et profils.
- La CI signale explicitement [RUSTSEC-2025-0035](https://rustsec.org/advisories/RUSTSEC-2025-0035.html) sans bloquer Macroquad 0.4.16. L’exception porte uniquement sur cet identifiant et cette version. Réévaluer le choix de moteur et retirer cette exception dès que possible. L’audit local reste strict.
