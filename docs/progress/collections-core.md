# T1 — Collections, succès et événements dans `reborn-core`

- **Branche** : `agent/collections-core`
- **Base** : `main` (`9c1705d`)
- **Périmètre** : `crates/reborn-core/src/collections.rs` (nouveau),
  `crates/reborn-core/src/lib.rs`, `research/31-collections-evenements.md`,
  `docs/progress/collections-core.md`.

## Résultats

- **Collections (`reborn-core/src/collections.rs`)** :
  - `CollectionLog` chargé depuis `21_012` (`parse_collections`) et
    `IceAgeCollections` (`parse_collections_save_with_flags`), états par slot
    `[u32; 4]`, drapeaux monde `[ice, dino]`, file de notifications et
    historique des récompenses.
  - Déclencheur `on_event(entity, template_flag, stage, world)` conforme à
    `FUN_0082fa58` : `template_flag == 0` → état = `stage` (`obj + 0xec`) ;
    sinon → état = `4`. Les collections déjà complètes sont ignorées.
  - Règle de complétion exacte (`FUN_00831ab0`) : slot 0 = 4 ET tous les slots
    requis non vides = 4 (slots vides terminaux ignorés).
  - Récompense `CollectionReward` (glands `+0xc0`, pièces `+0xc4`, bonus `+0xa8`,
    id `+0xcc`) créditée et notifiée uniquement si le drapeau du monde
    correspondant vaut 0. Plafond devise `0x7ff89ec0` exposé par
    `credit_capped`.
  - Sauvegarde `Collections-Version:1.1.7` + 2 drapeaux monde ; version
    inconnue → remise à zéro et marqueur `Collections-Version:Unkno`.
- **Succès (`AchievementLog`)** :
  - Chargement `21_005` + `IceAgeNewAchievements` (`u8 unlocked`), sauvegarde
    compatible ; l'entrée déjà déverrouillée est notifiée au chargement
    (`FUN_00669994` → `FUN_008321a8`).
  - Déclencheurs : kind 1 sur collection référencée complétée, kind 2 sur
    `level >= threshold`. Kind 0 sans déclencheur décodé → `unlock` explicite.
  - File SNS `(sns_id, nom)` pour `gotAchievement(sns, 0xc, sns_id)`.
- **Événements datés** :
  - `EventCalendar` depuis `21_014` (7 thèmes, aucune date locale) ; fenêtres
    `DateWindow` fournies par l'appelant (JSON LiveOps), évaluées avec
    `now_ms` injecté, bornes `[start, end)` (choix explicite documenté).
  - `parse_event_items` pour `21_017` (`FUN_0088cab8`), layout exact confirmé
    octet pour octet sur la table locale ; layout ajouté en
    `research/31-collections-evenements.md` §5.
  - `Currency` (`FUN_006b3c2c`) et plafond devise (`FUN_008085cc`).
- **Aucune valeur de gameplay en dur** : valeurs synthétiques dans les tests,
  tables originales hors dépôt.

## Commandes exécutées

- `bash tools/agent.sh env cargo fmt -p reborn-core`
- `bash tools/agent.sh env cargo test --locked -p reborn-core` → 33 tests
  unitaires + 8 tests d'intégration passés.
- `./dev agent check` → exécuté avant remise.

## Limites

- `21_028` (`CIRCUS`, confiance basse) non modélisé.
- `FUN_004cbab0` (effet annexe pour template non animal) non modélisé.
- `holiday_tokens` de `CollectionReward` toujours 0 (champ `+0xc8` non lu par
  le parseur `21_012`).
- Inclusivité de la borne de fin des fenêtres LiveOps non décompilée
  (confiance basse) ; les dates réelles restent côté serveur.
- `21_005` : `icon_id_1`, `icon_id_2`, `badge_id`, `extra_a`/`extra_b` non
  interprétés (déjà documenté K1).

## Prochaine vérification

- Brancher `CollectionLog` / `AchievementLog` dans `reborn-app` (déblocage
  crédité sur `Game.coins`/`Game.acorns`, catalogue pour `bonus`), puis test
  de playthrough avec une sauvegarde `IceAgeCollections` réelle.
