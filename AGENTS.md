# Instructions permanentes pour agents IA

## Mission
Faire de **Ice Age Village: Reborn** une réimplémentation **1:1 en Rust** d'Ice Age Village : mêmes visuels (assets, polices et sons originaux), même comportement, mêmes chiffres, mêmes sauvegardes. Cible 1 : application Linux ; cible 2 : APK Android.

## Règles absolues
1. **Jamais** de copier du code Gameloft ni d'assets/textes/sauvegardes propriétaires dans le dépôt Git. Les assets originaux (textures, sons, polices, textes `.LANG`, tables de jeu) sont chargés à l'exécution depuis un cache local hors dépôt alimenté par l'APK possédé par l'utilisateur.
2. Le dépôt GitHub est **public** depuis le 26 décembre 2026 (décision du propriétaire). Aucun contenu propriétaire ne doit y entrer : les APK, assets extraits, tables, textes `.LANG`, sons, sauvegardes et secrets restent **hors du dépôt** (ex. `~/apks`, `~/iav-extracted`, `local-assets/`, `/tmp/...`). Vérifier `.gitignore` et `tools/infra/guard.py` avant chaque commit.
3. Toute valeur de gameplay reprise de l'original doit être notée avec sa provenance et son niveau de confiance (wiki, extraction, test).
4. Ne pas déployer de service payant ni d'API payante sans autorisation de l'utilisateur.
5. Le contenu doit rester **data-driven** : les tables originales (converties) vivent dans le cache local ; le moteur ne code pas les valeurs en dur.

## Structure du dépôt
- `crates/reborn-formats/` — parseurs Rust des formats Gameloft (AuroraX, BSPRITE/ETC1, `.LANG`, XOR32, MPC, AMZ).
- `crates/reborn-import/` — import APK → cache local d'assets et tables décodées.
- `crates/reborn-core/` — moteur de jeu déterministe, sans rendu.
- `crates/reborn-render/` — rendu et UI.
- `crates/reborn-app/` — client Linux et Android.
- `research/` — notes de rétro-ingénierie, sources, inventaires JSON.
- `tools/` — scripts Python d'analyse/extraction (recherche).
- `docs/` — architecture, design, politique d'assets.
- `server/` — futur backend multijoueur (vide, reporté).
- `assets/` — vide : aucun asset propriétaire dans le dépôt.

## Commandes utiles
```bash
mise use rust               # toolchain Rust
cargo build --workspace
cargo test --workspace
python3 tools/apk_inventory.py <apk>
python3 tools/scan_assets.py <assets_dir>
python3 tools/aurora_extract.py <assets_dir> <out_dir>
python3 tools/bsprite_extract.py --input <dir> --output <dir> --manifest <json>
python3 tools/lang_extract.py <dir> ...
```

## Conventions techniques
- Rust stable, `cargo fmt` / `cargo clippy`, tests `cargo test`.
- `reborn-core` sans dépendance rendu/DOM ; le temps est injecté (`now_fn`) pour des tests déterministes.
- Toute valeur de gameplay reprise de l'original est stockée avec sa provenance (fichier/table extraite, test en jeu) et son niveau de confiance.
- Les assets et tables originales ne sont jamais embarqués dans le dépôt : le client les charge depuis le cache local.
- Sauvegardes au format original (`iav_save.bin`) : lecture et écriture compatibles.
- Les formats/protocoles décodés sont documentés dans `research/` avant d'être implémentés.

## Méthode de travail
- Mettre à jour `PROGRESS.md` après chaque étape significative.
- Documenter toute découverte de format dans `research/`.
- Vérifier le résultat utilisateur (tests, build, capture navigateur) avant de déclarer terminé.

## Travail simultané et intégration
- Lire `git status --short` avant chaque étape. Préserver les travaux en cours des autres agents, y compris les fichiers non suivis. Utiliser des commits ciblés par chemin et relire le diff des fichiers partagés (notamment PROGRESS.md et main.rs).
- Garder les outils techniques dans des modules distincts du gameplay. Coordonner les points de branchement partagés avant modification simultanée.
- Exécuter `bash tools/check.sh` avant livraison. La CI Linux vérifie les fichiers suivis, le format des nouveaux modules d’infrastructure, le build, les tests et Clippy. Les tests doivent fonctionner sans cache utilisateur.

