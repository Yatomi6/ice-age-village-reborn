# FAU01 — Correspondance espèce, fiche et variante

Remise du 28 décembre 2026, base `76fc0bb4116340028b8e16974102859d60fd61c1`,
branche agent/ui-lot-art01-fau01, worktree isolé. Écriture limitée à
`crates/reborn-formats/src/tables.rs` et à cette note. Travail sans Ghidra,
sans capture ; tests sur données synthétiques sans cache.

## Décisions

1. **Clé de jointure élément ↔ fiche boutique** — le nom logique de l’élément
   (`ElementDef.name` / `ShopEntry.name`) est la clé stable. Le champ `id` de
   `21_002` n’est pas une clé fiable : sur la table locale en lecture seule, il
   ne correspond pas au champ `v110` de `21_001` et comporte une collision
   entre deux fiches. La clé `loc_key` n’est pas une identité : plusieurs
   enregistrements partagent la même clé de libellé traduit.
2. **Identité stable par fiche** — ajout de `ElementIdentity` et
   `element_identities` : une entrée par enregistrement avec `key` (nom
   logique), `record_index` et `variant = (sprite_id, anim)`. Deux homonymes
   traduits ou un adulte et son petit restent des fiches distinctes même si le
   texte affiché est identique.
3. **Jointure sans perte** — `ElementCardLink` et `link_shop_cards` conservent
   toutes les fiches `21_002` dans leur ordre, indiquent l’index d’élément
   résolu ou `None` si absent, sans déduire une espèce à partir d’un texte.
4. **Niveaux animaux** — `animal_tier_for_level` résout un palier par ses
   bornes numériques inclusives (`level_min..=level_max`) uniquement. Le nom
   traduit du palier n’est jamais utilisé. Un niveau absent, hors plage ou une
   borne malformée (`min > max`) rend `None`.
5. **Aucun branchement `main.rs`** — les helpers sont exposés par
   `reborn-formats::tables` pour `VIL03` et `NUR03` ; aucun site client n’est
   modifié dans ce lot.

## Constats et mesures

| Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|
| Trois fiches synthétiques avec même `loc_key`, dont bébé et adulte | Test `identity_tests` | `element_identities` | Enregistrements synthétiques | Trois identités distinctes, clés/variantes conservées | `("ani_a", 0, (1001, 2))`, `("ani_b", 1, (1002, 5))`, `("ani_a_baby", 2, (1001, 2))` | Élevée (code + test) |
| Quatre fiches boutique dont deux même `id` et une sans élément | Test `identity_tests` | `link_shop_cards` | Fiches synthétiques | Jointure par nom, ordre conservé, absente marquée `None` | Index `Some(0)`, `Some(1)`, `Some(2)`, `None` ; variantes correctes | Élevée (code + test) |
| Tables locales `21_001`/`21_002` lues en lecture seule | Analyse ponctuelle hors dépôt | noms logiques | Cache local | Vérifier la clé de jointure | Toutes les fiches boutique retrouvent un élément par nom ; `id` non fiable ; `loc_key` dupliquée | Élevée (comptage local, aucun identifiant recopié) |
| Paliers synthétiques 1–10 et 21–30 avec libellé identique | Test `identity_tests` | `animal_tier_for_level` | Enregistrements synthétiques | Bornes numériques seules, niveau absent → `None` | 1/10 → palier 1, 21/30 → palier 2, 0/15/36 → `None`, plage `40..35` jamais retenue | Élevée (code + test) |

## Fichiers modifiés

- `crates/reborn-formats/src/tables.rs` : `ElementIdentity`,
  `element_identities`, `ElementCardLink`, `link_shop_cards`,
  `animal_tier_for_level`, module de tests `identity_tests`.
- `docs/progress/ui-fau01.md` : cette note.

## Commandes réellement exécutées

- `git status -sb` avant FAU01 → branche propre après commit ART01
  `1ea2e7a`.
- `./dev agent conflicts --mine` → `0 shared path(s)` (vérifié avant lot).
- `bash tools/agent.sh env cargo test --locked -p reborn-formats identity_tests`
  → 2 passed, 0 failed.
- `bash tools/agent.sh env cargo test --locked -p reborn-formats` →
  74 passed, 0 failed, 1 ignored (dans la lib ; 2 + 6 tests d’intégration passés,
  1 ignored).

## Limites

- Les paliers `21_030` ne portent pas de référence directe vers une espèce :
  le lien espèce ↔ variante reste porté par `21_001` (`name`, `sprite_id`,
  `anim`). La sémantique des tableaux d’identifiants internes du palier reste
  non confirmée (`research/19`).
- Bébé et adulte partagent la même variante dans les données locales
  (`research/33` F3) ; aucune preuve de pose distincte n’est apportée ici.
- Aucune modification du client : `./dev build` et `./dev smoke` ne sont pas
  requis.

## Prochain contrôle

`VIL03` doit réutiliser `element_identities` / `link_shop_cards` pour suivre
les fiches sans confondre homonymes traduits ni bébé/adulte ; `NUR03` doit
résoudre les paliers avec `animal_tier_for_level` et afficher un état absent
pour un niveau non couvert.
