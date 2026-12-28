# I3 — Échecs de conversion de l’import

- **Branche** : `agent/import-echecs`
- **Base** : `52de9a960cb59da842a73621e9b37bcf09f34a4d`
- **Périmètre modifié** : `crates/reborn-import/src/main.rs`,
  `crates/reborn-import/tests/import.rs`, `docs/import.md`,
  `docs/progress/import-echecs.md`

## Résultat

L’import P3 initial rapportait 149 textures, 31 tables, 16 fichiers de langue
et 131 échecs. L’analyse agrégée des en-têtes et longueurs a montré que 126 de
ces échecs contenaient un seul plan couleur ETC1 complet ; le parseur avait
consommé les quatre premiers octets de ce plan dans la variante de queue
observée. L’importeur conserve d’abord le décodeur BSprite normal, puis accepte
le plan unique uniquement si sa taille correspond à `image_size`, si les
dimensions sont multiples de quatre et si le début déduit est exactement
`header_len` ou `header_len - 4`. Le plan est converti en RGBA avec alpha
opaque. Les diagnostics `index.json` distinguent maintenant les en-têtes sans
image, les dimensions/taille de plan incohérentes et les données de pixels
incomplètes ou non prises en charge.

Après correction, le même APK importé dans un cache temporaire donne 275
textures, 31 tables, 16 fichiers de langue et 5 échecs. Les cinq restants sont
trois en-têtes sans dimensions ou payload d’image et deux en-têtes ETC1 dont
les dimensions et `image_size` ne concordent pas. Ils ne sont pas convertis
avec des valeurs devinées. Les noms et les octets de l’APK n’ont pas été
recopiés dans le dépôt ; le cache de test est resté sous `/tmp`.

La détection du plan seul a une confiance moyenne : les tailles observées
correspondent exactement au plan décrit par l’en-tête et au décalage de quatre
octets, mais l’alpha opaque est inféré et n’a pas fait l’objet d’une
comparaison visuelle indépendante.

## Commandes et vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-import` — 5 tests
  réussis, dont plans ETC1 complets, queue décalée, troncature et alpha opaque.
- Réimport de l’APK P3 possédé dans un cache neuf créé sous `/tmp` — terminé
  sans erreur (`bash tools/agent.sh env cargo run --locked --quiet -p
  reborn-import -- <APK local> <cache temporaire>`) ; seuls les comptes
  agrégés ont été conservés dans cette note.
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` — 44 tests
  réussis.
- `./dev agent check` — réussi, y compris les 44 tests Python. Il signale les
  avertissements Cargo/Clippy préexistants dans le workspace ; aucun
  avertissement `reborn-import` après correction.

## Limites et suite

Les deux en-têtes aux dimensions incohérentes nécessitent une correction ou
une analyse du parseur `reborn-formats`, hors du périmètre autorisé pour I3.
Les trois entrées sans image sont des métadonnées sans pixels exportables. La
variante ETC1 à alpha opaque devra être comparée visuellement dès qu’un
parcours de validation des textures est disponible.
