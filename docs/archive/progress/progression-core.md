# L2 — Progression, niveaux et déblocages (`reborn-core::progression`)

- Base : `feae992` (`agent/progression-core`)
- Périmètre : `crates/reborn-core/src/progression.rs` (nouveau), export dans
  `crates/reborn-core/src/lib.rs`, tests unitaires dans le module,
  `docs/progress/progression-core.md`.
- Modèle :
  - `LevelCurve` : seuils `21_011` (`parse_levels` + `level_steps`), niveau max
    = nombre de paliers + 1 (25 avec la table livrée), refus des courbes vides
    et des seuils nuls.
  - `Progression` : niveau/XP avec report du reliquat, temps injecté par
    `tick`, refus des états invalides (`InvalidLevel`, `XpOverflow`), `add_xp`
    sans récompense et `add_xp_with_rewards` avec événements `LevelUp`
    horodatés. À niveau max, l'XP continue de s'accumuler sans palier.
  - Récompenses de niveau : base de pièces fournie explicitement par
    l'appelant (`LevelUpPolicy::base_coins`) ; bonus `21_023` kind 14
    `coin_level_up` résolu par clé VIP exacte via `21_025` (`VipLabels`) ;
    formule `vip_adjust_percent` (troncature flottante du jeu). Les clés VIP
    ne s'additionnent pas entre niveaux (même règle que `simulation::Vip`).
  - Déblocages : paliers `21_018` (`parse_unlock_tiers`, `check_unlock_tier`,
    `unlocked_tiers`) ; prérequis de quêtes `21_003` (`check_quest_prereqs`,
    modes 0/3 ignorés, 1 quête terminée, 2 niveau minimum, autres modes
    refusés) ; condition de niveau d'achat d'un élément via
    `21_002.category` (`element_min_level`, `check_element_unlock`,
    `flags == 0` uniquement).
- Provenance et confiance : constantes `*_SOURCE` / `*_CONFIDENCE` dans le
  module. Confiance haute : seuils `21_011`, formule VIP, prérequis de quêtes,
  champ `level` de `21_018`. Confiance moyenne explicite : bonus de pièces de
  niveau (`21_023` kind 14), labels VIP (`21_025`), niveau minimum boutique
  (`21_002.category`), champs `a/b/c/flags` de `21_018` (bas, conservés bruts).
- Limites :
  - La base des pièces reçues à la montée de niveau n'est pas décodée dans
    l'APK : sans `base_coins`, `LevelUp::reward` vaut `None` (aucune valeur
    inventée).
  - `21_029` (montants par niveau, ressource `903`) n'est pas utilisée : sa
    sémantique reste basse (research/24 §1.5).
  - Le niveau requis des objets achetés dans une autre devise que les pièces
    (`flags != 0`) n'est pas décodé : `element_min_level` renvoie `None`.
  - Le mode 4 des prérequis de quête est absent de la table livrée et refusé
    plutôt que deviné.
  - Tests synthétiques uniquement ; aucune vérification en jeu sur l'APK.
  - Pas d'intégration aux sauvegardes ni au client app (hors périmètre).
- Vérifications : `bash tools/agent.sh env cargo test --locked -p reborn-core`
  (8 tests `progression` en plus des tests existants, succès) ;
  `./dev agent check` (succès).
