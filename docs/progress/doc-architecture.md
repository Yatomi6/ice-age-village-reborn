# D7 — Documentation d'architecture et de design

- **Branche** : `agent/doc-architecture`
- **Périmètre** : `docs/ARCHITECTURE.md`, `docs/GAME_DESIGN.md`,
  `docs/REFERENCE.md`, cette note.
- **Base de travail** : état intégré après R5/R6/R7/E7.

## Résultat

- `docs/ARCHITECTURE.md` décrit les 5 crates du workspace, leurs modules
  réels, le flux APK → cache local → moteur → rendu → sauvegarde/validation,
  les formats et leur documentation de recherche, le packaging Linux/Android
  et la CI. Les mentions obsolètes (dépôt privé, crates « à créer », import
  manuel) ont été corrigées.
- `docs/GAME_DESIGN.md` présente la couverture réelle du moteur et du client
  après R5/R6/R7/E7, avec les tables sources, les limites de confiance et les
  écarts de validation connus (V9, R8).
- `docs/REFERENCE.md` fixe le statut public du dépôt, la politique d'assets
  hors dépôt, le contenu du cache local, les observations de formats et les
  outils disponibles.
- Tous les liens ajoutés sont des liens relatifs vers des fichiers présents du
  dépôt ; ils sont contrôlés par `./dev agent check`.

## Commandes et tests exécutés

```bash
./dev agent check
```

Résultat : réussi (code 0) — build, tests Rust (dont 37 `reborn-app`,
65+2+6 `reborn-formats` hors ignorés, 67+4+8 `reborn-core`, 22
`reborn-render`, 5 `reborn-import`), Clippy avec avertissements préexistants,
52 tests Python et contrôle des liens/du dépôt.

## Limites

- Documentation seule : aucun code, asset, sauvegarde ni cache modifié.
- Les comptes de tests ci-dessus correspondent à l'exécution locale du
  26 décembre 2026 ; deux tests `reborn-formats` restent ignorés sans
  `IAV_CACHE` ou `REBORN_CAPTURE_DIR`.
- Les écarts de conformité 1:1 signalés par V9 ne sont pas corrigés par cette
  tâche documentaire.

## Remise

Branche propre, commits ciblés docs puis note, remise par `./dev agent finish`.
