# ART07 — Traductions et paramètres dynamiques (remise)

Remise du 28 décembre 2026, base `716db9e5229ed6255a814049aa041b6aaa135a89`,
branche `agent/ui-art07`, worktree isolé. Écriture limitée à
`crates/reborn-app/src/ui_reborn.rs` et à cette note. Travail sans Ghidra,
sans comparaison ni estimation sur capture, tests synthétiques sans cache.
Aucune donnée propriétaire dans Git : les tables `.LANG` locales n'ont été
lues qu'en lecture seule pour établir les constats (comptages uniquement).

## Décisions

Deux défauts établis dans `ui_reborn.rs`, corrigés sous forme de garde
défensive et de fonction paramétrée :

1. **Clé technique affichée par `localized`.** `localized` filtrait seulement
   le texte vide ; une valeur de `.LANG` qui recopie la clé demandée (table
   incomplète) était rendue telle quelle. `main::banner_label` (main.rs l. 2038)
   applique déjà la garde `s != k` localement, pour un seul appelant : la
   convention existait donc mais pas dans le helper partagé. `localized`
   rejette désormais une valeur dont la forme réduite est égale à la clé.
2. **Libellés paramétrés masqués (pluriel, compteur, nombre long).**
   `localized` ne prenait aucun argument : toute valeur portant `%i`/`%d`/`%s`
   rendait `None` (masquage PC-08), ce qui laissait l'appelant sans texte —
   une action devient anonyme. Ajout de `localized_args(lang, key, args)`, qui
   passe les arguments à `format_lang` et applique les mêmes rejets ;
   `localized` en est le cas sans argument. Le masquage sans argument est
   conservé (aucun jeton brut à l'écran).
3. **Espace insécable remplacée par le repli dans `replace_missing_glyphs`.**
   Seuls `\n` et `\t` étaient préservés. L'atlas `1_000` n'a pas de glyphe pour
   U+00A0 ni U+202F (`research/25`, vérifié dans `fonts/glyph-map.json` du cache
   local en lecture seule) alors que 242 valeurs françaises contiennent une
   espace insécable : un appelant passant un prédicat « glyphe seulement »
   remplaçait ces espaces par `?`. Toute espace (`char::is_whitespace`) est
   maintenant conservée. `renderable` (main.rs l. 319) incluait déjà les
   espaces dans son prédicat : aucun changement pour ce site.

`localized` ne cache rien : la table passée est relue à chaque appel, le
changement de langue (bascule de `lang` dans main.rs l. 4957) est donc pris en
compte à chaud sans état résiduel.

## Constats

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Table `{"MessageHUD_Quest": "MessageHUD_Quest"}` (entrée non traduite) | `ui_hud::draw_localized`, `scene_ui`, `ui_minigames`, `main::banner_label` (filtre local) | `ui_reborn::localized` | `.LANG` locale (aucune valeur = clé dans les 16 langues locales ; cas synthétique) | `None`, jamais la clé à l'écran | Avant : `Some("MessageHUD_Quest")`. Après : `None` (test `localized_never_shows_the_technical_key_and_formats_numbers`) | Élevée (code + test) |
| 2 | `{"HUD_Count": "Count %i"}` | `localized_args` (nouveau), `localized` | `ui_reborn::localized_args` → `format_lang` | Chaîne `.LANG` synthétique | `Count 1`, `Count 1234567890123456789` avec argument ; `None` sans argument | Conforme (même test) | Élevée |
| 3 | `{"Empty": "   ", "TokenOnly": "%s"}` | `localized` / `localized_args` | idem | Synthétique | `None` (masquage PC-08, jamais `%s` brut) | Conforme (même test) | Élevée |
| 4 | `{"MessageHUD_Quest": "Quetes"}` puis table substituée `"Quests"`, clé vidée dans la seconde | appelants localisés (rendu par image, `lang` remplacé à chaud en main.rs l. 4957) | `localized`, `localized_args` | Deux tables synthétiques | La nouvelle table est relue, une clé vidée masque le libellé au lieu de garder l'ancienne langue | Conforme (test `localized_labels_follow_a_hot_language_change_without_cache`) | Élevée (module) ; bascule complète du client non rejouée (hors périmètre) |
| 5 | `"a\u{a0}b"`, `"a\u{202f}1"`, `"a  b"`, `"a€b"` avec prédicat lettres seules | `renderable` (main.rs l. 325), test | `ui_reborn::replace_missing_glyphs` | Glyphes atlas `1_000` (`research/25`) | Espaces conservées, seul `€` remplacé par `?` | Avant : `a?b` pour U+00A0. Après : `a\u{a0}b`, `a?b` pour `€` (test `glyph_replacement_keeps_every_whitespace_character`) | Élevée |
| 6 | Libellé long synthétique + nombre long `Count 123456789012345` | `fit_label` / `wrap_label` appelés par les panneaux | `label_scale`, `fit_label`, `wrap_label` | Largeur synthétique 10 px/caractère | Réduction puis troncature `...` dans la largeur de l'enfant ; repli multi-lignes sans perte de mot | Conforme (test `wide_localized_labels_and_long_numbers_fit_the_child_width` ; tests existants `labels_shrink_to_the_minimum_then_truncate`, `accented_text_and_large_numbers_wrap_without_loss`, `long_language_labels_fit_child_width_at_useful_sizes` cités) | Élevée |

Le test existant `hud_labels_are_formatted_from_language_entries_only` reste
vert (clés du HUD, `HUD_Count` formaté par `format_lang`, clé absente → `None`).

## Points ouverts et limites

- **Deux valeurs `.LANG` locales** (`Lottery_TreasureHunt_Minigame_Next_Button`,
  `Lottery_TreasureHunt_Reward_Button_Next`, EN et FR) gardent un crochet `[`
  ou `]` après retrait des jetons `\[nn]` (jeton mal formé). `localized` ne
  filtre pas les crochets : les masquer changerait le comportement sans preuve
  du rendu d'origine. Point laissé ouvert (propriétaire : écran loterie / EXT).
- Les séquences non décodées `%G`, `%U`, `%c`… restent littérales
  (`research/54` §6), et les marqueurs `\1...\0` ne sont pas interprétés.
- Le branchement des libellés paramétrés dans les appelants de `main.rs` est
  hors périmètre (voir ci-dessous).
- Le changement de langue n'a été vérifié qu'au niveau du module (tables
  substituées) ; le parcours client complet (options → bascule → retour) relève
  d'EXT03 et n'a pas été rejoué ici.

## Branchement attendu dans `main.rs` (à faire par l'intégrateur)

- Fonction : `ui_reborn::localized_args(lang: &HashMap<String, String>, key: &str, args: &[String]) -> Option<String>` (et `ui_reborn::localized`, inchangée de signature).
- Site d'appel proposé : `main::label` et les libellés paramétrés
  (`draw_shop_panel`, `quest_detail`, `xp_summary`, `hud_name`) qui
  appellent aujourd'hui `format_lang(raw, lang, &[])` ou `localized` sans
  argument pour une chaîne portant `%i`/`%d`/`%s` ; `banner_label` peut
  retirer son filtre `s != k`, désormais assuré par `localized`.
- Test attendu : un libellé `.LANG` synthétique à substituant (pluriel
  `%i`) rendu par l'appelant avec son argument (ex. `Count 3`), et une clé
  dont la valeur recopie la clé qui rend `None` puis le repli générique.

## Fichiers modifiés

- `crates/reborn-app/src/ui_reborn.rs` : garde anti-clé technique et
  `localized_args` (l. 363-388), préservation de toute espace dans
  `replace_missing_glyphs` (l. 919), quatre nouveaux tests
  (`localized_never_shows_the_technical_key_and_formats_numbers`,
  `localized_labels_follow_a_hot_language_change_without_cache`,
  `wide_localized_labels_and_long_numbers_fit_the_child_width`,
  `glyph_replacement_keeps_every_whitespace_character`).
- `docs/progress/ui-art07.md` : cette note.

## Commandes réellement exécutées

- `git status -sb` → branche `agent/ui-art07` sur `716db9e`, propre avant travaux.
- `./dev agent conflicts --mine` → `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn` →
  avant correctif : 27 passés puis 3 échecs des nouveaux tests (clé technique
  rendue, espace insécable remplacée, repli de texte large) ; après correctif :
  **31 passed, 0 failed**.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` → **299 passed,
  0 failed,** 1 ignoré.
- `bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets` →
  aucun avertissement sur `ui_reborn.rs` (avertissements préexistants ailleurs).
- `rustfmt --check --edition 2021 crates/reborn-app/src/ui_reborn.rs` → conforme.
- `./dev agent check` → code retour 0 (299 tests `reborn-app`, 143 tests
  d'infrastructure Python, build et Clippy).
- Relecture de `.gitignore` et `tools/infra/guard.py` : les chemins commités
  ne sont ni privés ni binaires.

## Prochaine contrôle

Rejouer en profil isolé le parcours options → changement de langue → retour
(EXT03), et brancher `localized_args` dans les libellés paramétrés de
`main.rs` avec le test attendu ci-dessus.
