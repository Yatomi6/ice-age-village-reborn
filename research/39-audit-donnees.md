# 39 — Audit reproductible de conformité des données (Q3)

État observé le 26 décembre 2026. L’outil `tools/audit_donnees.py` inspecte le
cache `~/iav-cache` en lecture seule : il inventorie fichiers/identifiants, compare
les sorties référencées dans `index.json` et détecte statiquement les fonctions
et tests des sources. Il ne lit pas les octets des fichiers du cache, n’exporte
aucun contenu et ne modifie aucun fichier.

## Reproduction

```bash
python3 tools/audit_donnees.py
python3 tools/audit_donnees.py --cache /chemin/vers/cache --repo-root .
python3 -m unittest discover -s tools -p 'test_infra_audit.py'
```

L’audit réel observé trouve 31 fichiers table couvrant `21_000..21_030`, 16
fichiers `.LANG`, 149 PNG avec 149 métadonnées de texture et 146 fichiers
extraits de l’AMZ. La vérification d’index compare les ensembles de noms et ne
révèle aucun nom de fichier ni valeur. Les noms `21_NNN` ci-dessous sont les
identifiants de table, pas des contenus extraits.

## Couverture des tables

| Tables | Parseur détecté |
|---|---|
| `21_000`, `21_001`, `21_009`, `21_011`, `21_014`, `21_015`, `21_019`, `21_029` | `reborn-formats::tables` |
| `21_002` | `reborn-formats::shop::parse_market_prices` (schéma de boutique canonique) |
| `21_003`, `21_004` | `reborn-formats::quests` |
| `21_005`, `21_012` | `reborn-formats::collections` |
| `21_010` | `tools/wordlist_extract.py` (parseur Python, extraction vers fichiers locaux) |
| `21_013` | `reborn-formats::npcs` |
| `21_016` | `reborn-formats::projects` |
| `21_017` | `reborn-core::collections::parse_event_items` |
| `21_018` | `reborn-app::parse_unlock_rules` |
| `21_022..21_025` | `reborn-formats::vip` |
| `21_030` | `reborn-formats::animal_levels` |

Huit fichiers réels n’ont pas de parseur de table enregistré dans ce relevé :
`21_006`, `21_007`, `21_008`, `21_020`, `21_021`, `21_026`, `21_027` et
`21_028`. Les notes décrivent notamment `21_006` comme schéma inconnu et
`21_028` comme valeurs de sens non décodé ; `21_007/008` sont évoqués comme
blobs associés à `IceAgeLostBaby`. Le statut « non enregistré » signifie
qu’aucune API table dédiée n’a été identifiée dans les sources parcourues,
pas que le fichier est inutilisé par le jeu.

Le statut de chaque parseur est une vérification statique du nom de fonction et
du nombre de tests présents dans le module source. Les outils existants
`tables_check`, `tables_new_check`, `quests_check`, `collections_check`,
`elements_check` et `levels_check` permettent de contrôler certaines tables
réelles, mais l’audit ne les exécute pas. Il ne prouve donc pas qu’un parseur
accepte les octets de chaque fichier réel. AucAucun sérialiseur de table n’est identifié comme associé aux parseurs dans cet
audit : round-trip de table démontré **0/31**. Les tests de round-trip de
`IceAgeMap`, `IceAgeCollections`,
`IceAgeNewAchievements`, `IceAgeQuestStatuses` et élevage portent sur les
sauvegardes, non sur les tables; le test des fichiers originaux est ignoré par
défaut et demande `REBORN_CAPTURE_DIR`.

## Champs inconnus et confiance moyenne

- **`21_001`** : `ints[1]` (durée alternative), `ints[2]` (gestation supposée)
  ont une sémantique de confiance moyenne ; `ints[3]`, `ints[6]`, `ints[7]`,
  `v114` et `v118` restent partiellement ou faiblement interprétés.
  Provenance : `research/24-economy.md` §1.2, `research/33-boutique-inventaire.md`.
