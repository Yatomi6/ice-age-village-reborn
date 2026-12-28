# 51 — Validation après R8 (correctifs bloquants)

Note V10 du 26 décembre 2026, branche `agent/validation-post-r8`.
La branche a été créée sur `848489dcbbc6bf1a7d4ec9fbae5cdfaf2623c467` puis
avancée en fast-forward sur `main` à
`842577feaae1b13be02f32cfd0bdc946a809e105` (« Intègre R8/D5, attribue L4
(release Linux) »), qui contient R8 (`909a8e5` : `903337c`, `93a836a`,
`6a20145`, `b42fa73`), R7 et R6 (`ad82ef2`). R8 était la dépendance de la
tâche ; sans cette avance la vérification aurait porté sur l'ancien client.
Rapport priorisé : [docs/validation/rapport-v10.md](../docs/archive/validation/rapport-v10.md).
Aucun asset, sauvegarde, texte `.LANG`, son ni capture n'entre dans le dépôt :
captures et journaux restent locaux dans `~/iav-validation/post-r8/`.

## 1. Protocole exécuté

- **Binaire** : `bash tools/agent.sh env cargo build --locked -p reborn-app`
  (réussi), lancé par
  `bash tools/agent.sh env target/debug/reborn-app ~/iav-cache`.
- **Profil isolé** : `~/.local/state/reborn/agent/validation-post-r8/saves/`
  vidé avant la passe (niveau 1, 500 pièces, 0 gland, 0/37 succès,
  32 collections, 1 320 quêtes, active `Decoration1`).
- **Données** : cache partagé `~/iav-cache` en lecture seule ; extraction
  `~/iav-extracted` pour vérifier les clés `.LANG` (lecture seule).
- **Affichage** : Hyprland 0.56.2 (Wayland), fenêtre
  `miniquad-application` « Ice Age Village: Reborn — atlas viewer » isolée sur
  le bureau 8, flottante en `0,26`, `1280×720` puis `938×522`. Captures
  `grim -g "0,26 1280x720"` puis `"0,26 938x522"`, avec contrôle
  `hyprctl activeworkspace == 8` et
  `hyprctl activewindow` = PID cible avant et après chaque capture.
- **Clavier** : fenêtre retrouvée par PID parmi `hl.get_windows()`, puis
  `hl.dispatch(hl.dsp.focus({window=...}))` et
  `hl.dispatch(hl.dsp.send_key_state({mods="", key=..., state=..., window=w}))`.
  Touches nommées (`Return`, `Escape`, `P`, `G`, `N`, `O`, `K`, `L`, `M`,
  `H`, `Key1`) ; flèches en keycodes (`code:113`/`114`/`111`/`116`) car les
  noms `Right`/`Down` ne déplacent pas les onglets.
- **Incident** : un autre agent a lancé une seconde instance `reborn-app`
  (fenêtres `miniquad` multiples) et changé de bureau pendant la passe. Des
  captures intermédiaires ont été faussées ; toutes les preuves retenues
  (`~/iav-validation/post-r8/final/`) ont été reprises après relance propre
  du client et ciblage par PID. Aucune instance tierce fermée.
- **Extinction** : instance V10 tuée après la passe (PID 3207505).

## 2. Captures locales retenues (hors Git)

Dossier `~/iav-validation/post-r8/final/` :

