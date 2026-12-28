# V9 — Validation après R7 (textures originales et P0)

Branche `agent/validation-post-r7`, base
`e07c9e3d29450bdb4668ff1c28578f0a2d1374d2` (« Intègre V8, attribue V9
(validation post-R7) »). Date : 26 décembre 2026.

## Résultat

- Passe V9 exécutée sur le client intégrant R7 (`0eb6793`, `a94ad54`) et V8
  (R6 non intégrée) : 17 captures locales hors Git dans
  `~/iav-validation/post-r7/captures/` (12 à 1280×720, 5 à 938×522),
  manifeste `~/iav-validation/suite-post-r7.json`, rapport
  `~/iav-validation/rapport-post-r7.json`, diffs
  `~/iav-validation/post-r7/diffs/`, journal
  `~/iav-validation/post-r7/logs/client.err` et
  `~/.local/state/reborn/agent/validation-post-r7/client.log`.
- H2 strict (`threshold = 0`, `max_diff_ratio = 0`) : 20 scénarios,
  **13 `pass`, 7 `fail`, 0 `error`**, code de sortie 1. Les 7 `fail` sont les
  4 références originales (attendues) et 3 différences client V5→V9.
- H2 avant/après à 938×522 (V5 → V9) : village plein 99,983 % → 96,950 %
  (MAE 67,61 → 63,28), HUD haut 99,974 % → 97,014 % (MAE 90,54 → 69,58),
  HUD bas 100 % → 97,219 % (MAE 91,72 → 92,13), village XP 99,980 % →
  96,923 % (MAE 67,35 → 63,25). Aucune référence ne passe : le 1:1 reste
  ouvert.
- **P0 vérifiés** :
  - glyphes magenta : **résolu** — 0 pixel magenta dans toutes les captures
    V9 mesurées (vs 5 713 à 23 067 en V5) par `textures::prepare`
    (`textures.rs` l. 4-8, `main.rs` l. 107) ;
  - menu mini-jeux `M` : **toujours cassé** — `06-minijeux-touche-m.png`
    identique à `03-boutique.png` (SHA `52c4b6cc…`) et
    `15-minijeux-touche-m-938x522.png` identique à `12-boutique-938x522.png`
    (SHA `99919404…`) ; ouverture `main.rs` l. 2450-2452 puis fermeture
    même image l. 2629-2630 ;
  - prix boutique à `0` : **résolu pour le cas V5** — les entrées bloquées
    affichent « verrouille: niveau X requis (vous: 1) » au lieu de `0`
    (niveaux 17/7/2 observés) et les entrées débloquées leur prix effectif ;
    le repli `unwrap_or(0)` subsiste si `quote` échoue sans condition de
    déblocage (`main.rs` l. 3126 et 3434), correction P2 documentée.
- Écarts restants priorisés (détail :
  `docs/validation/rapport-v9.md`, `research/50-validation-post-r7.md`) :
  - **P0** : entrée `M` ; menu/pause/options/aide/crédits/contact absents
    (`Échap`, `H` sans effet : captures `16-`, `17-`, `18-` identiques) ;
    VIP/IAP/bonus quotidien/événements absents ; statut/nom du village et
    social absents ; écrans et rendu 1:1 incomplets (R6 non intégrée) ;
  - **P1** : barre basse 58 px, superposés collections/succès/déblocages qui
    débordent ou recouvrent, libellés techniques `[P]`/`[O]`/`[K]`/`[L]` et
    identifiants bruts, popup de succès absent ;
  - **P2** : accents (« SUCCES »), repli prix `0`, sons/transitions non
    vérifiés, Dino World/loterie absents, barèmes `RewardScale::default`,
    logo de titre absent (convention PNG local facultatif).
- `crates/reborn-app/src/main.rs` et fichiers interdits non modifiés ;
  aucune correction appliquée. Aucun asset, sauvegarde, texte `.LANG` ni
  capture ajouté au dépôt.

## Commandes exécutées

```bash
bash tools/agent.sh env cargo build --locked -p reborn-app
setsid bash tools/agent.sh env target/debug/reborn-app ~/iav-cache \
  >/tmp/v9-client.out 2>~/iav-validation/post-r7/logs/client.err &
# fenêtre flottante 0,26 1280x720 puis 938x522, clavier et captures ciblés par PID
# (hyprctl eval Lua hl.dsp.focus/send_key_state, grim -g "0,26 ...")
cd ~/iav-validation && python3 <worktree>/tools/playthrough_scenarios.py \
  suite-post-r7.json --report rapport-post-r7.json --diff-dir post-r7/diffs
bash tools/agent.sh env ./dev agent check
```

- `playthrough_scenarios.py` : code 1 attendu, 13 `pass`, 7 `fail`.
- `bash tools/agent.sh env ./dev agent check` : réussi (code 0 ; build,
  Clippy avec 4 avertissements préexistants hors périmètre, 52 tests Python
  OK, garde-fou OK).

## Limites

- Deux références originales seulement (HUD village 938×522, état de jeu
  différent) ; aucun émulateur/Waydroid lancé ; aucune mesure 1:1 pour les
  autres écrans.
- Captures statiques sur profil vide niveau 1 : pas de popup de succès
  déclenchable, pas d'action souris, aucun son écouté.
- Poste Hyprland partagé : changement de bureau actif pendant deux captures
  (`09-` et premier `17-`), invalidées puis reprises (`16-` à `18-`) avec
  contrôle du bureau; instance `reborn-app` tierce (PID 2645640) non touchée.
- Vérification locale passée : `./dev agent check` code 0 ; aucune capture,
  sauvegarde ni journal versionné.

## Fichiers touchés

`docs/validation/rapport-v9.md` (nouveau),
`docs/validation/README.md` (mention de la passe V9),
`docs/validation/01-titre-chargement.md`,
`docs/validation/02-hud-village.md`, `docs/validation/03-boutique.md`,
`docs/validation/11-mini-jeux.md` (sections « Exécution V9 »),
`research/50-validation-post-r7.md` (nouveau),
`docs/progress/validation-post-r7.md` (ce fichier).

## Prochaine vérification

1. Corriger l'entrée `M` (une seule branche par image), puis capturer le menu
   et les deux mini-jeux.
2. Implémenter les écrans absents (menu/aide, VIP/événements, statut village)
   et le popup de succès ; corriger la mise en page et les libellés.
3. Obtenir une référence originale à résolution et sauvegarde égales et
   rejouer H2 strict avec `--baseline`.

## Remise

- **Base** : `e07c9e3d29450bdb4668ff1c28578f0a2d1374d2`.
- **Périmètre** : documentation seule (8 fichiers autorisés, aucun `main.rs`
  ni fichier interdit, aucune capture/sauvegarde/journal).
- **Commits** : `170a1abae8190a382014916df790d36cafe09f85` (rapport V9, note
  de recherche, checklists 01/02/03/11, README, présente note) puis ce
  complément de remise.
- **Tests réellement exécutés** : build `reborn-app`, passe H2
  `suite-post-r7.json` (20 scénarios, 13 `pass`, 7 `fail`, code 1 attendu),
  `bash tools/agent.sh env ./dev agent check` (code 0, 52 tests Python OK).
- **Blocage de remise** : `./dev agent finish` et
  `./dev agent conflicts --mine` signalent `agent/ecrans-client <>
  agent/validation-post-r7` sur `crates/reborn-app/src/main.rs`. Ce chemin
  n'est pas modifié par la branche V9 ; l'overlap vient de R7 déjà intégrée
  sur la base et de la branche R6 concurrente. À coordonner par
  l'intégrateur avant fusion.
