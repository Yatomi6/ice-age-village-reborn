# V3 — Campagne de captures et comparaison 1:1 du client

## Résultat

- Campagne H2 exécutée sur le client réel (`target/debug/reborn-app`, base
  `45a0d0846543752f8de97ac23bac9748284108a8`) sur Hyprland/Wayland, fenêtre
  1280×720, profil isolé vide, cache `~/iav-cache` en lecture seule.
- Captures locales produites hors Git dans `~/iav-validation/client/` :
  `01-titre.png`, `02-village.png`, `03-boutique.png` (sélection boutique via
  `P`), `04-collections.png` (`O`), `05-succes.png` (`K`). Manifeste et rapport
  locaux : `~/iav-validation/suite.json`, `~/iav-validation/rapport.json`,
  diffs dans `~/iav-validation/diffs/`.
- Écrans nurserie et mini-jeux non capturables : aucune touche ni panneau dans
  `crates/reborn-app/src/main.rs`. Quêtes et boutique réduites à un bandeau et
  un panneau latéral (pas d'écran complet).
- Comparaison avec les seules références existantes (`~/apks/iav_screen*.png`,
  938×522) : `size mismatch` sur les deux scénarios village/boutique (échec
  attendu, code 1), identité `titre_strict` en succès (`psnr = inf`). Aucun
  couple original/Reborn de même résolution n'existe : pas de mesure 1:1
  quantitative possible.
- Écarts priorisés et actions correctives consignés dans
  [research/36-campagne-captures.md](../../../research/36-campagne-captures.md)
  (P0 : références manquantes, rendu de remplacement au lieu des atlas,
  nurserie/mini-jeux absents ; P1 : débordements du HUD bas, panneau boutique,
  chevauchement collections/succès avec OBJECTIFS/barre basse ; P2 : glyphes et
  libellés de diagnostic).
- Aucun ajustement de `tools/compare_captures.py` ni de
  `tools/playthrough_scenarios.py` : le harnais H1/H2 a suffi.

## Commandes et tests exécutés

```bash
bash tools/agent.sh env cargo build --locked -p reborn-app
# lancement client + capture grim (voir research/36 §1)
python3 tools/playthrough_scenarios.py ~/iav-validation/suite.json \
  --report ~/iav-validation/rapport.json --diff-dir ~/iav-validation/diffs
bash tools/agent.sh env python3 -m unittest discover -s tools -p 'test_infra*.py'
./dev agent check
```

- Rapport local : `summary = {total: 3, pass: 1, fail: 2, error: 0}`, code 1
  (deux `size mismatch` attendus).
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` : 30 tests OK
  (code 0).
- `./dev agent check` : succès (code 0), tests Rust et Clippy OK avec les
  avertissements Clippy préexistants hors périmètre.

## Limites

- Aucune référence original/Reborn à résolution égale : la fidélité 1:1 reste à
  mesurer après capture de l'original à 1280×720 (ou du client à 938×522).
- Injection des touches via `hyprctl eval` (propre à Hyprland) ; `wtype` n'a pas
  été reçu par la fenêtre XWayland. Automatisation sans compositeur (Xvfb) non
  testée.
- Captures, manifeste, rapport et journaux uniquement locaux, hors Git.

## Fichiers touchés

`research/36-campagne-captures.md` (nouveau),
`docs/progress/validation-captures.md` (nouveau).
`tools/compare_captures.py` et `tools/playthrough_scenarios.py` inchangés.
