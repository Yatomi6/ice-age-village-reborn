# Note de tâche N3 — `agent/audio-banques`

- **Branche** : `agent/audio-banques`
- **Périmètre** : correspondance entre les identifiants `sfx_*`/`m_*`
  référencés par les tables `21_*.bin` et les banques `.mpc`/WAV extraites
  (`~/iav-cache/audio`), en lecture seule.
- **Fichiers modifiés/créés** :
  - `tools/audio_coverage.py` (nouveau, stdlib, lecture seule)
  - `tools/test_infra_audio.py` (nouveau, tests sur données synthétiques)
  - `research/41-audio-banques.md` (nouveau)
  - `docs/progress/audio-banques.md` (cette note)

## Résultats

1. **Correspondance tables ↔ manifeste** : 31 tables scannées, seule
   `21_001.bin` porte des références audio (217 occurrences, 174 identifiants
   uniques). 169 résolus exactement, 5 par casse seule (`sfx_Quetzalcoatlus`,
   `sfx_Wolverine`, `sfx_cacops`, `sfx_dimetrodon`, `sfx_iguanadon`),
   **0 manquant**.
2. **Banques** : 381 lignes/WAV, aucun absent ni orphelin, aucun doublon ;
   1 banque vide (`sfx_roulette_tick`, groupe `extra`). 207 labels non
   référencés par les tables (musiques, UI, ambiances, mini-jeux, binaire).
3. **Soundpack XML** (AMZ `20.split_0001..0006`) : 383 sons, 14 événements,
   0 référence d'événement absente ; doublon `m_lose.mpc` (`sfx_lose`/`m_lose`),
   espace parasite `sfx_roulette_tick `, `.vxn` `m_minigame_water`.
4. **Outil** : rapport texte déterministe, `--json`, `--strict`, `--soundpack`,
   `--tables-dir`, squelette tolérant XML/tables absents. Ne crée aucun
   fichier dans le cache.
5. **Tests** : 5 tests synthétiques (couverture tables/manifeste, écarts XML,
   événements, casse, sortie déterministe et cache inchangé, erreurs et XML
   explicite).

## Commandes exécutées

```bash
python3 -m unittest discover -s tools -p 'test_infra_audio.py' -v
python3 tools/audio_coverage.py ~/iav-cache
python3 -m unittest discover -s tools -p 'test_infra*.py'
./dev agent check
```

## Vérifications

- `python3 -m unittest discover -s tools -p 'test_infra_audio.py' -v` : 5/5
  réussis.
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` : 44/44
  réussis.
- `./dev agent check` : réussi (garde Git, liens Markdown, build, tests Rust,
  Clippy et 44 tests Python ; warnings Clippy/Cargo préexistants).

## Limites

- Seules les chaînes ASCII `sfx_*`/`m_*` des tables sont scannées ; les
  références du binaire `libiceage.so` restent dans `research/34-audio-jeu.md`.
- L'outil vérifie les noms et la présence des WAV, pas le contenu audio.
- Le cache et les WAV restent hors Git ; aucun fichier audio n'a été copié.
