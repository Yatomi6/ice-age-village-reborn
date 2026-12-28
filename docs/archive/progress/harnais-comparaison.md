# H1 — Transmission du 26 décembre 2026

Branche `agent/harnais-comparaison`, base `c68ef2d8cc30a48495440bec95c901e01890d2a0`.

- `tools/compare_captures.py` accepte une paire ou un scénario JSON ordonné.
  Le seuil historique de 8 est conservé. La fraction tolérée vaut 0 par défaut
  pour signaler toute divergence au-delà du seuil. Le verdict précède l'arrondi.
  Codes 0 (succès), 1 (écart ou dimensions), 2 (erreur), maximum sur un scénario.
- `tools/test_infra_compare.py` couvre les seuils inclusifs, l'arrondi, les
  zones, le PNG de différence, les erreurs, les chemins et l'ordre des étapes.
- `research/20-comparison-harness.md` décrit le protocole et la migration.
  Les appelants qui acceptaient tout écart à taille égale peuvent passer
  `--max-diff-ratio 1`.
- `docs/progress/harnais-comparaison.md` consigne cette remise.

## Vérifications

Commandes exécutées avec le préfixe `bash tools/agent.sh env`.

- `python3 -m unittest discover -s tools -p 'test_infra_compare.py'` — 7 réussites.
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` — 17 réussites.
- `env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=3 ./dev agent check` — succès,
  avertissements Clippy existants dans les crates Rust hors périmètre.
- Comparaison locale en lecture seule de `~/apks/iav_screen.png` avec elle-même
  (succès), puis avec `iav_screen_xp.png` (échec attendu, 79 274 pixels divergents).
  Aucun fichier de capture dans Git.

## Suite

Revoir le SHA de remise avant intégration sur main. Contrôler ensuite une
paire original/Reborn opaque au même instant et à la même résolution pour
évaluer les seuils. Le harnais ignore l'alpha et ne pilote pas l'émulateur.
