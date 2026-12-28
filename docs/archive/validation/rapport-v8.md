# Rapport de validation des écrans restants — passe V8

Passe V8 du 26 décembre 2026, branche `agent/validation-restants`, base
`57107330e01237a6614f8dec79c1e7f8c7744b02` (« Intègre P4/V6/S3, attribue
R7/H4/V8 »). Elle étend la checklist V4 et la passe V5 aux écrans non couverts :
**succès, menu/aide, VIP/IAP/événements, statut du village, mini-jeux**. Détail
du protocole, mesures et corrections : [research/48-validation-restants.md](../../../research/48-validation-restants.md).
Captures, manifeste, rapport JSON et journaux restent locaux hors Git
(`~/iav-validation/restants/`). Aucun texte `.LANG`, asset ou capture n'est
versionné ici.

**État de la base** : R6 (`agent/ecrans-client`) et R7
(`agent/textures-originales`) ne sont pas intégrées dans cette base. Le client
validé est donc celui de la base `5710733` (après R3/N4/L3/R5/S3/V6/P4), sans
les corrections d'écrans ni de textures originales.

## Synthèse

- **Captures** : 12 états du client courant (fichiers `14-` à `25-` dans
  `~/iav-validation/restants/`), dont 8 à 1280×720 et 4 à 938×522.
- **H2 (`~/iav-validation/suite-v8.json`)** : 10 scénarios d'identité ou
  d'égalité, 9 `pass`, 1 `fail` (`m_egal_village_938` : 544 px divergents,
  0,111 %, MAE 0,079, PSNR 36,33 — animation du village, pas de superposé),
  code de sortie 1. Aucune référence originale n'existe pour ces écrans : il
  n'y a donc pas de mesure 1:1 dans cette passe.
- **Succès** : panneau `K` présent (37 entrées), **popup de succès absent**,
  recouvre la quête, déborde sous la barre basse à 938×522, libellé `SUCCES`
  sans accent, texte magenta.
- **Menu / pause / aide / crédits / contact** : **absents**. `Échap` n'ouvre
  aucun menu (capture identique au village, 0 px divergent) ; aucune touche ni
  panneau dans `main.rs`.
- **VIP / IAP / bonus quotidien / événements** : **absents**. Seuls les
  avantages VIP de montée de niveau (`main.rs`, `level_up_events`) et la lecture
  des tables (`21_018`, `21_023`) existent ; aucun écran. Le panneau `L`
  (`DEBLOCAGES`, ajouté par L3) affiche les 10 paliers de `21_018` (Kung Fu
  Scrat, Sid, Dino World), mais ce n'est pas l'écran VIP/événements.
- **Statut et nom du village / social** : **absents**. Aucun panneau ni état
  dans l'application (la page `VillageStatus` de `reborn-render::scenes` n'est
  pas branchée dans `main.rs`).
- **Mini-jeux** : **régression P0 V5 toujours ouverte**. `M` ouvre puis referme
  dans la même image (`main.rs` l. 2481-2482 puis l. 2658-2666) : capture
  `18-minijeux-touche-M.png` identique au village (`0` px divergent à 1280×720).
  `1`/`2` sans effet hors superposé. Kung Fu Scrat, Sid's Egg Rescue, Dino
  World et loterie restent inatteignables ; barèmes non décodés
  (`RewardScale::default`).
- **Transverse** : glyphes magenta toujours présents (clé `0x4444` non
  convertie dans `load_font_source`, `main.rs` l. 484) ; barre basse de 58 px
  recouvrant les lignes (`main.rs` l. 3467) ; libellés techniques `[K]`, `[L]`,
  `[P]` visibles.

## Checklist exécutée par écran

Preuves : captures locales `~/iav-validation/restants/`, journal
`~/.local/state/reborn/agent/validation-restants/client.log`, rapport
`~/iav-validation/rapport-v8.json` (SHA-256 des captures citées dans
research/48 §2).