- **`21_002`** : `flags` et l’usage de quelques champs dérivés restent de
  confiance moyenne. Le champ `tag` de la structure conserve une sémantique
  inconnue/faible. Provenance : `research/24-economy.md` §1.1.
- **`21_005`** : `icon_id_1`, `icon_id_2`, `badge_id`, `extra_a` et `extra_b`
  sont de confiance moyenne ; le déclencheur de l’entrée de kind 0 reste
  moyen. Provenance : `research/31-collections-evenements.md` §2.
- **`21_012`** : le parseur ne modélise pas l’u32 à l’offset `+0xc8` (jetons
  saisonniers, valeur nulle dans la table observée). Provenance :
  `research/31-collections-evenements.md` §1 et commentaire de
  `crates/reborn-core/src/collections.rs`.
- **`21_013` et `21_022..21_030`** : sens de `b/c/d` des villages PNJ,
  valeurs finales VIP et tableaux d’identifiants des paliers animaux restent
  partiellement inconnus ou de confiance moyenne. Provenance :
  `research/19-vip-animal-tiers-npcs.md`.
- **Quêtes `21_003/004`** : le nom sémantique de la monnaie du deuxième champ de
  récompense est moyen ; les kinds de tâches 24 et 45 n’apparaissent pas dans
  les tâches livrées. Provenance : `research/23-quest-rewards.md`.
- **`21_028`** : table sans parseur identifié et dont les valeurs numériques
  restent sémantiquement inconnues. Provenance :
  `research/31-collections-evenements.md` §3.3.
- **BSPRITE** : quatre octets de méta de la queue image et quelques références
  hors plage restent à confirmer. Provenance : `research/05-bsprite-v5.md`.
- Les champs opaques des sauvegardes (`IceAgeMap`, `PlayerVO`, `DTData`) et
  leurs interprétations de temps à confiance moyenne sont hors du cache
  d’assets et ne sont pas audités par l’outil. Provenance :
  `research/27-saves-fields.md`.

## Écarts entre documentation et code

1. `research/24-economy.md` désigne `tables::parse_shop_entries` comme référence
   de `21_002`; `research/33-boutique-inventaire.md` documente le format
   `IceAgeMarketPrices`, implémenté par `shop::parse_market_prices`. Le parseur
   historique `prices::parse_prices` est décrit comme décalé. Pourtant
   `crates/reborn-core/src/lib.rs::Catalog::from_tables` appelle toujours
   `parse_prices`. Le chemin utilisé par l’application est distinct et emploie
   `parse_market_prices`; les consommateurs directs de `Catalog::load` restent
   donc en désaccord avec la documentation.
2. `research/31-collections-evenements.md` documente le champ `21_012 +0xc8`.
   `CollectionDef` ne le contient pas, et le commentaire de `reborn-core`
   indique que cette récompense est toujours zéro dans le cache observé.
3. La description `.LANG` donne le format et un marqueur de fin, mais
   `reborn-formats::lang::parse_lang` retourne un `Vec` sans erreur structurée :
   elle remplace les séquences UTF-8 invalides et abandonne silencieusement
   l’entrée tronquée ou le suffixe malformé. Le contrôle d’import qui vérifie
   seulement que le parseur retourne au moins une entrée ne garantit pas la
   validité de tout le fichier (`docs/import.md`).
4. Les API de `21_017` et `21_018` sont hors de `reborn-formats`
   (`reborn-core` et `reborn-app` respectivement). L’audit les compte pour
   rendre visible cette répartition, mais les parsers de formats et le client
   ne sont donc pas uniformément découplés.

## Limites et confidentialité

L’audit vérifie l’inventaire, l’index, la présence statique des API et les tests
source ; il ne garantit pas la validité des schémas à l’exécution. Les
résultats sur les textures et AMZ ne sont pas une comparaison avec les blobs
APK d’origine, absents du cache d’extraction. Les fichiers `IceAge*`,
l’APK, les tables elles-mêmes, les chaînes localisées et les valeurs de
gameplay ne sont ni nécessaires aux tests synthétiques ni copiés dans Git.
