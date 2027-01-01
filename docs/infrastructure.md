# Développer et tester sous Linux

## Prérequis et isolation

Utiliser Git, Bash, Python 3.10+ et Rust stable récent. Sous Ubuntu :
libasound2-dev, libx11-dev, libxi-dev, libgl1-mesa-dev. Le contrôle automatisé
fonctionne sans écran ni ressources locales.

```bash
rustup component add clippy rustfmt
bash tools/check.sh
base=$(git rev-parse HEAD)
bash tools/agent.sh start <tranche> "$base"
bash tools/agent.sh list
```

Ouvrir chaque agent dans le chemin affiché. Dans son répertoire :

```bash
bash tools/agent.sh env cargo run -p reborn-app -- "$HOME/iav-cache"
```

Chaque tâche a sa branche, son répertoire de compilation et un profil
persistant sous `$XDG_STATE_HOME/reborn/agent/<tache>`. Le cache reste partagé,
en lecture seule ; les tests d'écriture utilisent des dossiers temporaires
privés.

## Contrôles et livrables

`bash tools/check.sh` contrôle les chemins Git interdits, les liens Markdown
locaux, le format de certains modules, le build et les tests Rust verrouillés,
Clippy et les tests Python. Relire le diff avant commit. GitHub Actions
exécute les contrôles sur push et pull request ; un tag `v*` publie une release
sur le dépôt public.

## Client actuel (étape 0)

Le client est une **coquille de diagnostic**. Il n'affiche aucun écran de jeu
inventé. Il :

- journalise le contenu du cache local (nombre de textures, tables, langues) ;
- charge les mods déclaratifs (`REBORN_MODS`) ;
- accepte `REBORN_BENCH_FRAMES` pour le banc de mesure et imprime le résumé.

Les options F3/F4/F5 et les modes de rendu de l'ancien client ont été retirés
avec l'interface inventée.

### Diagnostiquer

- `REBORN_DEBUG_MENU=1` autorise le **menu de debug** (outil de développement,
  hors règles du jeu) et `F1` l'ouvre ou le ferme ; `REBORN_DEBUG_MENU=open`
  l'ouvre dès le lancement. Sans la variable, aucun panneau n'apparaît et
  aucun clic n'est détourné. Voir
  [`docs/progress/relais-menu-debug.md`](progress/relais-menu-debug.md).
- `REBORN_LOG=debug` règle le filtre (off, error, warn, info, debug, trace).
  Sortie stderr horodatée ; `REBORN_LOG_FILE` ajoute un fichier dans un dossier
  existant, avec rotation vers `.1` à 2 Mo.
- Les tests de mutation utilisent des entrées synthétiques reproductibles.
  `REBORN_FUZZ_RUNS=100000 cargo test -p reborn-app fuzz_` augmente la durée.

### Mesurer

```bash
cargo build --release --locked -p reborn-app
python3 tools/bench.py "$HOME/iav-cache" --frames 600
```

Le processus se termine seul. Conserver les mêmes conditions entre essais.
Les FPS, moyenne et 95e percentile excluent 30 images de chauffe ; le temps CPU
et le pic mémoire incluent le chargement.

## Cache local

Créer une référence depuis un cache déjà vérifié, hors Git. Prévoir une copie
complète sur disque.

```bash
python3 tools/cachectl.py snapshot ~/iav-cache ~/iav-reference-v1 --version v1
python3 tools/cachectl.py verify ~/iav-cache ~/iav-reference-v1 --version v1
python3 tools/cachectl.py restore ~/iav-repare ~/iav-reference-v1 --version v1
```

La comparaison signale ajouts, absences et différences de taille ou SHA-256.
Garder la référence privée.

## Sauvegardes

Les formats originaux `IceAge*` restent la référence. Le module
`transaction.rs` conserve le dossier de sauvegarde à écrivain unique, le
journal et la génération précédente de secours. L'ancien complément local
`<carte>.reborn.json` (inventé) a été retiré ; il est suivi dans `UNKNOWNS.md`
(U019).

## Extensions visuelles v1

```bash
REBORN_MODS=docs/mod-example.json cargo run -p reborn-app
```

Séparer les chemins par deux-points sous Linux. Maximum 16 manifestes de 16 Kio
chacun. Un manifeste contient `schema` égal à 1, `id` unique (1 à 48 caractères
alphanumériques ASCII, tiret ou souligné) et `enabled` booléen. Champs
facultatifs `background`, `ground`, `selection` (RGB 0–255) et `banner`
(64 octets UTF-8 max). Aucun script ni changement de progression.
