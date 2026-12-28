# R2 — Remise du 26 décembre 2026

Branche agent/rendu-1to1, base 45a0d0846543752f8de97ac23bac9748284108a8.

- crates/reborn-render/ compose des commandes par module depuis les données
  décodées. Les deux dépendances locales réutilisent les formats et R1.
- Cargo.toml ajoute le membre. Cargo.lock ajoute uniquement son entrée,
  avec autorisation explicite. Aucun changement du client ou du cache.
- [Contrat et limites](../../../research/37-reborn-render.md). Repères HUD
  mesurés et transitions D2 provisoires. Aucun écran validé pixel par pixel.

## Contrôles effectués

- `bash tools/agent.sh env cargo test --locked -p reborn-render` passe les
  huit tests synthétiques sans cache.
- `bash tools/agent.sh env cargo fmt -p reborn-render --check` et
  `bash tools/agent.sh env cargo clippy --locked -p reborn-render --all-targets --no-deps -- -D warnings` passent.
- `./dev agent check` réussit, dont les 30 tests Python. Le test existant
  original_files est ignoré sans REBORN_CAPTURE_DIR. Avertissements existants
  du workspace, dont le champ authors inutilisé.
- Essai local hors dépôt avec parse_bsprite_header sur meta et mapping
  de fonts/glyph-map.json lus dans ~/iav-cache. Composition de la suite
  des caractères mappés avec avances synthétiques. Pour 1_000, 161 entrées
  donnent 164 commandes. Pour 9.pak_000, 2 616 entrées donnent 2 616 commandes.
  Ce contrôle ne compare ni les pixels ni les métriques.
- `./dev deps` propose proc-macro2 1.0.109 en simulation, sans modification.
  `./dev audit` échoue sur RUSTSEC-2025-0035, macroquad 0.4.16 via
  reborn-app, sans version corrigée signalée. Licences et sources passent.

Après revue, intégrer sur main puis relier les textures et les métriques du
client dans son propre lot. Vérifier la superposition HUD sur la capture de
référence et mesurer les transitions sur appareil.
