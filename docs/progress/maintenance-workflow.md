# Maintenance du workflow du 27 décembre 2026

Base `e380224ad1fd9ffaafac27667cbeb3c5933b5b1d`. Périmètre limité à la coordination, aux guides et à la CI.

- CI Linux et Android — lancement manuel Linux délégué au workflow Android réutilisable. Les push, y compris les tags, passent déjà par Android. Release conserve sa publication sur tag. Validation locale par actionlint, compilation ARM64 et contrôles statiques réussis. Aucun appareil connecté pour le test de lancement. Aucun workflow distant déclenché.
- Dépendances — `./dev deps` propose proc-macro2 1.0.112 sans modification du verrou. `./dev audit` échoue sur RUSTSEC-2025-0035 (Macroquad 0.4.16). Le contrôle CI passe avec son exception existante.
- Nettoyage — 109 worktrees retirés sans forcer après contrôle de l’ascendance, de l’état Git, des processus et des fichiers ignorés. Branches conservées. Onze dossiers encore occupés et deux branches non fusionnées préservés. Inventaire et données locales hors dépôt.
- Documentation — guides, README, ROADMAP, PROGRESS, tableau et fiche de C34 synchronisés. Utiliser un nouveau nom à l’attribution de C34 pour conserver la branche historique. Liens locaux vérifiés.
- Orchestration — outils agent et doctor, test de régression dans tools/test_infra_safety.py. Après nettoyage, sur 15 worktrees, le contrôle passe de 1,98 s à 0,22 s. Le rapport historique est identique avec `--all`. La comparaison active signale uniquement main et agent/menu-pause sur main.rs. Vérifier ce travail interrompu avant toute reprise.
- Validation — `./dev doctor`, `./dev check`, liens et garde Git réussis. Clippy conserve des avertissements. Vérifier les artefacts au prochain lancement manuel Linux.
