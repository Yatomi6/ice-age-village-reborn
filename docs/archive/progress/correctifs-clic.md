# C1 — Correctifs client rapides (PC-06, PC-08, PC-11, PC-18)

- **Branche** : `agent/correctifs-clic`
- **Base** : `1d2bfec` (Attribue R12, C1 et C2)
- **Périmètre** : `crates/reborn-app/src/main.rs`,
  `research/54-formatage-lang.md`, `docs/progress/correctifs-clic.md`.
  (`scene_ui.rs` non modifié : les libellés concernés vivent dans `main.rs`.)

## Résultats

### PC-06 — Clic sur le sol vide = aucun effet

- Suppression complète de la branche `else if !shop.is_empty()` du clic monde
  (`main.rs`, ~l. 4520) : plus d'`attempt_buy` implicite, plus de calcul de
  cellule par projection inverse, plus de déplacement de `place_cursor`.
- Extraction testable : `nearest_object_hit` (objet le plus proche dans le
  rayon `WORLD_CLICK_RADIUS = 18.0` × `scale.max(0.5)`, valeur R6 d'origine) et
  `world_click` → `WorldClick::{Collect, Select, Nothing}`.
- Le curseur de placement (`place_cursor`) n'est toujours déplacé que par les
  actions de placement explicites (flèches en mode placement, boutique via
  `Entrée`) ; la collecte reste limitée à un clic sur un objet prêt.

### PC-08 — Chaînes `.LANG` à substituants

- Nouveau formateur `format_lang(raw, lang, args)` : `\n`/`\t` décodés,
  icône inline `\[nn]` → libellé localisé de la ressource
  (`\[22]` pièces, `\[29]` glands, `\[50]` cœurs ; ids inconnus retirés),
  `%i`/`%d`/`%s` consommés dans l'ordre.
- Si un substituant n'a pas de valeur → `None` : `label()` retombe sur son
  libellé de repli (souvent `""`), donc la chaîne est **masquée** au lieu
  d'afficher un jeton brut. `Quest_SkipBTN` (FR « Passer pour %i\[29] ») est
  donc masqué tant qu'aucun prix de passe n'est décodé.
- Convention, provenance et confiance : `research/54-formatage-lang.md`.

### PC-11 — Confirmation d'achat distincte

- Nouvel état `PurchaseConfirm` (`pending: Option<String>`) : `Entrée` sur
  l'objet sélectionné arme la confirmation (bouton `Confirmer`, bandeau
  `Confirmer : <nom>`, journal `shop confirm: <name>`, son
  `sfx_ui_select`) ; un second `Entrée` sur le **même** objet appelle
  `attempt_buy`.
- Annulation sur changement d'onglet (`←`/`→`), de ligne (`↑`/`↓`), clic de
  sélection ou `Échap`.
- Libellé : clé `.LANG` existante `MessageCoppa_Confirm` (FR « Confirmer »,
  `22.pak_001`) — aucune clé propriétaire inventée. Confiance moyenne :
  l'écran de confirmation original n'a pas de capture ; comportement
  documenté dans `research/54-formatage-lang.md` §4.

### PC-18 — Plus de repli silencieux `unwrap_or_else(|| name.to_string())`

- Nouveaux helpers `element_name` (nom `.LANG` formaté, `None` si clé absente
  ou vide) et `element_label` / `missing_name_label` : repli sur le libellé
  générique localisé `MessageQuestionMark` (FR « ? ») + diagnostic journalisé
  hors capture `loc key missing for <name>` (niveau `info`).
- Sites convertis : liste et fiche détail de la boutique, espèce de la
  nurserie, animaux et bonus de collection. Aucun identifiant `ani_*`/`deco_*`
  ne peut plus être affiché en mode normal.

## Tests exécutés

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_tests`
  (nouveaux tests : `empty_ground_click_has_no_effect`,
  `lang_format_substitutes_tokens_and_masks_missing_values`,
  `missing_loc_key_uses_generic_localized_label`,
  `shop_purchase_requires_a_distinct_confirmation`).
- `./dev agent check` — **OK**, 52 tests Rust + suite outillage, 0 échec.
  Clippy ne signale que 2 avertissements préexistants dans `main.rs`
  (`if let` ligne 3458, `collapsible_if` ligne 4135), hors périmètre.

## Limites

- Pas de vérification visuelle (capture navigateur/écran) : les correctifs sont
  couverts par tests unitaires et par lecture du code de rendu ; le rendu
  icône des `\[nn]` n'est pas restauré (substitution par le libellé localisé).
- Le bouton de scène `confirm` de la boutique (`Controls`) reste purement
  visuel : seule la touche `Entrée` déclenche l'achat confirmé.
- La séquence `%S`/`%G`/`%U`… reste littérale (aucun usage UI concerné).

## Prochaine vérification

Lancer le client avec `REBORN_LOG=info` sur un profil de test : cliquer sur le
sol vide du village (journal vide, pas de `buy refused`), ouvrir la boutique et
appuyer deux fois sur `Entrée` (bandeau `Confirmer : …` puis achat), et
contrôler le panneau Quêtes (aucun jeton `%i`/`\[29]` affiché).
