# Guide de reprise

Depuis la racine : `./dev help`, `git status -sb`, `./dev agent status`,
`./dev agent conflicts`, puis `./dev doctor`. Consulter
[les règles communes](../AGENTS.md), le
[tableau de bord](progress/board.md), le
[registre des inconnues](../UNKNOWNS.md) et les consignes de la crate. Ne
jamais recopier une sauvegarde ou un cache dans Git.

## Installer et vérifier

Linux x86_64, Git, Bash, Python 3.10+, rustup, compilateur C, curl et outils
GNU sont requis. Sur Arch : base-devel, alsa-lib, libx11, libxi, libglvnd, zip.
Sur Ubuntu : build-essential, libasound2-dev, libx11-dev, libxi-dev,
libgl1-mesa-dev, zip. La CI utilise Rust stable et `Cargo.lock` verrouille les
dépendances.

| Commande | Effet |
|---|---|
| `./dev setup` | Installe Rust stable, rustfmt, Clippy puis récupère les dépendances verrouillées. |
| `./dev doctor` | Vérifie outils, bibliothèques et manifeste Cargo. |
| `./dev build`, `./dev test`, `./dev check` | Compilation, tests ou suite complète (garde Git, liens Markdown, format des modules techniques, Clippy, tests Python). |
| `./dev guard` | Inspecte noms et contenu de l'index Git (données privées, secrets). |
| `./dev setup hooks` | Active la garde avant commit si aucun hook existant n'est remplacé. |
| `./dev deps` | Simule une mise à jour des dépendances compatible Cargo. |
| `./dev audit` | Contrôle strict RustSec, licences et sources. |
| `./dev docs` | Génère `target/doc` et `dist/architecture.md`. |
| `./dev changelog [base]` | Génère `dist/CHANGELOG.md` depuis une référence Git. |
| `./dev run [cache]` | Démarre la coquille client (diagnostic) avec journal et rapport de crash local. |
| `./dev smoke` | Teste 120 images et le mod exemple dans un profil temporaire (affichage requis ou `xvfb-run -a ./dev smoke`). |
| `./dev bench [cache] --frames 600` | Ajoute une mesure à `dist/bench.jsonl`. |
| `./dev cache --help` | Gestion de copies versionnées du cache. |

## Travailler sur une tranche

Une seule tranche (parcours joueur) est active à la fois. Voir
[le tableau](progress/board.md).

1. Décoder et documenter la source (fonction Ghidra, table, `.LANG`, asset)
   dans `research/` et la note de tranche. Toute absence de preuve devient une
   entrée dans `UNKNOWNS.md`.
2. Créer un worktree isolé : `./dev agent start <tranche> [base]`, puis ouvrir
   le chemin affiché. Les branches `agent/*` utilisent un profil isolé via
   `./dev` ; `bash tools/agent.sh env ...` isole les commandes directes.
3. Implémenter seulement ce qui est sourcé, tester, puis comparer à l'original
   (captures privées hors dépôt, mêmes états et résolution).
4. Consigner résultat, commandes et limites dans `docs/progress/<tranche>.md`,
   commiter par responsabilité, `./dev agent finish` (SHA complet).
5. Depuis `main` propre, l'intégrateur relit le SHA puis lance
   `./dev agent integrate <tranche> <SHA>`, et relance `./dev check`.

Pour comparer deux tâches : `./dev agent conflicts` (ou `--mine`, `--all`).
Nettoyer un worktree terminé et propre avec `git worktree remove <chemin>`.

## Paquets et CI

- `./dev package` produit `dist/Reborn-*-x86_64.AppImage` ; `./dev package arch`
  génère un `.pkg.tar.zst`.
- Android : JDK 17+, SDK dans `ANDROID_HOME` ou `~/android-sdk`,
  `./dev setup android`, puis `./dev android` (sortie
  `~/iav-build/android/reborn-arm64.apk`). Voir [android.md](android.md).
- Workflows : `.github/workflows/linux.yml`, `android.yml`, `release.yml`.
  Un tag `v*` publie la release GitHub.
- La CI signale explicitement RUSTSEC-2025-0035 sans bloquer Macroquad 0.4.16 ;
  réévaluer ce choix dès que possible. L'audit local reste strict.

## Historique

Les anciennes notes de tâche et campagnes de validation sont archivées sous
`docs/archive/`. Elles ne sont plus la source de vérité.
