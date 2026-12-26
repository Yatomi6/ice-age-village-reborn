# R13 — Inventaire des libellés `.LANG` de l'UI Reborn

- **Branche** : `agent/libelles-ui-reborn`
- **Base** : `main` (commit de base du worktree, voir `git merge-base main HEAD`)
- **Date** : 26 décembre 2026
- **Statut** : terminé (outil + rapport + tests)

## 1. Résultat

| Livrable | Chemin | Contenu |
|---|---|---|
| Outil | `tools/ui_reborn_labels.py` | Inventaire par écran des clés `.LANG` (stdlib uniquement) |
| Rapport | `docs/design/ui-reborn-libelles.md` | Tableaux par écran (10 écrans), provenance, écarts, limites |
| Tests | `tools/test_infra_ui_labels.py` | 24 tests synthétiques, sans cache réel |
| Note | `docs/progress/libelles-ui-reborn.md` | Ce fichier |

### Outil

`tools/ui_reborn_labels.py` :

- lecture des blobs `.LANG` du cache local (`~/iav-cache/lang/22.pak_000.bin`
  pour l'anglais, `22.pak_001.bin` pour le français) ; dossier surchargeable
  par argument positionnel ou `--lang-dir`, noms de blobs par `--en-blob` /
  `--fr-blob` ;
- catalogue `SCREENS` de 10 écrans (HUD village, boutique, inventaire,
  collections, nurserie, carte/social, mini-jeux, pause/options, VIP/IAP,
  statut/dialogue), 303 clés au total, plus des familles (préfixes) comptées
  dans le blob EN ;
- pour chaque clé : texte EN, texte FR, statut (`ok`, `empty_en|fr|both`,
  `missing_en|fr|both`) et provenance (`22.pak_000/001` ou « à confirmer ») ;
- sorties Markdown (`--md`, `--keys-only`) et JSON (`--json`), sinon résumé
  Markdown sur stdout ; `--list-screens`, `--screen` (répétable), `--strict` ;
- codes retour : `0` succès, `1` problème détecté avec `--strict`, `2` blob
  introuvable ou écran inconnu ;
- API importable pour les tests : `parse_lang`, `load_lang`, `LangFile`,
  `build_report`, `render_markdown`, `render_json`, `has_problems`,
  `select_screens`, `SCREENS`, `main`.

Le parseur reprend celui de `tools/lang_extract.py` (`u16 id_len | clé |
u16 text_len | texte | u32 section`, terminateur `00 00 00 1c`) et ajoute le
compte des doublons (première valeur conservée) et des textes dont les octets
UTF-8 n'ont pas survécu au décodage (`suspect`).

### Résultats sur le cache local

- `22.pak_000.bin` (EN) et `22.pak_001.bin` (FR) : 13 784 entrées chacun,
  0 doublon, 0 texte suspect ; 1 414 (EN) / 1 413 (FR) textes vides.
- Inventaire : 10 écrans, **303 clés, 303 présentes et non vides en EN et
  FR**, 0 absente, 0 vide (`--strict` sort en code 0).
- Les textes vides des blobs sont concentrés hors UI : `Quest_Hint_*`
  (554 en EN) et `Quest2_*` / `Quest3_*`.
- L'outil a détecté une erreur de catalogue pendant la mise au point :
  `MessageIAP_Main_NeedMoreCoins` n'existe pas, la clé réelle est
  `MessageIAP_Main_NeedMoreCoin` (corrigée).
- Libellés visibles sur capture sans clé `.LANG` unique (documentés « à
  confirmer » dans le rapport §4) : compteur « X/Y Unlocked » de la boutique
  (seule `MarketUnlocked` existe), compteur « N / M » des objectifs de quête,
  « xN » de l'inventaire, coche de collection. L'onglet « Costs real money »
  (#18) n'a que la clé `IOS_IAPL_RealMoney`, préfixée iOS.

## 2. Décisions

- **Aucun texte long recopié dans le dépôt** : les tableaux du rapport
  contiennent la clé + le libellé court (≤ 70 caractères) et renvoient au
  cache local pour les textes longs ; la sortie complète de l'outil reste
  locale et son en-tête Rappelle de ne pas la committer (règle 1 d'AGENTS.md,
  dépôt public).
- **Rattachement clé → écran déduit** des libellés et des captures, marqué
  confiance moyenne : le bloc UI de `libiceage.so` n'est pas décompilé
  (`research/30-interface-1to1.md` §2). Aucune clé n'est présentée comme
  rattachée par le code.
- **Familles par préfixe** pour les grandes familles (`Dialog_`, `VIP_`,
  `MessageIAP_`, `Minigame_`, `Collection_Collect_`…) : comptées, non
  listées clé par clé, pour garder le rapport lisible.
- Le catalogue vit dans l'outil (pas de fichier de données séparé) : les
  tests synthétiques peuvent injecter leurs propres écrans via
  `build_report(..., screens=...)`.

## 3. Commandes et tests exécutés

```bash
bash tools/agent.sh env python3 -m unittest tools/test_infra_ui_labels.py
# Ran 24 tests ... OK

bash tools/agent.sh env python3 tools/ui_reborn_labels.py --strict >/dev/null
# 10 écran(s), 303 clé(s), 303 OK, 0 problème(s) ; exit 0

bash tools/agent.sh env ./dev agent check
# vert (voir §5)
```

Vérifié : `python3 -m unittest discover -s tools -p 'test_infra*.py'` (via
`./dev agent check`) inclut la nouvelle suite ; les tests n'ouvrent aucun
fichier du cache réel (blobs synthétiques dans un dossier temporaire).

## 4. Limites

- Le rattachement clé → écran reste à confirmer par le code ou une capture
  par écran (options/pause n'a aucune capture dédiée).
- Les familles comptées par préfixe peuvent déborder sur d'autres écrans
  (ex. `Market` englobe `MarketHatch_*`, rattaché à la nurserie).
- Les écrans hors périmètre (succès, événements, courrier, tutoriel, COPPA,
  crédits) sont seulement comptés, pas inventoriés clé par clé.
- Aucune valeur de gameplay (prix, durées, niveaux) n'est déduite des
  libellés.
- Clés spécifiques plateforme (`IOS_*`, `Android_*`) : le choix pour Linux et
  Android reste à arbitrer.

## 5. Prochaine vérification

- Rejouer `python3 tools/ui_reborn_labels.py --strict` après toute évolution
  du cache local (nouvelle version d'APK) pour détecter les clés disparues.
- Confirmer, écran par écran, le rattachement des clés lors de
  l'implémentation UI (C9..C13) et mettre à jour `SCREENS` dans l'outil si un
  écran utilise d'autres clés.
- Trancher la question des clés `IOS_*` / `Android_*` pour l'onglet
  « Costs real money » de la boutique en argent réel.
