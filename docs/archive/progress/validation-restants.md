# V8 — Validation des écrans restants

Branche `agent/validation-restants`, base
`57107330e01237a6614f8dec79c1e7f8c7744b02` (« Intègre P4/V6/S3, attribue
R7/H4/V8 »). Date : 26 décembre 2026.

## Résultat

- Checklist V4 exécutée sur les écrans restants (succès, menu/aide,
  VIP/IAP/événements, statut/nom du village et social, mini-jeux/Dino
  World/loterie) sur le client de la base `5710733` (R6/R7 non intégrées).
- 12 captures locales hors Git dans `~/iav-validation/restants/`
  (`14-titre.png` à `25-minijeux-touche-M-938x522.png`), 8 à 1280×720 et 4 à
  938×522 ; manifeste `~/iav-validation/suite-v8.json`, rapport
  `~/iav-validation/rapport-v8.json`, diffs `~/iav-validation/diffs-v8/`,
  journal `~/.local/state/reborn/agent/validation-restants/client.log`.
- H2 V8 (seuils stricts `threshold = 0`, `max_diff_ratio = 0`) : 10 scénarios,
  9 `pass`, 1 `fail` (`m_egal_village_938` : 544 px divergents, 0,111 %, MAE
  0,079, PSNR 36,33 — animation du village, aucun superposé), code de sortie 1.
  Aucune référence originale pour ces écrans : pas de mesure 1:1.
- Constats prioritaires (détail dans `docs/validation/rapport-v8.md` et
  `research/48-validation-restants.md`) :
  - **P0** : entrée `M` des mini-jeux toujours cassée (`main.rs` l. 2481-2482
    puis l. 2658-2666 ; `18-` identique à `15-`, 0 px) ;
  - **P0** : menu/pause (`Échap`, capture `16-` identique au village), aide
    (`H`, `21-` identique), options, crédits, contact absents ;
  - **P0** : VIP, IAP, bonus quotidien, événements absents (seuls bonus VIP de
    montée de niveau et tables chargées) ;
  - **P0** : statut/nom du village et social absents ;
  - **P0** : glyphes magenta toujours présents (`load_font_source`,
    `main.rs` l. 484-509, clé `0x4444` non convertie) ;
  - **P1** : popup de succès absent (`17-`, `23-`), mise en page des
    superposés (succès 600×581, déblocages 560 px) et barre basse 58 px
    tronquant/recouvrant à 938×522 ;
  - **P1** : libellés techniques `[K]`, `[L]`, `[P]`, `[O]`, identifiants
    bruts ;
  - **P2** : accents (« SUCCES »), sons/transitions non écoutés/mesurés, Dino
    World et loterie absents (noyaux partiels dans `reborn-core`), barèmes
    non décodés (`RewardScale::default`).
- Le panneau `L` (`DEBLOCAGES`, L3) affiche les 10 paliers `21_018` (Kung Fu
  Scrat 3, Sid 30, Dino World 25/35, etc.) mais ce n'est pas l'écran
  VIP/événements ; preuve `20-deblocages.png`, `24-deblocages-938x522.png`.
- `crates/reborn-app/src/main.rs` non modifié ; corrections documentées, pas
  appliquées. Aucun asset, sauvegarde ni texte `.LANG` ajouté au dépôt.

## Commandes exécutées

```bash
bash tools/agent.sh env cargo build --locked -p reborn-app
# lancement client (profil isolé) : ~/.local/state/reborn/agent/validation-restants/
setsid bash tools/agent.sh env target/debug/reborn-app ~/iav-cache \
  >/tmp/v8-client.out 2>~/iav-validation/logs/v8-client.err &
# fenêtre flottante 0,26 1280x720 (puis 938x522), injection Hyprland ciblée par PID,
# captures grim -g "0,26 1280x720" / "0,26 938x522" dans ~/iav-validation/restants/
cd ~/iav-validation && python3 <worktree>/tools/playthrough_scenarios.py \
  suite-v8.json --report rapport-v8.json --diff-dir diffs-v8
bash tools/agent.sh env ./dev agent check
```

- `playthrough_scenarios.py` : code 1 attendu, 9 `pass` (identité et égalités
  `M`/`Échap`/`H`/`1` = village à 1280×720), 1 `fail` d'animation à 938×522.
- `bash tools/agent.sh env ./dev agent check` : réussi (code 0 ; build,
  Clippy avec 4 avertissements préexistants hors périmètre, 52 tests Python
  OK, garde-fou OK).
- Journal client sans erreur : 759 objets, 0 sprite non résolu, 621 prix,
  paliers `21_018=10`, 32 collections, 0/37 succès, police `1_000` (161
  glyphes mappés), audio 381 sons/14 événements, sortie titre `0xc/0x12`.

## Limites

- Aucune référence originale pour les écrans V8 ; aucun émulateur/Waydroid
  lancé ; pas de mesure 1:1.
- Captures statiques sur profil vide niveau 1 : aucun succès débloqué (popup
  non déclenchable), animations non figées (écart 0,111 % `m_egal_village_938`),
  aucun son écouté, actions souris non injectées.
- Une autre instance `reborn-app` était déjà ouverte ; capture et clavier
  ciblés par PID de l'instance V8 (l'injection par titre avait d'abord déplacé
  la fenêtre de l'autre instance, sans effet sur le dépôt).
- Injection clavier via Hyprland/XWayland (`hl.dsp.send_key_state`).

## Fichiers touchés

`docs/validation/rapport-v8.md` (nouveau),
`docs/validation/README.md`, `docs/validation/07-succes.md`,
`docs/validation/08-menu-aide.md`, `docs/validation/09-vip-iap-evenements.md`,
`docs/validation/10-statut-village.md`, `docs/validation/11-mini-jeux.md`
(sections d'exécution V8),
`research/48-validation-restants.md` (nouveau),
`docs/progress/validation-restants.md` (ce fichier).

## Prochaine vérification

1. Corriger l'entrée `M`, la conversion magenta → alpha, puis recapturer les
   mêmes états.
2. Ajouter les écrans menu/aide, VIP/événements, statut village et le popup de
   succès ; recocher les checklists 07 à 11.
3. Capturer l'original à 1280×720 avec une sauvegarde identique et rejouer H2
   strict + `--baseline`.
