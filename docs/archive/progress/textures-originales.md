# R7 — Textures du client Linux

Branche `agent/textures-originales`, base `57107330e01237a6614f8dec79c1e7f8c7744b02`.
Code dans `crates/reborn-app/src/textures.rs` et branchements dans
`crates/reborn-app/src/main.rs`. Commits `0eb6793` (glyphes) et `a94ad54`
(habillage). Aucun changement de dépendance, de table ni de cache.

## Provenance et choix

- V5 §4.1 et `reborn_formats::font`, confiance élevée. Pour les PNG dont
  l'en-tête indique 0x4444, le canal vert donne la couverture sur fond
  magenta. Conversion en mémoire avant création de la texture GPU.
- Inspection visuelle des PNG locaux et des modules de `meta/*.bin` du
  cache I2. Les noms avec et sans suffixe .pak sont normalisés. Les
  coordonnées viennent des modules Image. Les dimensions incohérentes et
  les découpes hors atlas déclenchent un repli par élément.
- `24_004`, identification visuelle de confiance élevée pour la pièce 467,
  le gland 2, l'étoile 27 et les boutons 16 et 14. Attribution du bandeau
  366 et de la pastille 471 de confiance moyenne. Les boîtes de Hud
  proviennent de research/30 §5. Ajustement visuel des compteurs et des
  lignes de base. La neige 17_000 module 12 suit la caméra avant le dessin
  des objets. Répétition et échelle approximatives, sans bordures de carte.
  Les couleurs de mod gardent la priorité.
- Le paysage 30_003 module 2 est une approximation du fond de titre,
  confiance faible en l'absence de référence. Aucun logo du jeu identifié
  dans les 149 PNG. Le client accepte un PNG local facultatif
  `textures/title-logo.png` (convention R7) et utilise sinon le titre
  localisé. Sans police, le titre et l'invite utilisent la police système
  de Macroquad. Sans atlas, écran de diagnostic, sortie par Échap.

## Contrôles exécutés

- `bash tools/agent.sh env cargo test --locked -p reborn-app textures`,
  trois tests synthétiques sur les pixels, le découpage et le repli.
- `bash tools/agent.sh env cargo test --workspace`, 204 tests réussis.
  `./dev agent check` lance `bash tools/check.sh`, succès, dont 52 tests
  Python. Avertissements Cargo et Clippy existants, aucun dans textures.rs.
- `./dev build` et `./dev smoke` réussis. Lancement séparé avec dossier
  vide et profil temporaire, processus vivant jusqu'au délai de 3 secondes.
- Capture GPU temporaire hors Git à 938 × 522, fenêtre fixe, passage au
  village automatisé et audio désactivé. Inspection du titre et du village
  avant déplacement de la routine de titre dans le module. Glyphes lisibles
  sans magenta. `python3 tools/playthrough_scenarios.py` sur copie privée de
  la suite V5, nouvelle capture village et contrôle collections V5 conservé.
  Les deux identités passent. Les quatre références échouent au seuil zéro.

| Région | MAE V5 | MAE R7 |
|---|---:|---:|
| Village | 67,612 | 60,834 |
| Haut | 90,542 | 69,605 |
| Bas | 91,724 | 86,343 |
| Village XP | 67,346 | 60,721 |

Le village conserve 96,693 % de pixels différents. Le cadrage, le contenu
du profil et les panneaux techniques superposés limitent la comparaison.
Le rendu 1:1 reste à valider.

## Intégration

`./dev agent conflicts --mine` signale le chemin partagé main.rs avec
`agent/ecrans-client` (R6). Garder la phase de chargement et les événements
R6. Appeler `skin.title` dans la phase titre seule, sans redessiner son fond
ni ses libellés. Conserver les appels Skin avant les libellés du HUD.
Reprendre H2 après fusion et rechercher une référence du logo et du fond.