| Fichier | Résolution | État/action | Constat |
|---|---|---|---|
| `01-titre.png` | 1280×720 | Écran titre | Fond original, titre localisé, glyphes sains, 0 magenta |
| `02-village-1280.png` | 1280×720 | Village après `Return` | HUD, OBJECTIFS, GOALS/MENU ; caméra encore en transition (voir `13-`) |
| `03-boutique-decorations-1280.png` | 1280×720 | `P` (onglet Décorations) | Prix non nuls, `[verrou]` sur verrous, onglets localisés, détail |
| `04-boutique-animaux-1280.png` | 1280×720 | 3× `Right` (Animaux) | `Oryctérope du Cap 140000 [verrou]`, détail niveau 17 requis |
| `05-boutique-animaux-bas-1280.png` | 1280×720 | 3× `Down` | `Tatou 11000 [verrou]`, détail niveau 7 requis ; aucun prix `0` |
| `06-quetes-1280.png` | 1280×720 | `G` | Liste + détail quête, `RECOMPENSES: 1000 Pieces + 0 XP` ; `Quest_SkipBTN` brut `%i\[29]` |
| `07-nurserie-1280.png` | 1280×720 | `N` | 3 nids (1 libre, 2 verrouille), boutons texte, cadre au-dessus du bas |
| `08-collections-1280.png` | 1280×720 | `O` | 32 collections, détail, récompense ; cadre contenu |
| `09-succes-1280.png` | 1280×720 | `K` | 37 succès, titre `Succes obtenu !`, pas de débordement |
| `10-deblocages-1280.png` | 1280×720 | `L` | 10 paliers `21_018`, cadre contenu (plus de débordement boutique) |
| `11-minijeux-touche-m-1280.png` | 1280×720 | `M` | **Menu MINI-JEUX ouvert** ; verrous niveau 3/30, mode entraînement |
| `12-minijeux-touche-1-1280.png` | 1280×720 | `Key1` | Aucune partie (verrou niveau 3) ; 174 px vs `11-` |
| `13-minijeux-ferme-m-1280.png` | 1280×720 | 2e `M` | Retour au village |
| `14-aide-touche-H-1280.png` | 1280×720 | `H` | Aucun nouvel écran (même village que `13-`/`15-`) |
| `15-echap-village-1280.png` | 1280×720 | `Échap` | Aucun menu/pause ; même village |
| `16-village-938x522.png` | 938×522 | Village | HUD complet, GOALS + `Niv 1 XP 0/1 (1 restants)` + MENU disjoints |
| `17-boutique-animaux-938x522.png` | 938×522 | `P` (Animaux) | Panneau contenu au-dessus du bas, aucun `0` de prix |
| `18-quetes-938x522.png` | 938×522 | `G` | Liste/détail contenus, `%i\[29]` toujours brut |
| `19-collections-938x522.png` | 938×522 | `O` | 32 entrées contenues, détail, bas dégagé |
| `20-succes-938x522.png` | 938×522 | `K` | 37 entrées contenues, bas dégagé |
| `21-minijeux-touche-m-938x522.png` | 938×522 | `M` | **Menu MINI-JEUX ouvert à 938×522** |
| `22-deblocages-938x522.png` | 938×522 | `L` | 10 paliers contenus |
| `23-nurserie-938x522.png` | 938×522 | `N` | 3 nids contenus, bas dégagé |

Les captures brutes intermédiaires restent dans
`~/iav-validation/post-r8/captures/` (hors Git) et ne sont pas utilisées
comme preuves. Journal client :
`~/.local/state/reborn/agent/validation-post-r8/client.log`,
`~/iav-validation/post-r8/logs/client.err` (seules des alertes ALSA underrun).

## 3. Mesures locales

### 3.1 Pixels magenta (critère `R≥200, B≥200, G≤60`)

23/23 captures finales : **0 pixel magenta** (script local sur
`tools/compare_captures.py::read_png`). Confirme V9 (0 pixel) et R7
(`textures::prepare`).

### 3.2 Différences d'état (pixels exacts, seuil 0)

| Paire | Pixels divergents | Ratio | MAE |
|---|---:|---:|---:|
| `11-minijeux-touche-m-1280` vs `03-boutique-decorations-1280` | 921 293 | 99,97 % | 63,35 |
| `16-village-938x522` vs `21-minijeux-touche-m-938x522` | 489 520 | 99,98 % | 169,07 |
| `11-minijeux-touche-m-1280` vs `12-minijeux-touche-1-1280` | 174 | 0,02 % | 3,12 |
| `13-minijeux-ferme-m-1280` vs `15-echap-village-1280` | 35 325 | 3,83 % | 20,00 |
| `14-aide-touche-H-1280` vs `15-echap-village-1280` | 35 397 | 3,84 % | 20,70 |
| `14-aide-touche-H-1280` vs `13-minijeux-ferme-m-1280` | 35 010 | 3,80 % | 17,42 |
| `02-village-1280` vs `13-minijeux-ferme-m-1280` | 783 341 | 85,00 % | 37,90 |

Les écarts de ~3,8 % entre états village identiques en interface viennent du
monde animé (neige/animaux) ; aucun panneau ni aide n'apparaît sur `H`/`Échap`
(contrôle visuel + code : pas de `KeyCode::H`, `Échap` ne ferme qu'un
panneau/sélection).

