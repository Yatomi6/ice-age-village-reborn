# H2 — Scénarios de validation 1:1 et non-régression

## Résultat

- Ajout de `tools/playthrough_scenarios.py` : charge un manifeste JSON de
  scénarios (paires `original`/`reborn`, seuils `threshold` et `max_diff_ratio`,
  `crop`), avec `defaults` optionnels et hérités par scénario. Produit un
  rapport JSON global (`schema`, `status`, `summary`, `scenarios`) sur stdout,
  option `--report` pour un fichier, option `--diff-dir` pour les images de
  différence. Code de sortie CI : 0 `pass`, 1 `fail`, 2 `error` (maximum des
  scénarios ; un manifeste invalide rejette la suite).
- Réutilisation de `tools/compare_captures.py` (lecture/écriture PNG,
  recadrage, métriques) sans valeur de gameplay ni valeur codée en dur non
  documentée : défauts `threshold = 8` et `max_diff_ratio = 0` repris de H1.
- Tests ajoutés dans `tools/test_infra_compare.py` sur images synthétiques :
  seuils par scénario, défauts, recadrage, rapport déterministe, `--report`,
  `--diff-dir`, erreurs par scénario, dimensions différentes, manifestes
  invalides, protection du manifeste.
- Documentation : `research/35-validation-1to1.md` (format du manifeste,
  rapport, protocole 1:1 et non-régression, limites) et lien ajouté dans
  `research/20-comparison-harness.md`.

## Commandes et tests exécutés

```bash
bash tools/agent.sh env python3 -m unittest discover -s tools -p 'test_infra_compare.py'
bash tools/agent.sh env python3 -m unittest discover -s tools -p 'test_infra*.py'
./dev agent check
```

- Tests ciblés `test_infra_compare.py` : 13 tests OK.
- Les tests utilisent uniquement des images synthétiques temporaires, aucun
  asset, sauvegarde ou accès réseau.

## Limites

- Aucune capture réelle original/Reborn n'est intégrée : la suite est prête à
  être alimentée localement hors dépôt.
- La comparaison reste statique (PNG, sans composition alpha ni profil
  colorimétrique) et ne pilote pas le jeu.
- Les défauts historiques (`threshold = 8`, `max_diff_ratio = 0`) ne sont pas
  calibrés sur des rendus appariés ; chaque scénario peut les surcharger.

## Fichiers touchés

`tools/playthrough_scenarios.py` (nouveau), `tools/test_infra_compare.py`,
`tools/compare_captures.py` (inchangé),
`research/20-comparison-harness.md`, `research/35-validation-1to1.md`,
`docs/progress/validation-1to1.md`.
