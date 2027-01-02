# 281 — Kung Fu Scrat : jetons, interfaces et mini-jeu

Vérification statique du dump Ghidra (`~/tmp/reborn-exports/all.txt`), de
`libiceage.so` (adresse Ghidra = ELF + `0x100000`) et du cache privé
`/var/tmp/reborn-p55.qVWSpREh` (`21_000`, `21_001`, `21_019`, `.LANG`,
`blobs/19_*`). Aucune valeur n'est inventée : ce qui reste hors source est
dans `UNKNOWNS.md` (U084, U120 à U125).

## 1. Monnaie de jetons (U084 tranché)

- **Emplacement** : slot 2 du porte-monnaie (`manager+0x70`). Lecture
  `FUN_00808580(manager, slot)`, débit/crédit `FUN_008085cc(manager, slot,
  delta)`. La sortie JSON de `FUN_006e914c` nomme le slot 2
  `_kung_fu_scrat`.
- **Crédit** : `FUN_0066c8d4` crédite le slot 2 (type 8). La récolte du
  bâtiment `spe_kungfuscrat` passe par `FUN_00710a04` : entrée `21_001`
  type 3, sous-type 1, `loc_key=ElementName_Spe_KungFuScrat`, `ints[4] = 1`.
  L'entrée `21_019` `KUNG_FU_SCRAT` (id 707) porte `kind = 4`.
- **Débit** : `FUN_006e0048` / `FUN_006dd58c` débitent le slot 2 pour une
  partie payée en jetons.
- **Affichage** : la barre supérieure n'affiche que les slots 0 et 1
  (`FUN_00808580`, research/98) ; le solde de jetons est suivi par le client
  (slot 2) et affiché dans l'écran d'accueil (notre ajout : ligne d'aide et
  solde). La sauvegarde du solde n'est pas dans les blocs E3 décodés :
  session seulement (voir U120/U121).
- **Jeton gratuit quotidien** : `Minigame_KungFuScrat_Tuto_TokenHelp` dit
  qu'on obtient des jetons par la récolte des bâtiments de mini-jeux et
  parfois les tas de neige ; le prompt de tranche indique « un jeton gratuit
  par jeu et par jour ». Le mécanisme exact (date, remise à zéro) est dans
  le bloc UI fusionné ; le client applique : première partie payée du jour
  gratuite (`charge_token_play`, confiance moyenne, U121).

## 2. Interfaces

- **Entrée** : clic sur le bâtiment `spe_kungfuscrat` non prêt → fiche **P6**
  (`19_006`) : titre `ElementName_Spe_KungFuScrat` (fiche 10), bouton vert
  `MessageContextButtonMinigameKungFuScrat` (« Play game! » / « Jouer ! »,
  fiche 3 et libellé fiche 12), boutons `Move` / `Put Away` (fiches 7 et 4,
  icônes fiches 6 et 8 de `24_004`), rendement en jetons `+N` avec l'icône
  `\[119]` (fiche 16) et temps de production restant avec l'icône `\[183]`
  (fiche 15), croix fiche 0. Capture du propriétaire du 2 janvier 2027 :
  mêmes positions, textes, icônes et couleurs. Le clic sur le bouton vert
  (`004deee0`) ouvre la session UI `KungFuScratMinigame` (`FUN_007b494c`) ;
  fermeture `0049cf14` (état UI `0x30`), `0049cff8` (`0x34`). Production
  prête : la récolte reste prioritaire sur l'ouverture de la fiche
  (research/256).
