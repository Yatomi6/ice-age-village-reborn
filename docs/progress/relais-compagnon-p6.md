# Relais `compagnon-p6` — écarts P1, P2, P3

Consigne : [`docs/prompts/relais-compagnon-p6.md`](../prompts/relais-compagnon-p6.md).
Note de recherche : [`research/98-compagnon-p6.md`](../../research/98-compagnon-p6.md).
Digests : [P1](../evidence/P1-vignette.md), [P2](../evidence/P2-rendement.md),
[P3](../evidence/P3-temps.md). Aucune vérification visuelle (consigne).

Les trois fiches de `19_006` sont désormais dessinées dans P6 sur le profil
neuf (`REBORN_HUD_PREVIEW=market`) : vignette du modèle sélectionné, rendement
en pièces et temps de production recalculé à chaque image.

## Résultat par ID

- **P1 — vignette** : `005733a4`, fiche 14. L'objet sélectionné est dans
  l'état `+0xec = 1` sur le profil neuf, ce qui choisit l'animation
  `v12e + 2` (2 pour `ani_sloth`, `v12e = 0`). Le lecteur d'archive est
  `006e1f58(manager, v12c)` → `48_000` (`sprite_archive(100)`), l'animation 2
  pointe la frame 40, premier rectangle `(-29, -90, 56, 110)`, échelle
  `min(1, largeur_fiche / rect.w, hauteur_fiche / rect.h)` et recentrage
  `axis_shift` de `00543434`. Le tout est chargé dans `companion::Panel::load`
  et dessiné par `Sprite::draw_flags`. Test : `picture_animation_follows_selection_state`.
- **P2 — rendement** : `00572dbc`, fiche 16. Base `ints[4] = 50` de
  `21_001`, bonus de décoration nul sur profil neuf ;
  `habitat_yield(base, bonus) = base + (base × bonus) / 100` dans
  `reborn-core::breeding`. Formatage `00730534` dupliqué depuis
  `coin_price.rs` (fichier d'un autre agent, non modifié) avec
  `MainNumberSeperator1000` / `MainNumberSeperator10000`. Le gabarit
  `0059f608` (`016607c6`) est `\[182]+%s` : icône 182 de `24_000`, signe `+`
  puis montant. Tests : `habitat_yield_adds_floor_decoration_percent`,
  `amounts_use_localized_thresholds`.
- **P3 — temps de production** : `005733e4` → `0061a748`, fiche 15.
  `0073dba0` lit l'horloge `00825060` (ms epoch), retranche l'origine
  `objet+8` fixée au placement par `0073d19c`, et compare à
  `ints[0] / UI+0x920` (`UI+0x920 = 1`). Le placement du tutoriel est
  mémorisé dans `loading/p6_clock.rs` au moment où la pose est confirmée
  (`Stage::Placement` → `HabitatDelay`). `production_remaining_ms` est une
  fonction pure testée avec un `now_ms` injecté. Le panneau relit
  `crate::now_ms()` à chaque `draw` : le décompte n'est donc pas figé à
  l'ouverture. Format `0072cb8c(..., restant, 0, 0, 0, 1, 1)` : heures
  non bornées `H:MM:SS`, `M:SS` avec secondes sur deux chiffres, `SS` +
  `GameTimeShortSecond`/`GameTimeShortSeconds` sous la minute (singulier
  pour 0 ou 1 s) ; clé absente → rien (U017). Si restant `< 1`, affiche
  `MessageReady`. Gabarit `MessageContextButtonTimer` `\[183]%s` : icône
  183 de `24_000`. Tests : `production_remaining_is_a_pure_function_of_injected_now`,
  `timer_format_matches_the_native_branches`,
  `remaining_time_updates_with_injected_now`,
  `timer_icon_is_read_from_language_template`.

## Fichiers modifiés

- `crates/reborn-app/src/loading/companion.rs`
- `crates/reborn-app/src/loading/p6_clock.rs` (nouveau, déclaré dans `loading.rs`)
- `crates/reborn-app/src/loading.rs` (déclaration du module + mémorisation de
  l'instant de placement)
- `crates/reborn-core/src/breeding.rs` (`habitat_yield`,
  `production_remaining_ms`)
- `research/98-compagnon-p6.md`
- ce fichier

## Commandes lancées

```bash
python3 tools/cases.py --addr 0x72cb8c --show --lines 1200
python3 tools/cases.py --addr 0x61a748 --show --lines 220
cargo test --locked -p reborn-core breeding::tests
cargo test --locked -p reborn-app loading::
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_BENCH_FRAMES=35 \
  ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Le lancement diagnostic termine sur `35 frames` sans message
`écran de chargement : ressources absentes du cache` : `Panel::load` a bien
chargé `48_000`, les icônes `24_000` 182/183 et le gabarit de temps.
`./dev check` : vert.

## Ce qui reste non vérifié

- **Aucune comparaison visuelle** : le propriétaire juge l'écran avec
  `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (FR puis EN).
- Une **autre sélection** de compagnon n'est pas atteignable sur le profil
  neuf du tutoriel (un seul habitat, `ani_sloth` imposé) : la vignette est
  testée sur les états `+0xec` 1/4 et 2/3, mais l'échange de sélection réel
  reste à vérifier quand un autre modèle sera accessible.
- La réduction VIP de durée n'est pas simulée (profil neuf, `UI+0x920 = 1`).
- Le gabarit `MessageContextButtonTimer` sans icône (arabe : `%s`) masque le
  temps au lieu d'afficher le seul texte ; la mise en page de cette branche
  n'est pas établie.

## UNKNOWNS proposées pour l'intégrateur

- Gabarit `MessageContextButtonTimer` sans icône (`%s`, arabe) : position et
  alignement du texte seul dans la fiche 15 non décodés ; le client masque le
  temps pour cette langue plutôt que d'inventer un alignement.
- Sélection multiple dans P6 : l'origine `objet+8` est mémorisée pour le seul
  habitat placé du profil neuf ; le cas d'un autre objet sélectionné n'est pas
  démontré par le parcours disponible.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Après la pose de l'habitat puis le clic sur son habitat (« trouver une
amie »), le panneau P6 doit afficher le titre, la vignette du paresseux, le
prix, le rendement `+50` avec l'icône pièce et le temps de production qui
décompte jusqu'à « Prêt ». Aucun résultat n'est déclaré validé : seul le
propriétaire tranche.