### 3.3 Client V9 (`post-r7/`) → V10 (`post-r8/final/`)

| État | Pixels divergents | Ratio | MAE |
|---|---:|---:|---:|
| Titre 1280 | 272 | 0,03 % | 57,75 |
| Village 938 | 433 718 | 88,58 % | 67,08 |
| Collections 938 | 457 755 | 93,49 % | 90,54 |
| Succès 938 | 458 044 | 93,55 % | 79,46 |
| Boutique 938 | 455 624 | 93,05 % | 123,67 |

Le rendu a fortement changé avec R6 (panneaux plein cadre, HUD sans barre
basse fixe) ; ces écarts ne mesurent pas la conformité 1:1 mais confirment
que l'interface n'est plus celle de V9.

## 4. Vérification des bugs ciblés dans le code/source

- **Mini-jeux** : `main.rs` l. 3779 `if !arcade_open` (entrées village) et
  l. 4155-4315 `else` (menu/partie) : `M` n'est traité qu'une fois par image ;
  commit `903337c`. Le menu affiche les verrous `21_018` (3 et 30) ; le
  démarrage passe par `sess.start_run` dans la branche `else` (l. 4290-4315).
- **Boutique** : `item_cost` (l. 2015) utilise `sim.quote(name, 0)` ;
  `shop_price_label` (l. 2021-2027) : `Some(amount), false => amount`,
  sinon `quote.or(listed)` + `  [verrou]`, sinon `[verrou]` seul. Plus aucun
  `unwrap_or(0)` dans les deux affichages ; test
  `shop_price_distinguishes_unavailable_from_free` (l. 5297-5302).
  `UnlockRefusal` (l. 1905) : `verrouille: niveau X requis (vous: Y)`.
- **Libellés** : recherche dans `main.rs` : aucune occurrence de `[P]`,
  `[O]`, `[K]`, `[L]`, `[C]`, d'aide clavier permanente ni de format
  `ani_...` dans le HUD ; les noms bruts ne servent qu'en repli
  (`unwrap_or_else(|| name.to_string())`). `show_debug_hud` (F2) seul active
  la ligne `[F2]` et les aides `[R6]` des panneaux.
- **HUD/panneaux** : `Ui::panel` (l. 2140-2180) borne le bas au-dessus de
  `Hud::Badge` ; le pied de page est placé à côté via `hud_footer` ; test
  `hud_footer_and_long_labels_fit_both_windows` (l. 5430+).
- **Écarts non corrigés** : pas de `KeyCode::H` dans `main.rs` ; `Échap`
  seulement l. 3825 (fermeture panneau / désélection) ; aucun écran
  VIP/IAP/événements, statut/nom village, Dino World, loterie ; popup de
  succès : seule la clé `Achievement_Popup_Complete` est utilisée comme titre
  du panneau `K` (l. 2929), aucun état de popup ; `Quest_SkipBTN` vient de
  `~/iav-extracted/localization/22.pak_001.json` (« Passer pour %i\[29] »)
  et est affiché sans substitution (`main.rs` l. 2524).
- **R6 présent** : `ad82ef2` est ancêtre de la base ; les panneaux
  `Panel::{Shop, Quests, Nursery, Collections, Achievements, Unlocks}`
  (l. 1245+) sont vérifiés pour la première fois en V10.

## 5. Limites de la passe

- Profil vide niveau 1 : mini-jeux verrouillés (3/30), aucun succès, aucune
  collection complète, aucune action souris ni achat ; son non écouté.
- Poste Hyprland partagé, seconde instance tierce et changement de bureau en
  cours de passe ; preuves finales reprises avec ciblage par PID et contrôle
  du bureau avant/après capture.
- Aucune référence originale nouvelle ; aucune mesure H2 de conformité 1:1.
- Documentation seule : `main.rs` et fichiers interdits non modifiés.

## 6. Prochaine vérification

1. Écrans menu/pause/aide/options/crédits/contact, VIP/IAP/bonus
   quotidien/événements, statut/nom village/social.
2. Profil isolé avec déblocages (niveau ≥ 30) pour les deux mini-jeux.
3. Formatage `.LANG` (`Quest_SkipBTN`), popup de succès, libellés `[verrou]`
   et défilement des panneaux.
4. Référence originale à résolution et sauvegarde égales, puis H2 strict et
   `--baseline` sur le manifeste V9.
