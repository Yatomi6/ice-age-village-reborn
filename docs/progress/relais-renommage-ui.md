# Relais — point O : panneau `0x33` (nom du village), rendu et ergonomie

Branche `agent/renommage-ui`, base `e075a53`. Implémentation :
`1da95eccf84eab92d1da1fe6b52aa3c0eff953f9`.
Fichier modifié : `crates/reborn-app/src/loading.rs` uniquement.
Sources : [243](../../research/243-renommage-village.md),
[276](../../research/276-p14-mesure.md), dump `~/tmp/reborn-exports/all.txt`,
`libiceage.so` (SHA `4b3b342b…`, ELF = Ghidra − `0x100000`).

## Établi par le code et les assets

- **Bras P=51** : la table de dispatch `0x1659640` (Ghidra) envoie P=51 sur
  ELF `0x4626a4` (Ghidra `0x5626a4`). Le bras distingue `w25 = 7, 8, 9` :
  - `w25 = 7` compose `MainContinue` et le dessine avec le style `0x51d`
    (objet `[UI+0x1cf8]+0x28e8`), alpha `0xFF`, alignement 3 ;
  - `w25 = 9` compose `MessageVillageNaming` (chaîne à ELF `0x1561d2f`,
    `add #0xd2f` à `0x4626f8`) et le dessine avec le style `0x51a`
    (`+0x28d0`), alpha `0xFF`, alignement 3, largeur de la fiche ;
  - les deux appellent `0078e550(1,1,1)` puis `00792cf8` **une seule fois** :
    pas d'ombre (contrairement au titre de P14, `00542f48`).
  - `0x51a = 1_000` (research/262, 265, 271) et `0x51d = 1_003`
    (`companion.rs:135`, research/271) : le titre du panneau est en `1_000`,
    le libellé du bouton en `1_003`.
- **Géométrie** : `28_002` (fiches 2 et 5, sprites 202) est au profil **HD
  1,33**, comme P14 (`006e1c60`/`006e1ebc`, research/274/276). Preuve interne :
  le trou de l'anneau de `28_002` f6 est centré vers (714, 96) en brut ; à
  ×1,33 autour de l'origine (491, 191) il tombe à (878,6 ; 64,7), soit la
  croix (788, 61) + décalage `dx = 491·w/960 − 491` (+91 à w=1138) et +2 en y.
  À l'échelle 1, l'anneau était à 80 unités de la croix.
- **Fiches** (blob `19_051`) : 1 = croix (`28_000`), 2 = corps (`28_002` f6),
  3–4 = Crash et Eddie (`36_000` f23/f25), 5 = fond du champ (`28_002` f77),
  6 = bouton (`28_000` f4), 7/8/9 = zones bouton/champ/titre (type 7).
  La croix du blob est le carré `28_000` f12 (mot 20 = 32) ; la mesure de P14
  retient le **disque f70/f71** (research/276) ; la zone de clic reste la
  boîte de f12. Le bouton a f4 au repos et **f5** appuyé (mot 20 de la fiche 6).
