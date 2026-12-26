# V11 — Validation après R9 : scènes, menus, boutons

- **Branche** : `agent/validation-post-r9`
- **Base** : `78735779bde2a950e7c53c760317dd647467b6ae` (V10 + fusion R9
  `86624ba`)
- **Résultat** : validation exécutée sur le client réel aux résolutions
  1280×720 et 938×522, sur profil isolé vide. 45 captures finales locales
  hors Git (`~/iav-validation/post-r9/final/`), 0 pixel magenta. Navigation
  réelle validée au clic (souris virtuelle uinput absolue) et au clavier
  (raccourcis, `Échap`, flèches, `F6`/`Maj+F6`, `Entrée` focalisé) : titre,
  `Menu`/aide, liens, `Retour`, onglets/lignes/achat de boutique, lignes de
  quêtes/collections, emplacements de nurserie, boutons HUD, écrans R9
  Statut (`B`), VIP (`V`), Événements (`E`), Mini-jeux (`M`).
- **Écarts principaux constatés** (détail dans `docs/validation/rapport-v11.md`) :
  - P0 : rendu/mise en page 1:1 toujours absent (écrans R9 = structure R5 de
    remplacement) ; menu/pause/options/langue/crédits/contact absents ;
    VIP/IAP/bonus quotidien/événements et statut/nom village/social partiels ;
    mini-jeux non lançables sur profil niveau 1, Dino World/loterie absents.
  - P1 : **clic sur sol vide du village = tentative d'achat** du premier
    élément de l'onglet courant (+ déplacement d'aperçu, + collecte
    accidentelle observée) ; identifiants bruts (`VIP_LEVEL_1`,
    `coin_level_up_1`, `XMAS`, `ani_aardvark sprite 8 anim 2`,
    `Quest_SkipBTN` `%i\[29]`) et boutons client non localisés ; sons
    `sfx_shop_object_buy`/`sfx_shop_object_locked` absents du manifeste
    audio ; **pas de confirmation d'achat distincte** contrairement à la note
    R9 ; boutons d'action hors transition `Fade` ; `Retour` va toujours au
    village (pas à l'aide), focus persistant après `Échap`, ordre de focus de
    l'aide commençant par `Retour` ; ergonomie/debordement du pied de page
    sous la rangée de boutons.
  - P2 : accents, séparateurs de milliers, marqueurs `[ ]`/`[x]`/`[verrou]`,
    défilement sans barre/molette.
- **Commandes exécutées** :
  - `bash tools/agent.sh env ./dev agent check` (réussi avant et après
    rédaction ; un premier passage en fin de session a retourné 101 sans
    journal conservé, deux passages complets suivants réussis avec 52 tests
    Python OK et tous les tests Rust OK) ;
  - lancements `bash tools/agent.sh env target/debug/reborn-app "$HOME/iav-cache"`
    (profil `~/.local/state/reborn/agent/validation-post-r9/saves/` vidé,
    resté vide) ;
  - clavier Hyprland `hyprctl eval` (`hl.dsp.send_key_state`) ciblé par PID ;
    souris uinput absolue `/tmp/v11_mouse.py` (hors dépôt) ; captures `grim
    -g "0,26 1280x720"` et `"0,26 938x522"` sous garde bureau 8 + PID ;
  - mesures locales : `tools/compare_captures.py::read_png` (pixels magenta,
    diffs exacts, MAE), `pactl list sink-inputs`/`subscribe` (audio),
    vérification manifeste `~/iav-cache/audio/manifest.tsv` et clés
    `22.pak_001.json`.
- **Fichiers livrés** : `docs/validation/rapport-v11.md`,
  `docs/validation/README.md` (entrée V11), `research/52-validation-post-r9.md`,
  `docs/progress/validation-post-r9.md`. Aucun autre fichier du dépôt
  modifié ; `main.rs` et fichiers interdits intacts.
- **Limites** : aucun son écouté subjectivement (manifeste + flux PipeWire
  seulement) ; durée de transition non mesurée instrumentée ; aucune
  référence originale nouvelle (pas de H2 1:1) ; mini-jeux/succès/collections
  non déclenchables sur profil vide ; bureau Hyprland partagé (R10 sur Xvnc,
  changement de bureau, un clic isolé initial sur une autre fenêtre sans
  conséquence, garde bureau/PID ensuite) ; captures et scripts restent hors
  dépôt.
- **Prochaine action** : corriger l'achat implicite au clic village, localiser
  les écrans R9 et ajouter les sons d'achat manquants au cache local, décider
  la confirmation d'achat, animer les boutons avec la transition, puis
  rejouer captures + H2 contre références originales (R10).
