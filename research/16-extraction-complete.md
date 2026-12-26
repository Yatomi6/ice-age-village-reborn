# 16 — Extraction complète des fichiers du jeu

Vérifié le 26 décembre 2026. Tous les assets de l'APK possédé par l'utilisateur
sont extraits dans les caches locaux (hors dépôt Git).

## Inventaire

| Source | Traitement | Résultat |
|---|---|---|
| `assets/` : 73 groupes (231 fichiers) | `tools/aurora_extract.py` | 71 archives AuroraX → **741 blobs** ; 2 fichiers bruts (`raw_0.bin`, `raw_999.bin`, ce dernier = manifeste d'archives) |
| `reborn-import` | décode BSPRITE (ETC1+alpha) | **149 textures PNG** + 149 métadonnées (`~/iav-cache/textures`, `meta`) |
| Archive 21 (31 blobs) | XTEA sauf `21_010` en clair | **31 tables** dans `~/iav-cache/tables` |
| `21_010` | liste noire de mots UTF-8, 8 langues | **5 038 mots** → `~/iav-cache/wordlist/<lang>.txt` (`tools/wordlist_extract.py`) |
| `22.pak_000..015` | `.LANG` | **16 langues**, 13 784 entrées chacune → `~/iav-cache/lang` |
| Packs audio (`20000..20003` + `20.split_0001..0006`) | `tools/audio_extract.py` | **381 `.mpc` → WAV** ; `soundsInfo.dat` et `m_minigame_water.vxn` dans `audio/extra/` |
| `iav_data.amz` | `amz.rs` | **146 entrées** (toutes celles de l'en-tête) dans `~/iav-cache/amz` |

Notes :
- Les 62 en-têtes ZIP locaux supplémentaires dans `iav_data.amz` sont les `.mpc`
  du pack audio DLC contenu dans `20.split_*` : ils ne sont pas manquants.
- 131 blobs ont un en-tête BSPRITE mais aucune charge de pixels (fichiers de
  66 à 572 octets, stubs/placeholders) : ils ne produisent pas de texture.
- 212 `.mpc` cités dans le `soundpack` XML ne sont pas présents dans l'APK
  (contenu DLC/serveur) ; l'extraction de ce qui est livré est complète.

## Vérification

```bash
python3 tools/verify_extraction.py
# assets: 73 groups = 71 aurorax + 2 raw
#   aurorax blobs expected: 741, missing: 0
# audio: 381 wav, missing from pack: 0
# amz: 146 entries, missing: 0
# cache: 149 textures, 31 tables, 16 lang files
# RESULT: OK - all game files extracted
```

## Reproduction complète du cache

```bash
python3 tools/aurora_extract.py ~/apks/iav_assets/assets ~/iav-extracted
cargo run -p reborn-import            # textures, meta, tables, lang, amz, index.json
python3 tools/wordlist_extract.py     # 21_010 → ~/iav-cache/wordlist/
python3 tools/audio_extract.py        # 381 WAV + extra/
python3 tools/verify_extraction.py    # contrôle de complétude
```
