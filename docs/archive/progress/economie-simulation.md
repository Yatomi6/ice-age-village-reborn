# E3 — Commerce et production déterministes

Branche `agent/economie-simulation`, base initiale `13a1dc0af1d012054ad20da34740f99efd52b5a1`. Rebasée après intégration de T1 sur `7ba5dd73fd1417dd24bbea6f9a54e4e4c1b776f6` pour lever le chevauchement de lib.rs. Aucun chemin partagé après rebase.

## Intégration

- `crates/reborn-core/src/lib.rs` ajoute `Catalog::from_elements` pour lire seulement `21_001` et `CollectError::TimeOverflow`.
- `crates/reborn-core/src/simulation.rs` contient l'API E3 et six tests synthétiques. Le démarrage J1 par `Simulation::start` conserve le modèle historique de prix en pièces et son cycle. Aucun changement dans le client ou dans les formats.
- Pour E3, passer à `Commerce::new` le résultat de `shop::parse_market_prices` sur `21_002` ou un marché étendu, le pourcentage global, les lignes de `tables::parse_indexed_floats` sur `21_000` et `Vip::for_level` sur les bénéfices de `21_023`. Fournir la clé exacte du niveau et l'activation d'ENHANCEMENT. Un seul enregistrement par nom, sans arbitrage entre offres concurrentes.
- Initialiser les soldes 0 et 1 dans `Game`, 3 et 5 dans `Commerce`, les seuils de `21_011` par `Game::set_level_steps` et le stock facultatif par `with_inventory`. Appeler `Commerce::start` avec la grille déjà occupée et un `Site` par objet dans l'ordre de la carte. Comme en J1, les coordonnées de carte et les tuiles sont deux entrées distinctes. Les indices suivants changent après vente ou rangement.
- `tick` et `Checkpoint::resume` reçoivent des millisecondes absolues. La reprise conserve les échéances, sites, offres, soldes, bonus et quantités en mémoire. Utiliser les mêmes définitions de quêtes et d'éléments. Aucun encodage de ces compléments dans les champs opaques du jeu.

## Sources et limites

- [B2 §§1–4 et 7](../../../research/33-boutique-inventaire.md), confiance haute pour les calculs de `shop`, les débits, les quantités et le remboursement en pièces. `placement_cost` sélectionne le slot 5 si tag 2. Un slot brut hors 0, 1, 3 et 5 est refusé, y compris flags 2 sans tag 2. Disponibilité par niveau et fenêtres Unix supposées en secondes, confiance moyenne. L'achat animal regroupe placement et confirmation du membre initial. `quote` chiffre les autres membres avec les clés 798 à 800 sans modifier la famille.
- Un monde par simulation. L'import consomme uniquement les quantités, sans métadonnées ni écriture de sauvegarde. `store` exige la taille réelle de la famille fournie par l'appelant. Replacer depuis le stock démarre un nouveau cycle sans débit ni nouvelle XP d'achat. Conservation du temps en stock et XP de replacement à vérifier. Les quêtes de vente 2/44 et le maximum historique d'aura ne sont pas simulés.
- [B2 §§5–6](../../../research/33-boutique-inventaire.md), confiance haute pour les auras, les bâtiments fun et les indices corrigés de `21_001`. Durée `ints[0]`, XP d'achat et vente `[3]`, pièces et XP de récolte `[4..=5]`, aura `[7]`. [E1 §§1.2, 2 et 3](../../../research/24-economy.md), confiance moyenne pour le choix de la première durée des animaux, haute pour le plafond, les pourcentages VIP et les formules de récolte. Seuls animaux et bâtiments fun produisent. `collect_at_stage` reçoit l'étape et le bonus additionnel de l'étape 4. `collect` utilise le rendement de base. Les montants renvoyés sont bruts avant plafonnement et hors récompense de quête.
- Hypothèses à contrôler en jeu avec une capture horodatée de part et d'autre d'une reprise hors ligne — une seule récolte en attente comme en J1, nouveau départ au ramassage, aura courante avant VIP pièces, niveau VIP fixe. Aucun cumul de cycles, rush, prime de niveau ou accès au cache dans la simulation.

## Vérification

- `bash tools/agent.sh env cargo test --locked -p reborn-core` — 48 tests unitaires après intégration de T1, 4 d'animation et 8 de grille réussis. Comparaison continue/reprise, refus avec égalité des points de reprise, ventes et tuiles, stock partiel, VIP, quêtes, plafond et débordement temporel.
- `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-core/src/simulation.rs` et `git diff --check`.
- `./dev agent check` lance `bash tools/check.sh`. Build, tests, Clippy et 24 tests Python réussis. Un test Rust ignoré dans le workspace, avertissements Cargo et Clippy préexistants.
