# A2 — Familles et élevage

## Remise

- Base : `905434433c76eebbe235c65fe193e63e31dec362`.
- Périmètre : `research/22-breeding.md`, `research/29-familles-elevage.md`,
  `crates/reborn-core/src/breeding.rs`.
- Résultat : sourcés les prédicats d'état familial, la copie des mots de
  template à l'adoption, les codes d'action opaques et la réduction VIP des
  membres de famille (`21_023`, niveaux 4/5 : `-15`/`-30`, formule sur 100).
  Le core applique cette réduction de façon data-driven et expose la recherche
  espèce + état brut. Retiré le rejet inventé des codes autres que `0/1/3`.
- Correction importante : les deux champs précédemment nommés « parents » ne
  sont pas identifiés comme des ids parentaux; la décompilation montre seulement
  une copie depuis le template (`+0xec`, `+0xf0`).

## Commandes et vérifications

- `cp -a /tmp/ghidra_proj /tmp/ghidra_proj_a2`
- `analyzeHeadless /tmp/ghidra_proj_a2 iav -process libiceage.so -readOnly -noanalysis -scriptPath tools/ghidra -postScript ...`
  (scripts `FindStr.java`, `DecompAt.java`, `DecompXrefs.java`, `Info.java`;
  base `0x100000`).
- `bash tools/agent.sh env cargo run --locked -q -p reborn-formats --example element_dump -- ~/iav-cache/tables/21_001.bin ani_`
- Lecture locale des enregistrements `21_002` et `21_023` via Python (aucune
  sortie brute ajoutée au dépôt).
- `bash tools/agent.sh env cargo test --locked -p reborn-core` — OK, 19 tests
  unitaires + 8 tests d'intégration.
- `./dev agent check` — OK (suite de vérifications complète; Clippy signale
  seulement les avertissements préexistants dans `reborn-app`).

## Limites

- Pas de capture de sauvegarde avec famille occupée; l'écriture de `state=0`
  par le core après adoption reste une hypothèse faible. `FUN_00670858` ne
  montre pas de write à `+0xc0`.
- Les codes `2/3/4` sont des comparaisons exactes, sans preuve qu'ils signifient
  mâle/femelle/bébé. Les codes passés à l'adoption ne sont pas validés par la
  fonction et comprennent `5` dans un chemin.
- Pas de règle vérifiée pour croissance, accélération, nourrissage ou collecte
  de famille; les mots de `21_001` et le champ `breeding_timer` ne suffisent
  pas à en déduire le comportement.
- Les lancements Ghidra ont fonctionné en lecture seule sur la copie. Le
  headless a parfois journalisé `Disk quota exceeded (PreSaveTask)` à
  l'ouverture, sans empêcher l'exécution des scripts.
