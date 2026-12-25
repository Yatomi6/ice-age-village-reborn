# Architecture (remake Rust 1:1)

## Principe directeur

Réimplémentation 1:1 en **Rust** d'Ice Age Village, avec les **assets originaux** chargés depuis un cache local (hors dépôt) et un moteur déterministe qui reproduit exactement les règles et chiffres de l'original. Cibles : application **Linux** d'abord, puis **APK Android**.

## Workspace Cargo

| Crate | Rôle | État |
|---|---|---|
| `reborn-formats` | Parseurs/décodeurs des formats Gameloft : AuroraX (LZMA), BSPRITE/ETC1+alpha, `.LANG`, XOR32, `.mpc`, `.amz` | amorcé (Rust) |
| `reborn-import` | CLI : lit l'APK/l'extraction et produit le cache local (atlas RGBA, index de ressources, tables de jeu, sons, polices) | à créer |
| `reborn-core` | Moteur de jeu pur, déterministe (temps injecté), sans I/O ni rendu : carte, économie, animaux, élevage, quêtes, événements, sauvegarde | à créer |
| `reborn-render` | Rendu et UI avec les atlas/polices originaux, animations, sons, entrées | à créer |
| `reborn-app` | Binaire client : Linux (desktop) puis Android | à créer |

## Pipeline d'assets (hors dépôt)

1. L'utilisateur fournit son APK (possédé) → `reborn-import` réassemble les chunks, décompresse AuroraX, décode les textures ETC1+alpha, les bitmap fonts, les sons `.mpc`, les textes `.LANG` et les tables XOR32.
2. Le résultat est écrit dans un **cache local** (ex. `~/iav-cache/` ou `local-assets/`, gitignoré) avec un index/manifeste.
3. `reborn-app` charge ce cache au démarrage. Aucun asset propriétaire ne transite par Git ; le dépôt reste **privé**.

## Moteur

- `reborn-core` reproduit exactement les règles de l'original à partir des tables extraites (provenance + niveau de confiance documentés dans `research/`).
- Temps injecté (`now_fn`) : tests déterministes, production hors ligne calculée à partir d'horodatages.
- Sauvegarde au **format original** (`iav_save.bin`, XOR32) : lecture et écriture compatibles avec le vrai jeu.
- 16 langues `.LANG` (FR par défaut).

## Rendu et UI

- Résolution, positions, tailles, polices bitmap, animations et timings identiques à l'original.
- Vérification par comparaison pixel par pixel avec des captures de l'APK original (émulateur Android).
- Audio : banques `.mpc` originales décodées et lues directement.

## Décisions techniques

| Sujet | Choix | Raison |
|---|---|---|
| Langage | Rust stable | demande utilisateur, binaire natif Linux + Android |
| Cible 1 | Application Linux (bureau) | test rapide en local |
| Cible 2 | APK Android | plateforme d'origine |
| Assets | Originaux via cache local | fidélité 1:1 exigée |
| Audio | Sons originaux | fidélité 1:1 |
| Sauvegardes | Format original | « comme le vrai jeu » |
| En ligne | Reporté | hors périmètre immédiat |

## Points d'extension prévus

- Système de quêtes data-driven : objectifs calculés depuis l'état, nouveaux types ajoutables.
- Espèces/biomes/décors : données.
- Multijoueur/cloud : plus tard (serveur local possible) ; l'état reste sérialisable.
