# V5 — Première passe de validation des écrans

Branche `agent/validation-ecrans`, base
`52de9a960cb59da842a73621e9b37bcf09f34a4d` (intègre R3/N4/V4/P3). Date :
26 décembre 2026.

## Résultat

- Checklist V4 exécutée sur le client courant (après R3/N4) : 13 captures à
  1280×720 et 5 à 938×522, toutes locales hors Git dans
  `~/iav-validation/client/` (captures V3 archivées dans
  `~/iav-validation/archive-v3/`).
- H2 exécuté avec seuils stricts (`threshold = 0`, `max_diff_ratio = 0`) sur la
  paire à résolution égale qui manquait à V3 (client 938×522 vs
  `orig/iav_screen*.png`). Rapport local `~/iav-validation/rapport-v5.json`,
  diffs `~/iav-validation/diffs/`, code de sortie 1 :
  - `reference_village_full` : `fail` (99,983 % px divergents, MAE 67,612,
    PSNR 8,21) ;
  - `reference_village_hud_top` : `fail` (99,974 %, MAE 90,542, PSNR 6,87) ;
  - `reference_village_hud_bottom` : `fail` (100 %, MAE 91,724, PSNR 6,42) ;
  - `reference_village_xp_full` : `fail` (99,980 %, MAE 67,346, PSNR 8,24) ;
  - `identity_village_938` et `identity_collections_938` : `pass` (PSNR `inf`).
- Écarts priorisés et corrections documentés dans
  [research/45-validation-ecrans.md](../../../research/45-validation-ecrans.md) et
  [docs/validation/rapport-v5.md](../validation/rapport-v5.md):
  - **P0 régression R3** : glyphes texte corrompus en magenta (texture `1_000`
    en clé magenta `0x4444` non convertie en alpha par `load_font_source`,
    `main.rs` l. 477-496) ;
  - **P0 régression** : menu mini-jeux `M` ouvert puis refermé dans la même
    image (`main.rs` l. 2186 et 2358), captures `06`/`13` identiques à l'état
    village ;
  - **P0** : rendu de remplacement (H2 écart total), écrans absents (nurserie,
    quêtes complètes, boutique à onglets, menu/options/aide, VIP/IAP, statut
    village, Dino World/loterie) ;
  - **P1** : prix de boutique affichés `0` pour les entrées refusées par
    `is_available` (`shop.rs` l. 118-136 + `unwrap_or(0)` `main.rs` l. 2866 et
    3099), débordements et recouvrements de barre basse/panneaux ;
  - **P2** : identifiants bruts, suffixes de touche `[P]`/`[O]`/`[K]`, accents
    manquants, sons non écoutés.
- `crates/reborn-app/src/main.rs` non modifié ; aucun asset, sauvegarde ou
  texte `.LANG` ajouté au dépôt.

## Commandes exécutées

```bash
bash tools/agent.sh env cargo build --locked -p reborn-app
# lancement client (profil isolé) + redimensionnement flottant + injection
# clavier hyprctl eval + grim (voir research/45 §1)
python3 tools/playthrough_scenarios.py ~/iav-validation/suite.json \
  --report ~/iav-validation/rapport-v5.json --diff-dir ~/iav-validation/diffs
bash tools/agent.sh env ./dev agent check
```

- `playthrough_scenarios.py` : code 1 attendu (4 `fail` de référence, 2 `pass`
  d'identité), `summary = {total: 6, pass: 2, fail: 4, error: 0}`.
- `bash tools/agent.sh env ./dev agent check` : réussi (code 0 ; build, tests, Clippy
  avec 4 avertissements préexistants hors périmètre, 44 tests Python OK).
- Journal client `v5-client.err` sans erreur : 759 objets, 0 sprite non résolu,
  621 prix, 32 collections, 0/37 succès, police `1_000` via `reborn-render`
  (161 glyphes mappés), audio 381 sons / 14 événements, sauvegarde `S` écrite
  dans `IceAgeMap`.

## Limites

- Seules deux références originales 938×522 (HUD village, état de jeu différent
  du profil vide client) ; aucune référence pour titre/boutique/quêtes/
  nurserie/collections/succès/menu/mini-jeux ; aucun émulateur lancé pour
  capturer l'original à 1280×720.
- Captures statiques : transitions, animations et sons non mesurés/écoutés ;
  actions souris (sélection, vente `X`, placement) non injectées ; collecte `C`
  sans effet visible dans un profil vide (aucun objet prêt).
- Injection clavier via Hyprland/XWayland (`focus({window=w})` requis avant
  chaque envoi, nom `Return` et non `KEY_RETURN`).

## Fichiers touchés

`research/45-validation-ecrans.md` (nouveau),
`docs/validation/rapport-v5.md` (nouveau),
`docs/progress/validation-ecrans.md` (nouveau).

## Prochaine vérification

1. Corriger la conversion magenta → alpha et l'entrée `M`, puis recapturer les
   états `01`-`13` et rejouer H2.
2. Corriger l'affichage `0` des prix de boutique et la mise en page basse.
3. Capturer l'original à 1280×720 avec une sauvegarde identique et ajouter les
   scénarios H2 par écran.