- **Accueil** : panneau `19_048` (46 lignes), implementé d'après la capture
  de référence du propriétaire (2 janvier 2027). Les atlas `40.pak_000` et
  `40.pak_003` sont bien dans le cache, sous leur nom packé (repli
  `stem.replacen('_', ".pak_", 1)` de `book.rs`, ajouté à `intro::Sprite::load`).
  Géométrie `005536bc` : décalage partagé des enfants de la racine
  (`rows[0][1]`) `rows[0][2]*w/960 - rows[0][2]` (510 → +94 à w=1137) ;
  ligne 1 (neige) ancre propre `x*w/960 - x` (`r[26]` bit 0) ; lignes 0 et 1
  étirées horizontalement (`r[28]` bit 0 → `w/960`).
  Lignes visibles : dessin `r[10]=1` et `r[7]=-1` (exclut les étincelles
  41–44, `r[7]` 2/6/5/4) ; textes `r[7]=1` ; lignes hors écran ignorées.
  Fonds et cadres : `40.pak_000` f1 (décor), `26_002` f0 (neige), `40.pak_003`
  f1 (panneau bleu 640×500), f0 (bordure), f2/f3 (vignettes
  PIRANHAS/SPIKY FISH), `28_002` f95 (carte vide) ; sur la capture avec
  personnage, la carte est `28_002` f104 (525×134) et la croix ronde
  `28_000` f70 sous l'anneau blanc `28_002` f102 (la table porte f95 et f12 :
  états non décodés, U126).
  Textes, police `1_000` (celle de P6, pas `1_005`), blanc ; bleu palette 1
  `[34,150,201]/255` (`0053f910`) pour le nom et les soldes : fiche 13
  `Tuto_Content1`, 14 `Tuto_Content2`, 17 `ElementName_Ani_Sloth2`, 19
  `Tuto_PayToken` (« Jouer pour 1 \[119] » + icône inline `24_000` f119), 21
  `Tuto_Practice` (deux lignes), 24 solde de jetons, 40 solde de glands. Le
  titre `Tuto_Title` et l'aide `Tuto_TokenHelp` ne sont pas dessinés sur cet
  écran.
  Personnage : `21_001` `ani_sloth2` (v12c 101 → `48_001`), anim 66, premier
  aframe → frame 278 (bounds -22,-70,42,84), centré dans la boîte de la fiche
  16. Icônes des soldes : `24_000` f136 (jeton) et f181 (gland) ; pilule
  blanche `28_002` f200 (360×30), centrée sous la carte (y 602), dessinée
  sous les icônes (aucune ligne de table : U126).
  Le clic sur la fiche 20 (orange) lance `Practice`, la fiche 18 (verte)
  lance la partie payée en jetons ; la croix (fiche 6) ferme le panneau.
- **Prix** : `Tuto_PayAcorn` (« Play for %d [29] ») et `Tuto_PayToken`
  (« Play for %d [119] ») existent, mais aucun prix chiffré n'est dans le
  client ; le coût retenu est 1 jeton (un jeton par récolte, un jeton gratuit
  par partie/jour), confiance moyenne, U122. Le paiement en glands n'est pas
  proposé (prix inconnu).
- **HUD** : `Minigame_KungFuScrat_HUD_Score` (`%d`), `_Time` (`%s`),
  `_Combo` (`x%d`), `_Hit`, `_Miss`, `_Bonus`, `_Bonus_2` ;
  `FUN_006a2e7c` construit les textes Hit/Miss/Bonus/Combo, `FUN_006a5128`
  peint Score/Time (`+0xafc`, `+0xb04`/`+0x830`).
- **Fin** : `Win_Title`, `Win_Content1..3`, `Win_Subtitle2`,
  `Win_Button_Continue`, `Lose_Button_Rertry`, `Lose_Button_Later`,
  `Reward_Practice`, `Jackpot_Title/Content/Button_Continue`, nouveau record
  `NewHighScoreTitle` ; panneau `19_069` (record) utilisé pour le résultat,
  fond `30_002` absent du cache (U123). Aucun montant de récompense : voir
  U120.
- **Pause** : `Minigame_KungFuScrat_Pause` (`FUN_006a10e0`), non implémentée
  (bouton/geste non décodé, U124).
- **Vidéo publicitaire** : `Ad_Minigame_*` non implémentée (pas de pub dans
  le client), U122.

## 3. Machine à états `FUN_006a3608`

- États `+0xa70` : 1 démarrage, 2 vagues, 3/4 fin, 5 pause, 6/7 nettoyage,
  8 séquence bonus (`+0xb3c = 6000` ms, `FUN_005113c0`).
- **Durée / temps** : `+0xb04` est initialisé par `FUN_006a149c` à une
  valeur ≤ réglage `0x73` (= 3). Il est décrémenté de 1 par
  `FUN_006a64a4` sur collision d'un poisson à pointes ou sortie de poisson ;
  à 0 (`< 1`), la branche `FUN_006a2924` (perdu) est appelée. Le score reçoit
  `0x2d1` (= 10) chaque seconde (`+0xac0` boucle de 1000 ms).
- **Paliers** : `FUN_006a1f38` : `+0xab4 = int(0x79+3L)` et
  `+0xaac = int(0x78+3L)` ; bonus de temps
  `int(0x2be * int((t/1000)/0x2c1))` ajouté à `+0xaac`, et
  `int(0x2bf * int((t/1000)/0x2e1))` ajouté à `+0xab4` ; cible
  `+0xa98 = ab4 + aac` ; intervalle de spawn `+0xa9c = int(0x77+3L / a98)`.
  Progression `+0xab0` comparée à `ab4 + ab0` (l'écriture de `+0xab0` n'est
  pas retrouvée dans le dump ; le client incrémente la progression de la
  valeur du poisson, U125). À la cible, `L` passe à `rand%5+10` si
  `+0x838 < 0`, sinon `rand%5+5` après le palier 5.