### 07 — Succès (`07-succes.md`)

| Action / critère | Observé | Statut |
|---|---|---|
| `K` ouvre le panneau | 37 entrées listées (`0/37` au journal), `sfx_ui_open`/`sfx_ui_close` câblés (code) | partiel |
| Titres depuis `.LANG` | 37 titres localisés affichés (ex. « Débutants uniquement », « Au top du top ! ») | oui |
| Popup `Achievement_Popup_Complete` | absent : aucune occurrence dans `main.rs` ; `sfx_achievement` joué au déblocage (l. 2839) sans popup | non |
| Mise en page | panneau 600 px, `y=64`, `h=26+15×37=581` → bas à 645 ; recouvre OBJECTIFS et, à 938×522, passe sous la barre basse (bas 464) | non |
| Libellés | « SUCCES » sans accent, suffixes `[K]`, texte magenta | non |
| Preuves | `17-succes.png` (1280×720), `23-succes-938x522.png`, `identity_succes_*` `pass` | — |

### 08 — Menu / pause / options / aide / crédits / contact (`08-menu-aide.md`)

| Action / critère | Observé | Statut |
|---|---|---|
| `Échap` ouvre le menu/pause | aucune réaction : `16-menu-pause-echap.png` identique au village (`pause_egal_village_1280` `pass`, 0 px) | absent |
| `H` (essai aide) | aucune réaction : `21-aide-touche-H.png` identique au village (`aide_egal_village_1280` `pass`) | absent |
| Panneau/état menu, options, langue, aide, crédits, contact | aucun dans `main.rs` (aucune clé `MainHelp_*`, `MainCredits_*`, `Contact_*` utilisée) | absent |
| Pile de retour, `m_title` | non testable (pas de panneau) | non testé |

### 09 — VIP, IAP, bonus quotidien, événements (`09-vip-iap-evenements.md`)