- **Ordre** : la croix est peinte **après** le corps (l'anneau a un trou
  transparent ; à l'échelle 1 l'ordre n'importe pas, à ×1,33 oui).
- **Champ** : `EditText` Android géré par `VirtualKeyboard::ShowKeyboard` ;
  prérempli `MessageHUD_Name`, sélection repliée **en fin de texte**
  (`classes2.dex`, research/243), limite **15 unités UTF-16**
  (`InputFilter.LengthFilter`). Ni le texte ni le curseur ne viennent du blob :
  le client les redessine.

## Implémenté

- Cadre `28_002` f6/f77 en HD 1,33 ; personnages et bouton à l'échelle 1 ;
  décalage d'ancre partagé `dx` inchangé.
- Croix f70 (f71 appuyé) +2 y, peinte après le corps ; hit f12. Bouton f4/f5,
  hit f4 ; l'appui doit commencer et finir sur la même cible (`pressed`).
- Titre `MessageVillageNaming` en `1_000`, blanc, centré, ajusté à la largeur
  de la fiche 9 (`00792cf8`), **sans ombre** ; il ne chevauche plus la bordure.
- Libellé `MainContinue` en `1_003` (repli `1_000` si l'atlas manque), centré
  dans la fiche 7, ajusté à sa largeur.
- Champ aligné à gauche dans la zone de la fiche 8 (déjà en retrait de 19
  unités dans la barre HD), curseur clignotant, voile de sélection.
- Clavier physique : Retour arrière/Suppr/flèches avec répétition, Début/Fin,
  Maj+flèches/Fin pour sélectionner, Ctrl+A/C/V/X (presse-papiers miniquad),
  Entrée valide ; clic dans le champ avec glisser pour sélectionner.
- Croix et Entrée valident/annulent ; `took_escape()` annule sur Échap.
- Flux inchangé : prérempli, 15 unités UTF-16, vide/égal au libellé → nom par
  défaut, persistance `IceAgePlayerVO` v38 sous `REBORN_SAVE_ON=1`, XP de sortie
  de tutoriel bloquée par `exit_award_blocked`. La frame d'ouverture n'est pas
  traitée (pas de validation accidentelle du libellé par défaut).

## Hook `main.rs` à ajouter à l'intégration

Dans `crates/reborn-app/src/main.rs`, remplacer :

```rust
if is_key_pressed(KeyCode::Escape) && !debug_menu::took_escape() {
    break;
}
```

par :

```rust
if is_key_pressed(KeyCode::Escape)
    && !debug_menu::took_escape()
    && !loading.as_mut().is_some_and(|screen| screen.took_escape())
{
    break;
}
```

`took_escape()` retourne vrai et annule le panneau seulement s'il est ouvert ;
sinon Échap quitte le client comme avant. (Sans ce câblage, Échap quitte encore
le client ; les autres commandes du panneau fonctionnent.)

## Vérifications

- `cargo test --locked -p reborn-app` (cible partagée, `CARGO_BUILD_JOBS=2`) :
  317 réussis, 0 échec, 31 ignorés. Nouveaux tests : `naming_fiches_use_hd_and_round_cross`,
  `naming_hd_layout_matches_the_p14_measurements`, `fit_scale_matches_00792cf8`,
  4 `field_editor_*`, `naming_capture` mis à jour (HD, ordre, croix, sélection,
  appui incohérent, annulation, validation).
- `cargo clippy --locked -p reborn-app --all-targets` : code 0, aucun nouveau
  avertissement sur le code ajouté ; restent les avertissements préexistants,
  `rounded_top`/`rounded_gradient` et `took_escape` « jamais utilisé » tant que
  le hook `main.rs` n'est pas câblé.
- Captures hors dépôt (Xvnc, cache `reborn-p55`), test ignoré exécuté :
  `.freepi/screenshots/panneau-0x33-1280x720.png`,
  `panneau-0x33-selection-1280x720.png`, `panneau-0x33-1920x1080.png`.
  Vérifié : cadre HD, disque dans l'anneau, titre sous la bordure, champ à
  gauche avec curseur, « CONTINUER » en `1_003`, voile de sélection.
- `cargo fmt` non lancé sur tout le workspace (il reformate les autres
  crates) ; `loading.rs` a été formaté seul et les autres fichiers ont été
  laissés intacts.

## Écart avec l'énoncé / incertain

- L'énoncé proposait une « police de titre avec ombre » : le binaire P51 montre
  `1_000` **sans ombre** pour le titre et `1_003` pour le bouton. C'est ce qui
  est implémenté ; une capture de l'original du panneau `0x33` reste absente.
- L'alignement à gauche, la couleur du curseur/voile, la cadence de clignotement
  (0,53 s) et de répétition (0,40 s / 0,05 s) sont des choix d'ergonomie : le
  champ original est un widget Android, ces valeurs ne sont pas dans le blob.
- Le popup `0x25` conditionnel après validation (`004cc870` →
  `FUN_006c317c`), le drapeau `+0xbd` et les sons `sfx_ui_*` ne sont pas
  implémentés (le client n'a pas de lecteur audio).
- `clipboard_get` X11 peut bloquer si le propriétaire du presse-papiers ne
  répond pas (comportement de miniquad) ; Ctrl+V est le seul appel concerné.

## UNKNOWNS à ajouter (par l'intégrateur)

1. `0x33` : style exact de l'`EditText` Android (police, couleur, padding,
   alignement) — le client dessine en `1_000` blanc, aligné à gauche (probable).
2. `0x33` : clic hors panneau (fermeture ou non) et touche Retour Android ;
   le client laisse le panneau ouvert et n'utilise que croix/Échap.
3. `0x33` : variante `w25 = 8` du bras P51 (style `0x51c`) et hint
   `Android_NoVillanameKorean` (Ghidra `0x5842d0`) non affichés.
4. `0x33` : condition exacte du popup `0x25` après validation
   (`FUN_006c317c`) et persistance du drapeau `+0xbd`.
5. `0x33` : HUD/barre laissés visibles derrière le panneau (pas de voile dans
   `19_051`) ; à confirmer sur l'original.
6. `0x33` : son `sfx_ui_select`/`sfx_ui_confirm`/`sfx_ui_close` non joués
   (absence générale de lecteur audio dans le client).
