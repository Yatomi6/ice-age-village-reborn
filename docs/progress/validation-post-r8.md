# V10 — Validation après R8 (correctifs bloquants)

Branche `agent/validation-post-r8`, base
`848489dcbbc6bf1a7d4ec9fbae5cdfaf2623c467`, avancée en fast-forward à
`842577feaae1b13be02f32cfd0bdc946a809e105` (« Intègre R8/D5, attribue L4
(release Linux) ») pour intégrer R8 (`909a8e5`, commits `903337c`, `93a836a`,
`6a20145`, `b42fa73`). Date : 26 décembre 2026.

## Résultat

- Passe V10 exécutée sur le client construit depuis la base contenant R6, R7
  et R8 : 23 captures finales locales hors Git dans
  `~/iav-validation/post-r8/final/` (15 à 1280×720, 8 à 938×522), captures
  brutes dans `~/iav-validation/post-r8/captures/`, journal
  `~/.local/state/reborn/agent/validation-post-r8/client.log` et
  `~/iav-validation/post-r8/logs/client.err`.
- **P0/P1 ciblés R8** :
  - menu mini-jeux `M` : **résolu à l'ouverture/fermeture** — `11-` (1280) et
    `21-` (938) montrent MINI-JEUX, différent de la boutique (99,97 %) et du
    village (99,98 %) ; 2e `M` referme (`13-`) ; `Key1` sans effet car
    niveau 1 < verrou 3 (`12-` vs `11-` : 174 px, 0,02 %) ;
  - prix boutique `0` : **résolu** — tarif indicatif + `[verrou]` ou
    `[verrou]` seul, aucun `0` de prix dans `03-`/`04-`/`05-`/`17-` ;
    `shop_price_label` (l. 2021), test
    `shop_price_distinguishes_unavailable_from_free` ;
  - glyphes magenta : **résolu confirmé** — 0 pixel magenta sur les 23
    captures ;
  - recouvrements HUD : **corrigés** — panneaux contenus au-dessus de
    GOALS/MENU/badge aux deux résolutions, pied de page disjoint ;
  - libellés techniques `[P]`/`[O]`/`[K]` et `ani_aardvark2` : **retirés du
    HUD normal** (aucune occurrence dans les captures ; F2 seul affiche
    `[F2]` et `[R6]`) ;
  - écrans R6 (boutique à onglets, quêtes, nurserie, collections, succès,
    déblocages) : **présents et vérifiés**.
- **Écarts restants** (détail : `docs/validation/rapport-v10.md`,
  `research/51-validation-post-r8.md`) :
  - **P0** : menu/pause/options/langue/aide/crédits/contact absents (`H` et
    `Échap` sans écran : `14-`/`15-` même village que `13-`) ; VIP/IAP/bonus
    quotidien/événements absents ; statut/nom du village et social absents ;
    rendu 1:1 incomplet (pas de nouvelle référence) ; Dino World/loterie ;
  - **P1** : mini-jeux non lançables sur profil niveau 1 (verrous 3/30) ;
    popup de succès absent (`Achievement_Popup_Complete` seulement titre du
    panneau `K`) ; `Quest_SkipBTN` brut « Passer pour %i\[29] » dans `06-`/`18-` ;
    actions de panneaux (achat, élevage, quête) non démontrées ; boutons de
    panneaux en texte simple sans défilement ;
  - **P2** : accents (« SUCCES », « Debloquer », « verrouille »), marqueurs
    `[verrou]`/`[ ]`/`[1]`/`[2]`, repli nom brut si `loc_key` manque, sons et
    `Transition::PANEL` non mesurés, logo de titre absent.
- `crates/reborn-app/src/main.rs` et fichiers interdits non modifiés ;
  aucune correction appliquée. Aucun asset, sauvegarde, texte `.LANG` ni
  capture ajouté au dépôt.

## Commandes exécutées

```bash
git merge --ff-only main   # 848489d -> 842577f (R6/R7/R8 inclus)
bash tools/agent.sh env cargo build --locked -p reborn-app
# lancement profil isolé, fenêtre bureau 8 flottante 0,26, 1280x720 puis 938x522
setsid bash tools/agent.sh env target/debug/reborn-app ~/iav-cache \
  >/tmp/v10-client.out 2>~/iav-validation/post-r8/logs/client.err &
# clavier ciblé par PID via hyprctl eval hl.dsp.focus/send_key_state ;
# captures grim -g "0,26 1280x720" puis "0,26 938x522" avec contrôle du bureau
bash tools/agent.sh env ./dev agent check
```

- `./dev agent check` : réussi (code 0 ; build, Clippy avec avertissements préexistants hors périmètre, 52 tests Python OK, garde-fou OK).

## Limites

- Profil vide niveau 1 : mini-jeux verrouillés (niveau 3 et 30), aucun succès
  débloqué (popup non déclenchable), pas d'action souris ni d'achat, aucun
  son écouté.
- Poste Hyprland partagé : une autre instance `reborn-app` et un changement
  de bureau ont perturbé des captures intermédiaires ; toutes les preuves
  retenues ont été reprises avec ciblage par PID et contrôle du bureau
  actif avant/après chaque `grim` ; aucune instance tierce fermée.
- Aucune référence originale nouvelle ; pas de mesure H2 de conformité 1:1.
- Vérification locale passée : `./dev agent check` code 0 ; aucune capture,
  sauvegarde ni journal versionné.

## Fichiers touchés

`docs/validation/rapport-v10.md` (nouveau),
`docs/validation/README.md` (mention de la passe V10),
`research/51-validation-post-r8.md` (nouveau),
`docs/progress/validation-post-r8.md` (ce fichier).

## Prochaine vérification

1. Implémenter/valider les écrans absents (menu/pause/aide/options, VIP/IAP/
   événements, statut/nom village/social).
2. Rejouer les mini-jeux sur un profil isolé niveau ≥ 30 (partie, pause,
   résultats, retour) et déclencher un succès pour vérifier le popup.
3. Corriger `Quest_SkipBTN` (`%i`), les libellés `[verrou]`/accents et le
   défilement des panneaux.
4. Obtenir une référence originale à résolution et sauvegarde égales et
   rejouer H2 strict avec `--baseline`.

## Remise

- **Base** : `842577feaae1b13be02f32cfd0bdc946a809e105` (fast-forward depuis
  la base attribuée `848489d` pour inclure R8, dépendance de la tâche).
- **Périmètre** : documentation seule (4 fichiers autorisés, aucun `main.rs`
  ni fichier interdit, aucune capture/sauvegarde/journal).
- **Tests réellement exécutés** : build `reborn-app`, passe de captures
  locale hors Git (23 états finaux), analyse pixels magenta et diffs,
  `bash tools/agent.sh env ./dev agent check` (code 0).