| Action / critère | Observé | Statut |
|---|---|---|
| Écran VIP / paliers / avantages | absent ; les tables `21_023` (51 bonus VIP) et `21_018` sont chargées au journal, seul le bonus de montée de niveau est utilisé | absent |
| IAP, monnaies, messages `MessageIAP_*` | absents (aucune occurrence dans l'application) | absent |
| Bonus quotidien / défi quotidien | absents (aucun état `IceAgeDailyBonus`, aucun panneau) | absent |
| Événements communautaires | absents | absent |
| Panneau `L` `DEBLOCAGES` | affiche les 10 paliers `21_018` (dont Dino World 25/35, Kung Fu 3, Sid 30), texte long débordant sur le panneau boutique, `[x]`/`[ ]` techniques | partiel, hors checklist |
| Preuves | `20-deblocages.png`, `24-deblocages-938x522.png`, `identity_deblocages_1280` `pass` | — |

### 10 — Statut / nom du village, social (`10-statut-village.md`)

| Action / critère | Observé | Statut |
|---|---|---|
| Panneau `MessageVillageStatus_*` | absent (`main.rs` : aucune clé, aucun état ; `reborn-render::scenes` définit une page `VillageStatus` non branchée) | absent |
| Nom du village (`MessageVillageName_*`) | absent, aucune saisie possible | absent |
| Social (`MessageHUD_Tools_Social`) | absent du HUD ; `SOCIAL` n'apparaît que dans les paliers `21_018` affichés par `L` | absent |
| Preuves | `15-village.png`, `20-deblocages.png` ; journal : aucune trace de panneau | absent |

### 11 — Mini-jeux, Dino World, loterie (`11-mini-jeux.md`)

| Action / critère | Observé | Statut |
|---|---|---|
| `M` ouvre le menu | échec : ouverture `main.rs` l. 2481-2482 puis fermeture par la branche sans partie en cours l. 2658-2666 dans la même image ; `18-minijeux-touche-M.png` identique au village (0 px à 1280×720) | bloqué P0 |
| `1` / `2` lancent une partie | sans effet hors superposé : `19-minijeux-touche-1.png` identique au village (`touche1_egal_village_1280` `pass`) | bloqué |
| Kung Fu Scrat / Sid's Egg Rescue (HUD, pause, résultats) | code de jeu présent (l. 2528-2720), inatteignable au clavier | bloqué |
| Dino World | absent de l'application ; noyau `DinoWorldProgress` (`reborn-core`) non branché ; paliers 25/35 visibles seulement dans `L` | absent |
| Loterie / chasse au trésor | absente (aucun panneau, aucun état `Lottery_*` dans l'application) | absent |
| Barèmes | `RewardScale::default()` : aucun paiement inventé, conforme à W1 | conforme (limite documentée) |
| Preuves | `18-minijeux-touche-M.png`, `19-minijeux-touche-1.png`, `25-minijeux-touche-M-938x522.png` ; `m_egal_village_1280` `pass`, `m_egal_village_938` `fail` 544 px (animation) | — |

## Écarts priorisés

### P0 — bloquants

1. **Entrée `M` des mini-jeux** : ouverture et fermeture dans la même image
   (`main.rs` l. 2481-2482, l. 2658-2666). Preuves : `18-` identique à `15-`
   (0 px) ; V5 `06-` identique à `03-`. Correction : consommer la touche `M`
   dans une seule branche par image (par ex. n'exécuter la fermeture que si
   `arcade_open` était vrai avant l'entrée du frame, ou traiter l'ouverture
   dans un `else` du bloc de fermeture) ; ajouter un test manuel menu → `1` →
   HUD → `P` → `Entrée` → résultats → `Échap`.
2. **Écrans menu/pause, aide, options, crédits, contact absents** :
   `Échap` et `H` sans effet (`16-`, `21-` identiques au village), aucun état
   ni panneau dans `main.rs`. Correction : implémenter le menu/pause et les
   sous-écrans (`Main*`, `MainHelp_*`, `21_026`, `21_021`, `21_027`) avec la
   pile de retour `FUN_0049e844` et les sons `sfx_ui_open`/`close`/`back`.
3. **Écrans VIP/IAP/bonus quotidien/événements absents** : aucune route ni
   rendu. Correction : exposer VIP (niveaux `21_022`, avantages `21_024`,
   récompenses `21_023`), IAP (messages `MessageIAP_*`), bonus quotidien
   (`IceAgeDailyBonus`, `MessageDaily*`), événements (`21_014`/`21_016`/
   `21_017`) ; ne pas figer les champs numériques non décodés.
4. **Statut/nom du village et social absents** : aucune clé ni panneau dans
   l'application. Correction : brancher le panneau `MessageVillageStatus_*`
   (catégories Animal…Decoration) et le nom (`MessageVillageName_*`) sur
   `IceAgeVillage`/`IceAgeMap` ; prévoir le social sans backend (`server/`
   vide) avec un état documenté.
5. **Glyphes texte magenta (régression R3, toujours présente)** : teinte
   observée magenta sur toutes les captures (ex. titre `14-titre.png`). Cause :
   `load_font_source` (`main.rs` l. 484-509) charge l'atlas `1_000` sans
   `reborn_formats::font::magenta_key_to_alpha` (clé `0x4444`). Correction :
   convertir la clé en alpha avant `RenderFont::new` (ou exposer une texture
   convertie dans le cache) ; test de composition d'un glyphe teinté. Rejoint
   R7 (`agent/textures-originales`).
6. **Rendu 1:1 et écrans absents** : aucune référence originale pour ces
   écrans ; rendu de remplacement (bandes titre, rectangles HUD, panneaux
   noirs, polices/sprite partiels). Correction : campagne R6/R7 puis capturer
   l'original à résolution égale avec la même sauvegarde pour rejouer H2 à
   `threshold = 0`.

### P1 — importants

7. **Popup de succès absent** : `Achievement_Popup_Complete` n'apparaît pas
   dans `main.rs` ; `sfx_achievement` est joué sans affichage. Correction :
   afficher le popup (titre, description, récompense, bouton) et le brancher
   sur les notifications `take_sns_notifications`.
8. **Mise en page des superposés** : succès 600×581 dès `y=64` (`main.rs`
   l. 3267-3275) recouvre OBJECTIFS et passe sous la barre basse à 938×522 ;
   `DEBLOCAGES` 560 px (`l. 3392`) laisse déborder les descriptions et
   chevauche le panneau boutique ; la barre basse fixe 58 px (`l. 3467`)
   tronque les lignes. Correction : réserver la zone basse, limiter la hauteur
   (défilement/colonnes), tronquer ou retourner à la ligne chaque libellé,
   masquer le panneau boutique quand un superposé plein écran est ouvert.
9. **Débordement de la ligne boutique et des textes à 938×522** : la ligne
   `Boutique [P] …` (`l. 3538`) et les descriptions de déblocages sortent de
   l'écran ; les identifiants bruts (`ani_*`) restent affichés. Correction :
   utiliser les clés `.LANG`, découper/tronquer selon la largeur.
10. **Libellés techniques** : suffixes `[K]`, `[L]`, `[P]`, `[O]` et
    compteurs de diagnostic visibles en capture de conformité. Correction :
    les retirer ou les masquer hors mode diagnostic (F3/F5).

### P2 — plus tard

11. **Accents** : « SUCCES » sans accent (limite du jeu de glyphes `1_000`,
    recherche/25) et accents repliés ailleurs. Correction : compléter le
    mapping ou documenter l'écart dans le référentiel.
12. **Sons et transitions** : `sfx_ui_open`/`close` câblés pour `K`/`L`/`O`,
    non écoutés ; durée `Transition::PANEL` 220 ms provisoire non mesurée ;
    `m_title` non vérifié. Correction : écoute ou mesure au journal, capture
    vidéo des transitions.
13. **Dino World et loterie** : noyaux partiels existants (`reborn-core`
    `DinoWorldProgress`, `Currency::LotteryTier*`, sons `sfx_lottery_*`) mais
    aucun écran client ; barèmes et `IceAgeDinoMap`/`IceAgeDTData` non décodés.
    Correction : décoder avant d'implémenter ; ne pas inventer de valeurs.

## Corrections à faire (ordre recommandé)

1. **Entrée `M`** : une seule branche par image (P0 §1) ; test menu → parties
   → résultats.
2. **Magenta → alpha** dans `load_font_source` (P0 §5), puis recapturer tous les
   états.
3. **Écrans absents** : menu/pause/aide/options/crédits/contact, VIP/IAP/bonus
   quotidien/événements, statut/nom du village/social (P0 §2-4), avec les clés
   `.LANG` et tables citées par chaque checklist.
4. **Popup de succès** et **mise en page** des panneaux (P1 §7-8).
5. **Rendu 1:1** (R6/R7) puis paires original/Reborn à résolution et sauvegarde
   égales pour H2 strict ; rejouer la non-régression avec `--baseline`.

## Limites

- Aucune référence originale pour les écrans de cette passe (succès, aide,
  VIP/événements, statut, mini-jeux) ; aucune mesure 1:1 possible, seulement
  identité/égalité et constats visuels.
- Aucun émulateur/Waydroid lancé ; captures statiques (animations non figées :
  `m_egal_village_938` diffère de 544 px, 0,111 %, par animation du village) ;
  aucun son écouté ; profil vide niveau 1 (aucun succès débloqué, aucun popup
  déclenchable).
- Une autre instance `reborn-app` était ouverte sur le bureau ; les captures et
  l'injection clavier ont été ciblées par PID de l'instance V8. L'injection
  passe par Hyprland/XWayland (`hl.dsp.send_key_state`).
- `crates/reborn-app/src/main.rs` et les fichiers interdits n'ont pas été
  modifiés ; les corrections sont documentées, pas appliquées.