- **Apparitions** `FUN_006a2104` : coin par `rand%1000 < 501` sur les deux
  axes ; type 3 si `(rand % (100/0x2c3)) == 0` et temps < `0x2c7` ; type 4 si
  `(rand % (100/0x2c4)) == 0` et temps ≥ `0x2cb` ; vitesse
  `0xa6 + fraction*(0xa7-0xa6)`, angle `0xa4 + fraction*(0xa5-0xa4)`,
  échelle `0x2c8` pour le type 4. Le client ajoute un poisson à pointes
  (type 2) avec une probabilité de 17 % plafonnée à 2 simultanés (approximation
  documentée, U125).
- **Collisions** `FUN_006a5ce8` / `FUN_006a4604` : segment du balayage contre
  le rectangle du poisson ; type 1 = valeur 1, type 2 = temps −1 et combo
  remis à 0, type 3 = `0x2c5` (= 3), type 4 = `0x2c6` (= 5).
- **Score** `FUN_006a62c4` : combo `+0xaf4` incrémenté, puis
  `score += valeur × combo × 0xa9` (`0xa9 = 500`), plafond de combo `+0xae8`.
- **Jackpot** : `+0x2ea` (= 6) comparé au niveau joueur (`player+0x280`) et à
  la quête `KungFuScrat1` active (`+0x50`) ; état 8 pendant 6000 ms. Practice
  (`+0xb38`) saute record et jackpot.
- **Fin** : record `player+0x29c` ; événement `0x45` si record, `0x34` sinon ;
  quête kind `0x1a` (26) ; classement `FUN_0050d26c` (`0xc`). Aucun crédit de
  devise dans la machine (U120).

## 4. Réglages `21_000` utilisés (cache local)

| Id | Valeur | Rôle |
|---|---|---|
| `0x73` | 3 | unités de temps initiales (`+0xb04`) |
| `0x77..0xa3` | 3000 / 3,1,0 / … | budget, cible et points par palier (`0x77+3L`, `0x78+3L`, `0x79+3L`) |
| `0xa4`, `0xa5` | 60, 65 | angle min/max |
| `0xa6`, `0xa7` | 800, 1000 | vitesse min/max |
| `0xa9` | 500 | multiplicateur de score |
| `0x2be`, `0x2bf` | 1, 1 | bonus de cible / de points |
| `0x2c1`, `0x2e1` | 30, 40 | intervalles des bonus (s) |
| `0x2c3`, `0x2c4` | 5, 5 | probabilités types 3 et 4 |
| `0x2c5`, `0x2c6` | 3, 5 | valeurs types 3 et 4 |
| `0x2c7`, `0x2cb` | 30, 50 | seuils temporels types 3 et 4 |
| `0x2c8` | 1.2 | échelle type 4 |
| `0x2d1` | 10 | score ajouté chaque seconde |
| `0x2e4` | 15000 | durée de réarmement (ms) |
| `0x2ea` | 6 | niveau minimal du jackpot |

## 5. Implémentation

- `crates/reborn-core/src/kung_fu.rs` : `KungFuConfig`, `KungFuGame`
  (paliers, spawns LCG `1664525/1013904223`, balayage, score/combo, temps,
  jackpot, record), jetons (`harvest_tokens`, `charge_token_play`), tests
  déterministes (barème, apparition, score, poisson à pointes, sortie,
  palier, bonus de temps, record/jackpot, jetons, Practice).
- `crates/reborn-app/src/loading/kungfu.rs` : accueil `19_048`, partie
  jouable (piranhas/poissons à pointes `21_001`, HUD), écran de jackpot, résultat `19_069`, retour village.
- `loading/hud.rs` : slot 2 = jetons (`tokens_gained`/`tokens_spent`,
  `charge_kung_fu_token`), record, récolte `spe_kungfuscrat` → `Drops`
  `Gain::Tokens` (pickup automatique, `ints[4]`), `request_kung_fu`.
- `loading/companion.rs` : `MinigamePanel` (P6 `19_006`, icônes 119/183
  de `24_000`, icônes de boutons 90/91 de `24_004`) et `ObjectAction::PlayGame`.
- `loading/movement.rs` : clic sur le corps du bâtiment `spe_kungfuscrat`
  non prêt → sélection P6 (`selected_kung_fu`, `kung_fu_production`) ;
  récolte prête → jeton.
- `loading/hud.rs` : sélection et dessin du panneau P6 de l'attraction,
  `selection_action` route `PlayGame` vers `request_kung_fu`.
- `loading.rs` : ouverture/fermeture de l'écran, gestion des clics.

## 6. Limites

- Récompense chiffrée et crédit de fin de partie : bloc UI fusionné, non
  décodés → `RewardScale` vide, aucun montant inventé (U120).
- Jeton quotidien, coût en glands, pub vidéo, mapping exact des fiches P48,
  pause/classement/partage, décor 3D et textures de fond absentes → U120 à
  U125.
