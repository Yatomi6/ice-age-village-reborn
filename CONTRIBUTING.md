# Contribuer à Ice Age Village: Reborn

Merci de votre intérêt ! Ce projet accepte les contributions **humaines** et **assistées par agents IA**. Ce guide résume le fonctionnement.

## Avant de commencer

- Lire [AGENTS.md](AGENTS.md) (règles absolues) et [docs/orchestration.md](docs/orchestration.md).
- Consulter [docs/progress/board.md](docs/progress/board.md) pour les tâches en cours et disponibles.
- Les assets originaux, APK, sauvegardes et secrets restent **hors du dépôt**.

## Cycle de travail

Chaque tâche possède sa fiche dans `docs/progress/tasks/` et son worktree isolé.

```bash
# 1. Créer le worktree agent/<tache>
./dev agent start <tache>

# 2. Se placer dans le worktree
cd ../ice-age-village-reborn-agents/<tache>

# 3. Travailler (voir docs/prompts/worker.md)

# 4. Vérifier
bash tools/agent.sh env ./dev agent check

# 5. Transmettre (note dans docs/progress/<tache>.md + SHA complet)
./dev agent finish
```

L'intégrateur fusionne ensuite depuis `main` :

```bash
./dev agent integrate <tache> <SHA-complet>
./dev check
```

## Contribuer avec un agent IA

1. Choisir une fiche de tâche dans `docs/progress/tasks/`.
2. Ouvrir une session dans le worktree dédié :
   - FreePi : `bash tools/session.sh <tache>` (ou `npx -y free-pi-cli@latest --new` dans le worktree) ;
   - FreeBuff : `npx --yes freebuff@0.2.39` ;
   - Copilot : `copilot` ;
   - ou tout autre agent CLI.
3. Fournir le prompt type de [docs/prompts/worker.md](docs/prompts/worker.md), complété par la fiche de tâche.
4. Vérifier la note de tâche et le SHA fourni avant intégration.

Règles pour les agents :

- ne modifier que les fichiers autorisés par la fiche ;
- ne jamais toucher aux fichiers partagés protégés (`AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`) sauf autorisation explicite ;
- ne jamais commiter d'assets, de sauvegardes ni de secrets ;
- exécuter `./dev agent check` avant `./dev agent finish`.

## Convention de commits

- Commits courts, ciblés par responsabilité.
- Pas de réécriture d'historique ni de force-push.
- Messages en français ou en anglais, clairs sur le périmètre.

## Tests et vérifications

```bash
./dev doctor   # prérequis
./dev check    # build, tests workspace, Clippy, garde-fous, liens, audit
./dev smoke    # test graphique synthétique (Xvfb)
```

Les tests doivent fonctionner sans cache utilisateur. Les tests dépendant de données réelles sont ignorés par défaut (variables d'environnement dédiées).

## Signaler un problème ou proposer une idée

Ouvrez une issue GitHub en décrivant :

- le contexte (écran, commande, fichier) ;
- le comportement attendu vs observé ;
- si possible, la source de la règle 1:1 (table, note `research/`, capture).

## Licence et assets

Le code est fourni pour un usage de recherche et de préservation. *Ice Age Village* et ses éléments associés appartiennent à leurs ayants droit respectifs ; ce projet n'y est pas affilié. Aucun asset propriétaire n'est distribué.
