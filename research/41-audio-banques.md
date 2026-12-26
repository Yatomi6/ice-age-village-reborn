# 41 — Couverture des identifiants audio : tables `21_001` ↔ banques `.mpc`/WAV

Contrôle reproductible archivé le 26 déc. 2026, en lecture seule sur
`~/iav-cache` (tables, `audio/manifest.tsv`, WAV et `amz/20.split_*`).
Complète [13-audio.md](13-audio.md) et [34-audio-jeu.md](34-audio-jeu.md).
Confiance : **élevée** pour toutes les valeurs ci-dessous (lues directement
dans les fichiers locaux et recomptées par `tools/audio_coverage.py`, stdlib).

## Méthode

Outil : `tools/audio_coverage.py [CACHE_DIR] [--soundpack XML]
[--tables-dir DIR] [--json PATH] [--strict]` (stdlib, lecture seule, sortie
déterministe triée).

Sources croisées :

1. **Tables** `cache/tables/*.bin` : extraction des jetons ASCII
   `sfx_*` et `m_*` (bornés par les octets non alphanumériques, ce qui
   respecte les chaînes `u16 length + ASCII` de `21_001.bin`). Seule
   `21_001.bin` contient des références audio (champ son des entités).
2. **Manifeste** `cache/audio/manifest.tsv` (6 colonnes sans en-tête :
   `label, wav, loop, bus, bank, group`) et fichiers `*.wav` présents.
3. **Soundpack XML** reconstitué par concaténation de
   `cache/amz/20.split_0001..0006` (balises `<sound>` et `<event>`).

Famille par banque = colonne `bank` du manifeste (`extra` si vide, `unknown`
pour un identifiant de table sans correspondance). Famille par préfixe :
`m_` → `music`, `sfx_ui_`/`sfx_bbl_` → `ui`, `sfx_p_amb_` → `p_amb`,
`sfx_amb_` → `amb`, reste → `sfx`.

## Résultats (cache du 26 déc. 2026)

### Identifiants des tables ↔ banques

- 31 tables scannées, **217 occurrences**, **174 identifiants uniques**
  (tous dans `21_001.bin`).
- **169 résolus exactement**, **5 résolus par casse seule** (même label à la
  casse près) : `sfx_Quetzalcoatlus` → `sfx_quetzalcoatlus`,
  `sfx_Wolverine` → `sfx_wolverine`, `sfx_cacops` → `sfx_Cacops`,
  `sfx_dimetrodon` → `sfx_Dimetrodon`, `sfx_iguanadon` → `sfx_Iguanadon`.
- **0 manquant** : chaque identifiant audio de table a un WAV local
  (résolution insensible à la casse à prévoir côté client).
- **207 labels du manifeste non référencés par les tables** (musiques,
  ambiances, UI, mini-jeux, événements de `libiceage.so`) ; voir §34 pour
  leurs déclencheurs dans le binaire.

### Rapport par banque

| Banque | Disponibles | Référencés | Non référencés | Manquants |
|---|---:|---:|---:|---:|
| `ANIMAL` | 226 | 174 | 52 | 0 |
| `UI` | 67 | 0 | 67 | 0 |
| `MC` | 42 | 0 | 42 | 0 |
| `MUSIC` | 16 | 0 | 16 | 0 |
| `P_AMB` | 15 | 0 | 15 | 0 |
| `OBJECT` | 8 | 0 | 8 | 0 |
| `AMB` | 6 | 0 | 6 | 0 |
| `extra` (banque vide) | 1 | 0 | 1 | 0 |

### Rapport par préfixe

| Préfixe | Disponibles | Référencés | Non référencés | Manquants |
|---|---:|---:|---:|---:|
| `sfx` | 308 | 174 | 134 | 0 |
| `ui` | 40 | 0 | 40 | 0 |
| `music` | 16 | 0 | 16 | 0 |
| `p_amb` | 14 | 0 | 14 | 0 |
| `amb` | 3 | 0 | 3 | 0 |

### Manifeste et WAV

- 381 lignes, 381 WAV sur disque ; **0 WAV absent, 0 WAV orphelin**.
- 0 label dupliqué, 0 WAV dupliqué dans le manifeste.
- 1 banque vide : `sfx_roulette_tick` (groupe `extra`, hors XML, voir §34 §7).

### Soundpack XML

- 383 entrées `<sound>`, 383 labels uniques, 14 `<event>` ; **0 référence
  d'événement absente** du manifeste.
- 1 nom de fichier dupliqué : `m_lose.mpc` sous deux labels
  (`sfx_lose` et `m_lose`) ; `m_lose` n'est pas dans le manifeste.
- 1 espace parasite : label `sfx_roulette_tick ` et fichier
  `sfx_roulette_tick .mpc` (le ZIP contient `sfx_roulette_tick.mpc`).
- 1 fichier non `.mpc` : `m_minigame_water.vxn` (copié dans `audio/extra/`,
  absent du manifeste).
- Déclarés hors manifeste : `m_lose`, `m_minigame_water`, `sfx_roulette_tick `
  (3). Manifeste hors XML : `sfx_roulette_tick` (1).

## Commandes

```bash
python3 -m unittest discover -s tools -p 'test_infra_audio.py' -v
python3 tools/audio_coverage.py ~/iav-cache
python3 tools/audio_coverage.py ~/iav-cache --json /tmp/audio-coverage.json
```

## Limites

- Le scan des tables ne couvre que les chaînes ASCII préfixées `sfx_`/`m_` ;
  une référence formatée (`sfx_dive_stroke_%02d`) reste un préfixe, non un
  label complet.
- Les références du binaire `libiceage.so` (chaînes `sfx_*`/`m_*` hors
  tables) ne sont pas relues par l'outil ; elles restent documentées dans
  `research/34-audio-jeu.md`.
- L'outil ne décode pas l'audio : il vérifie la présence des WAV et la
  correspondance des noms uniquement.
- Aucun fichier audio ni extrait du cache n'est versionné ; le rapport JSON
  doit rester hors du dépôt.
