# Relais · tuto-achat-bebe-2 (P6 état 2 après le clic habitat)

Sources : [204](../../research/204-tuto-achat-bebe-2.md) (état `+0xec`,
P6 fiche 12, clic P6/3) et [190](../../research/190-tuto-achat-bebe.md).
Tranche 1 ouverte. Le clic sur l'habitat cible ouvre maintenant P6 avec
l'état `+0xec` du profil market, au lieu de s'arrêter au journal.

## Ce qui est établi et implémenté

- `+0xec` lu par `00573104` : 1 → `MessageContextButtonBuy` (0059f0b4) ;
  2/3 → `00589bd4`, nom brut du modèle copié depuis `0073b5fc` ; 4 →
  `MessageContextButtonChangeHabitat` (00573144) ; autre → 005c2630.
- Fiche 14 : `+0xec` 2/3 → animation `v12e` ; 1/4 → `v12e + 2`.
- Profil market : `+0xec` part de 1 ; 00709b84 l'incrémente à la fin de
  chaque effet d'arrivée (pose puis compagnon) → état **3** au tutoriel 6
  (2 si un seul effet compté). Le client porte cet état dans `companion`
  (`GUIDE6_SELECTION_STATE = 3`) et le libellé suit `action_label`.
- Clic dans l'empreinte : `guide6` passe de 1 à 2, P6 est dessiné avec
  l'état 3 (libellé nom du modèle, vignette anim 0 pour `ani_sloth`), le
  tutoriel 1 garde l'état 1 (`Buy`).
- Clic P6 fiche 3 : filtre `006f7e3c(UI+3b8,0,6,3)` / `006facac` (état 2
  attend 6,3) ; `004e1838` → `004e2368` ferme P6 puis demande P30
  (`004cc148`). `guide6` passe à 3. Une autre fiche est refusée.

## Zones touchées (fichiers partagés)

- `crates/reborn-app/src/loading/companion.rs` : `GUIDE6_SELECTION_STATE`,
  champs `species`, `selection_state`, `guide_picture` ; `label()`,
  `picture_bounds()`, `set_selection_state`, `fiche_at` (refactor de `hit`) ;
  helper `action_label` ; tests `action_label_follows_habitat_state`.
- `crates/reborn-app/src/loading/hud.rs` : validation de `panel.species` ;
  dessin de P6 en `guide6 == 2` avant le bloc famille ; transition
  empreinte → `GUIDE6_PANEL` avec `set_selection_state(3)` ; bloc clic
  `GUIDE6_PANEL` (fiche 3 → `GUIDE6_P30`, autre → refus) ; helpers
  `Guide6Step` / `guide6_step` ; test
  `tutorial6_target_click_opens_p6_then_button_three_requests_p30`.
- `village.rs`, `quest.rs`, `companion.rs` hors P6 : inchangés.

## Ce qui reste (blocage exact)

- P30 (`0x1e`, 19_030, 50 fiches, fiche 5) n'est pas chargé ni rendu.
- Le prix ajusté par `0049ab18(..., +0xec, ...)`, la confirmation
  `004e2fc8` (`MessageCashConfirmYes/Cancel`, `MessageBreedingMenu_Full` /
  `Full2`) et l'adoption `00670858` (`Baby`, coût `+0x90`, action `+0x9c`,
  `008085cc`) restent à décoder et à brancher. Aucun écran inventé n'est
  affiché : seul le journal signale la demande P30.
- Branche `00589bd4` autour de `00670618` (nids/état 4) non relue jusqu'au
  dessin : le libellé retenu est le nom brut du modèle ; à confirmer par
  comparaison visuelle.
- Croix P6 (fiche 0) en guide : traitée comme refus, fermeture non branchée.

## Entrées UNKNOWNS pour l'intégrateur

- U039 · Tutoriel 6, suite après P6 fiche 3 : P30 (0x1e, 19_030, 50 fiches,
  fiche 5), prix ajusté `0049ab18(+0xec)`, confirmation `004e2fc8`, adoption
  `00670858` non implémentés. Besoin `reborn-core` : état/nom des nids
  (00643ad8, états 2/3/4), espèce et `+0xec` de l'habitat, solde, prix
  ajusté, résultat d'adoption (`Baby`, emplacement, journal HUD).
- U040 · Branche `00573104` / `+0xec` 2/3 : `00670618` et les deux branches
  `00589bd4` / `0059f3a8` non relues jusqu'au dessin ; `+0xec` 2 et 3 ne
  sont pas distingués par le client (profil market = 3).

## Contrôles et essai

- `bash tools/agent.sh env cargo test --locked -p reborn-app loading::` :
  141 réussis, 0 échec, 2 ignorés.
- `./dev check` lancé une seule fois en fin de lot (voir réponse).
- Essai propriétaire : après P24 et le pan sur l'habitat, cliquer sur
  l'habitat des paresseux ; P6 s'ouvre avec l'état 3, le titre localisé et
  le libellé `ani_sloth` (nom brut du modèle) au lieu de `Buy`. Cliquer la
  fiche 3 : journal
  `Tutoriel 6 : clic P6 fiche 3 (005e0850), 004e2368 → P30 (004cc148),
  rendu P30 absent (U039).` P30 n'est pas encore affiché.

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
