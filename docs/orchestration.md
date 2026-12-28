# Orchestration technique permanente

Guide de l'orchestrateur et des sessions parallèles. Source de vérité de l'état
des tâches : [docs/progress/board.md](progress/board.md). Règles communes :
[AGENTS.md](../AGENTS.md) et [le guide de reprise](developpement.md).

## 1. Capacités Freepi vérifiées (version 0.6.45)

| Élément | Valeur vérifiée | Source |
|---|---|---|
| Modèle actif | `deepseek-v4.1-flash` (accès `free_unlimited`) | `PI_MODEL`, cache des modèles |
| Fenêtre de contexte | 850 000 tokens | `CONTEXT_WINDOW` du client |
| Sortie maximale par tour | 32 768 tokens | `MAX_OUTPUT_TOKENS` |
| Compactage auto | déclenché vers `contexte > fenêtre - reserveTokens` (16 384 par défaut) ; conserve ~20 000 tokens récents | doc compaction |
| Compactage manuel | `/compact [consignes]` | doc compaction |
| Sous-agents | 4 en parallèle, 8 tâches par plan/chaîne, 16 en workflow | `SUBAGENT_CONCURRENCY`, `MAX_PARALLEL`, `MAX_SWARM` |
| Modèle des sous-agents | celui du parent si `free_unlimited` (aucun crédit) | client, `isFreeUnlimited` |
| Communication | `send_message` (vers un sous-agent nommé ou `lead`) | déclaration outil |
| Modes | `single`, `parallel`, `chain`, `workflow` | déclaration outil `subagent` |
| Reprise | `--continue`, `--resume`, `--session-id`, sessions persistées par dossier | doc sessions |
| Persistance inter-sessions | notes du dépôt + Agent Drive (gratuit) | doc Freepi |

### Limites serveur (vérifiées dans le client, seuil numérique non connu)

- `concurrent` : « only one request at a time on the free tier ».
- `concurrent_session` : « this account is already at its session limit » ;
  `/close-other-session` libère un emplacement.
- Le quota gratuit du jour se recharge à minuit UTC ; `/usage` l'affiche.
- Ne jamais choisir un modèle payant ni dépenser des crédits sans accord explicite.
  Les sous-agents lancés sur le modèle gratuit du parent ne consomment pas de crédits.

### Hypothèses (à confirmer par l'usage)

- Le nombre exact de sessions principales simultanées autorisées par compte est
  fixé côté serveur : commencer par 1 session, ajouter une 2ᵉ session, et en cas
  d'erreur `concurrent_session` revenir à 1 session + sous-agents.
- Politique retenue (décision utilisateur, 26 déc. 2026) : **1 seule session
  productive à la fois** + l'orchestrateur. Avec 2 productives, des erreurs
  serveur `HTTP 502 — This model has no healthy route right now` sont apparues.
  Pour paralléliser à l'intérieur d'une tâche, l'agent productif utilise des
  **sous-agents lecture seule** (`subagent`, mode `parallel`, max 4).

## 2. Ressources de la machine (mesurées)

| Ressource | Mesure |
|---|---|
| CPU | 12 threads (Ryzen 5 5600H, 6 cœurs) |
| RAM | 14 Gio dont ~5 Gio disponibles ; swap 29 Gio (6,7 Gio utilisés) |
| Disque | ~112 Gio libres ; `target/` ≈ 1,6 Gio par worktree |
| Réseau/Ghidra | projet Ghidra `/tmp/ghidra_proj` (743 Mio), volatile, accès exclusif |

Conséquences :

- **1 seule session productive à la fois** (voir §1) ; une compilation Cargo
  à la fois, `CARGO_BUILD_JOBS=3` pour rester sous la RAM disponible.
- Tests ciblés pendant le développement (`cargo test --locked -p <crate>`),
  suite complète `./dev agent check` seulement avant remise.
- **Un seul agent à la fois ouvre le projet Ghidra** (verrou de projet). Les
  autres tâches travaillent sur les tables, les métadonnées, les notes et le code.
- Les sous-agents partagent le dossier du parent : les réserver aux lectures,
  analyses et revues, jamais aux écritures concurrentes.

## 3. Rôles

