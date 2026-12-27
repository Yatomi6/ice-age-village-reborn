# Maintenance du workflow du 27 décembre 2026

Base `e380224ad1fd9ffaafac27667cbeb3c5933b5b1d`. Périmètre limité à la coordination, aux guides et à la CI.

- CI Linux et Android — lancement manuel Linux délégué au workflow Android réutilisable. Les push, y compris les tags, passent déjà par Android. Release conserve sa publication sur tag. Validation locale par actionlint, compilation ARM64 et contrôles statiques réussis. Aucun appareil connecté pour le test de lancement. Aucun workflow distant déclenché.
- Dépendances — `./dev deps` propose proc-macro2 1.0.112 sans modification du verrou. `./dev audit` échoue sur RUSTSEC-2025-0035 (Macroquad 0.4.16). Le contrôle CI passe avec son exception existante.