### Protocole multi-agents pour tous les domaines
1. Le coordinateur désigne une base Git commune et répartit les tâches par chemins, y compris pour la recherche, les formats et le gameplay. Une tâche possède ses fichiers, les autres agents les consultent en lecture seule. Annoncer les dépendances, API et tests attendus avant les travaux.
2. Depuis le dépôt principal, `bash tools/agent.sh list` puis `bash tools/agent.sh start <tache> [commit-base]` crée une branche agent/<tache> dans un worktree voisin. Seuls les commits de la base y figurent. Ne pas changer de branche dans le répertoire d’un autre agent.
3. Dans ce worktree, préfixer les lancements par `bash tools/agent.sh env` pour isoler target, sauvegardes et logs. Le cache partagé reste en lecture seule. Pour les tests d’écriture, utiliser des dossiers temporaires privés, jamais le profil réel.
4. Confier à un seul intégrateur les fichiers communs (Cargo.lock, Cargo.toml racine, main.rs, AGENTS.md, PROGRESS.md, CI). Les agents parallèles consignent chaque étape dans `docs/progress/<tache>.md` (résultat, commandes, limites). À chaque intégration, le coordinateur reporte l’étape dans PROGRESS.md. En solo, mettre directement à jour PROGRESS.md.
5. Pour chaque lot, transmettre branche, SHA, chemins, tests et points à intégrer. L’intégrateur fusionne une branche à la fois sur une base propre, relit les conflits, puis relance `bash tools/check.sh`. Aucune suppression de worktree contenant des modifications, aucun push forcé.

### Vérifications selon le chantier
- [Guide Linux](docs/infrastructure.md) pour le lancement, les profils isolés, F3/F4/F5, les mesures et la récupération.
- Les modules diagnostics.rs, mods.rs et transaction.rs restent séparés de la simulation. Les changements de schéma ont un test de compatibilité ou de rejet. Pour les deux lecteurs JSON techniques, lancer `REBORN_FUZZ_RUNS=100000 cargo test -p reborn-app fuzz_`.
- Tester les outils de cache et de coordination avec `python3 -m unittest discover -s tools -p 'test_infra*.py'`. Garder les instantanés, profils, journaux et mesures locaux hors du dépôt.

### Point d’entrée et transmission
- Préférer `./dev` et le [guide de reprise](docs/developpement.md). Lire le AGENTS.md de la crate avant modification. `./dev doctor` contrôle les prérequis, `./dev check` exécute la suite locale. Le profil de chaque branche agent/* est isolé automatiquement par ./dev.
- Commencer par `./dev agent status` et `./dev agent conflicts`. Pour une tâche achevée, utiliser `./dev agent finish`. Seul l’intégrateur utilise `./dev agent integrate nom SHA` depuis main après revue du SHA. Une fusion validée reste locale.
- Commits courts par responsabilité. Dans la note de transmission, inclure base, périmètre, décisions et raisons, tests réellement exécutés, limites et prochaine vérification. Pour une évolution d’architecture durable, ajouter une note datée sous docs/decisions.
- Pour toute évolution du build ou de la distribution, contrôler `./dev deps` et `./dev audit`. Documenter les alertes, sans les masquer. Les journaux, mesures et diagnostics restent hors Git.

### Sessions concurrentes et reprise
- Chaque session qui écrit, y compris un sous-agent, travaille dans son propre worktree. Un lecteur peut partager le dossier si ses commandes ne modifient aucun fichier. Ne jamais supposer que la conversation du coordinateur a été transmise.
- Le coordinateur fixe la base Git, les chemins réservés, les interfaces communes et le critère de fin. Ne pas déléguer une seconde fois un lot déjà attribué. Signaler les dépendances avant de toucher à un chemin partagé.
- Pour une reprise, lire la note de tâche et vérifier la branche avec `git status -sb`. En fin de lot, indiquer dans la note les fichiers, tests, limites et prochaine action. Garder les captures et journaux de session hors Git.
- Utiliser `./dev agent conflicts --mine` pour sa branche. Le coordinateur garde la vue globale avec `./dev agent conflicts`. Utiliser `--all` pour la comparaison historique. Les chevauchements entre tiers ne bloquent pas une remise indépendante.
- Après `./dev agent finish`, communiquer le SHA complet affiché. Pour toute intégration concurrente, le coordinateur relit ce commit puis lance `./dev agent integrate nom SHA`. Si le SHA a changé, revoir la nouvelle version. Une seule intégration à la fois sur main.