| Rôle | Session | Écriture | Mission |
|---|---|---|---|
| Orchestrateur | dépôt principal (`main`) | oui, seul intégrateur | répartir, revoir, intégrer, tenir `PROGRESS.md` et le board |
| Agent productif | worktree `agent/<tache>` | oui, périmètre de sa tâche | décompiler/coder/tester, commits ciblés |
| Sous-agent lecture | session parente | non | exploration, comparaison, revue |

## 4. Cycle de travail

Pour toute intervention UI, suivre [la distribution active](progress/tasks/ui/COORDINATION.md)
et [l’index des domaines](progress/tasks/ui/README.md). Utiliser les fonctions,
les ressources locales et les tests de rendu avec contrôle visuel hors écran.
Lire le [bilan Ghidra](../research/75-audit-dossiers-ui.md). Les fiches UI suivantes se traitent sans Ghidra. Les consignes générales de verrou restent applicables aux autres domaines. Le tableau conserve les attributions antérieures à respecter.

1. Orchestrateur : choisir une tâche « Disponible » du board, vérifier les
   dépendances, annoncer le périmètre.
2. Ouvrir la session : `bash tools/session.sh <tache>` (crée le worktree si besoin).
3. L'agent lit [docs/prompts/worker.md](prompts/worker.md), sa fiche
   `docs/progress/tasks/<tache>.md`, puis travaille et commite par responsabilité.
4. L'agent consigne son résultat dans `docs/progress/<tache>.md` (ou la fiche) et
   lance `./dev agent finish`.
5. Orchestrateur : revoir le SHA, `./dev agent integrate <tache> <SHA>`, reporter
   dans `PROGRESS.md` et le board.

Commandes de coordination :

```bash
bash tools/session.sh board          # tableau + état des worktrees + conflits
bash tools/agent.sh list             # worktrees et branches
./dev agent conflicts --all         # historique de toutes les paires
./dev agent conflicts --mine         # chevauchements de la branche active
bash tools/agent.sh finish           # dans le worktree agent/<tache>
./dev agent integrate <tache> <SHA>  # depuis main propre
```

## 5. Reprise après interruption

- État persistant : `docs/progress/board.md` et `docs/progress/tasks/<id>.md`.
- Reprendre une session productive : `bash tools/session.sh <tache> --resume`
  (relance `--continue` dans le même dossier, donc la même session).
- Reprendre l'orchestration : ouvrir `main` et coller
  [docs/prompts/orchestrateur.md](prompts/orchestrateur.md).
- Vérifier systématiquement `git status -sb`, `./dev agent status`,
  `./dev agent conflicts` avant d'agir. Ne jamais supprimer un worktree sale.
- `/compact` manuel avant une longue phase ; le compactage automatique suffit
  sinon. Garder les décisions dans le board, pas seulement dans la conversation.

## 6. Risques et parades

| Risque | Parade |
|---|---|
| Deux agents modifient le même fichier | `./dev agent conflicts`, périmètres par crate, fichiers partagés réservés à l'intégrateur |
| Épuisement RAM/OOM | 2 compilations max, `CARGO_BUILD_JOBS=3` |
| Conflit d'accès Ghidra | une seule tâche Ghidra active à la fois |
| Limite de débit / 502 modèle | 1 seule session productive + sous-agents lecture ; reprendre avec `--continue` si 502 |
| Compaction qui perd une décision | décisions écrites dans le board/PROGRESS |
| Worktree obsolète | `./dev agent integrate` refuse un SHA périmé ; revoir le nouveau SHA avant intégration |
| Assets/secrets dans Git | `./dev check` et `tools/infra/guard.py` avant commit |

## Clôture des worktrees

Après intégration, vérifier que le SHA est ancêtre de main, que la session
est fermée et que le dossier est libre. Examiner `git status --ignored`
dans le worktree et conserver les données locales utiles hors dépôt.
Depuis main, retirer uniquement le worktree terminé avec
`git worktree remove <chemin>`, sans forcer. La branche reste disponible.
Choisir un nom inédit pour une nouvelle tâche.

Le diagnostic `./dev doctor` porte sur les prérequis. Exécuter séparément
`./dev agent conflicts` pour les chevauchements actifs. Le
[guide de reprise](developpement.md) détaille les options et les limites.
