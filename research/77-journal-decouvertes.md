# 77 — Journal des découvertes et des impasses (démarrage)

## 29 décembre — boutique et personnages de quête

[Boutique](92-boutique.md) contrôlée en français à 955 × 522
avec le cadre, la barre sans soldes, la catégorie active et la fiche
du paresseux. Le trajet privé atteint la fin des deux étapes locales.
Les [personnages de quête](92-marcheurs.md) ont des animations
distinctes des villageois génériques. Leur activation et le niveau 2
restent à relier au profil neuf. Essai propriétaire en attente.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

## 29 décembre — chemins, berges et caméra

Le client à 955 × 522 montre les [raccords](91-raccords.md)
et les [berges](91-couches.md) devant l’eau au zoom initial.
Une portion du rivage reste visible à droite. La [caméra](91-camera.md)
suit la consigne puis le compagnon. Parcours privé du logo aux deux
occupants, sans sauvegarde. U030 reste ouvert sur l’apparition dès le
clic et la carte du profil neuf. Comparaison et essai propriétaire requis.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

## 29 décembre — [prix P19 et P6](90-prix.md)

Contrôle Rust à 955 × 522 en français et anglais. Le bouton d’information
au repos, les pièces et les deux montants sont visibles. Le verso reste
ouvert. Parcours jusqu’au second occupant, sans sauvegarde. Comparaison
partielle et essai propriétaire en attente. Voir [marcheurs](90-marche.md)
et [eau](90-ocean.md) pour les limites de projection et de création.

## 29 décembre — [première carte du marché](89-carte.md)

Le diagnostic market affiche le titre de la boutique, le nom et l'image
de l’animal ciblé. Le premier module de la frame reste propre au village.
Contrôle français en 955 × 522. Comparaison partielle avec la capture
privée anglaise, sans utiliser son solde. Manquent notamment prix et icônes,
autres cartes, catégories, fond et barre de ressources. Essai propriétaire
en attente avec la commande ci-dessous. U030 reste ouvert.

## 29 décembre — [contrôle 955 × 522](88-p6.md)

Client Rust français, du logo aux deux occupants. Les cinq légendes du menu,
le titre P6 et les deux légendes secondaires sont visibles. Effets 2 et 7
dessinés, second occupant visible pendant les cœurs, miroir du repère corrigé.
La fin de la file Habitat/Animal ne termine pas le tutoriel.
[Carte P19](88-p19.md) encore vide. Voir U030 et U004.

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Passer les six répliques, ouvrir le menu puis la boutique, cliquer la bande
verte, confirmer sans déplacer, attendre la consigne puis toucher le sol de
l’habitat et le bouton vert. Comparaison originale et essai propriétaire à faire.

## 29 décembre — [premier compagnon](87-selection-compagnon.md)

Le diagnostic market va du logo aux deux paresseux animés. Vérifié en
français sur le client Rust en 1280 × 720. La file Habitat/Animal s'épuise.
Le niveau 2 et le deuxième dialogue ne sont pas reliés. Restent notamment
les marcheurs, l'océan au zoom, la position proposée, P19 et P6 incomplets,
les effets et le départ du second occupant. Essai propriétaire en attente.

## 29 décembre — [consigne Animal](86-consigne-animal.md)

Le diagnostic market affiche la consigne et la flèche après la coche.
Le calcul de hauteur des commandes de pose tient compte du facteur du sprite.
Parcours local en anglais et français à 1280 × 720, sans sauvegarde.
Restent le décalage horizontal du décor après la pose, le contenu de la
carte P19, les effets et la sélection de l’habitat vers P6. Essai propriétaire en attente.

## 29 décembre — contrôle du second dialogue

[Note 84](84-suite-dialogue.md). La version Waydroid est modifiée.
Exclure les soldes observés. P13 retiré du diagnostic P19.
`REBORN_HUD_PREVIEW=story2 REBORN_P55_LANG=0 ./dev run /var/tmp/reborn-p55.qVWSpREh`
isole les sept répliques de 004e7784. Le parcours normal reste au cas 2.
Reprendre sur les cartes de 19_019, puis le placement et P6 (U030).
La fin de la file Habitat/Animal ne valide pas la fin du tutoriel.

Mis à jour le 29 décembre 2026. Ce journal consigne **tout** ce qui est
exploré pendant la reconstruction, y compris les pistes qui n'aboutissent pas
ou qui contredisent une hypothèse antérieure. Les faits confirmés restent
détaillés dans [`76-demarrage.md`](76-demarrage.md) ; les inconnues durables
sont dans [`UNKNOWNS.md`](../UNKNOWNS.md).

## Méthode d'exploration (à chaque étape)

1. **Lire le code** dans Ghidra (copie privée du projet, lecture seule) :
   décompilation de la fonction (`DecompAt`), xréfs (`DecompXrefs`), chaînes
   (`FindStr`), constantes mémoire (`MemVal`/`MemStr`), désassemblage ciblé
   (`Asm`/`At`).
2. **Lire les données d'origine** du cache local : `.LANG` (section, texte
   FR), textures `Bsprite`/`meta`, tables `21_0xx`, ressources APK (XML/AXML).
3. **Croiser** avec les notes `research/` et les entrées `UNKNOWNS.md`.
4. **Implémenter** strictement ce qui est établi, avec test unitaire si
   possible.
5. **Consigner** le fait (avec adresse/table/clé) ou l'impasse dans ce
   journal, puis mettre à jour `76-demarrage.md`, `UNKNOWNS.md`,
   `docs/progress/tranche-1-demarrage.md` et la fiche de reprise.

## 29 décembre 2026 — HUD complet et chaîne de lancement

- Le diagnostic `REBORN_HUD_PREVIEW=start` montre bien la consigne Habitat
  (cas 0 de `006faf54`) : GOALS/OBJECTIFS, STUFF/MENU, Sid, bulle et flèche.
  C'est aussi tout ce que montrent les captures originales du tutoriel
  (`08-village-apres-dialogue.png`, `original-village-tutoriel-1280x720.png`).
  La barre supérieure et la colonne d'actions n'appartiennent pas à cet état ;
  elles n'apparaissent que sur les captures de profil niveau 2
  (`iav_screen.png`, `iav_screen_xp.png`).
- `Habitat` ne charge et ne dessine que les fiches 52, 58, 79, 82, 107, 109,
  110 et 113. La visibilité des autres fiches de `19_000.bin` est recalculée
  par `FUN_005e0850` et `FUN_005540c4` ; les valeurs statiques `+0x14` ne
  décrivent pas l'état affiché. Les ajouter ici serait un écran inventé
  (U005, U029).
- Chaîne de lancement hors ligne précisée : écran 5 (`FUN_004a8524`) → cas
  `0xffffffff` : `d78=7, d74=1, d10=3, d14=1` recharge l'écran 3, dont
  `FUN_004bf8a0` (`Ghidra 004a83a4`) demande 7. Les callers de
  `FUN_0048c6b4` sont `FUN_0050e170` (callback `MessageUpdatePrompt2`),
  `FUN_00525ff0` et les entrées des écrans 8/9 ; les demandes 8/9 viennent
  d'interactions (`FUN_004d1da8`, `FUN_0053a504`). Le trajet automatique vers
  `0048c6b4` reste U028.
- Piste écartée : les ouvertures P=1 décodées (`FUN_00814f90`, confirmations)
  ne sont pas des écrans de lancement. P=62 n'a pas non plus de preuve
  d'ouverture au boot ; aucune page `MainLoadingN` n'est présentée avant P55.
- Code : `FirstOpen` dans `loading.rs` explicite les drapeaux de `0048c6b4` et
  leur consommation unique (`0082108c` → `00505dc8` → `00504e98`) ; le mode
  diagnostic reste séparé et forcé par `REBORN_HUD_PREVIEW`. Test ajouté.

## 29 décembre 2026 — liste d'offres P13 et sortie du tutoriel

- `004951e8 → 0062c6fc` cherche `ani_sloth` par nom dans les offres
  `UI+0xff0..+0xff8`; `UI+0x9bc` reçoit la sélection et `005f1edc` positionne
  page/cursor. `005f1edc` copie les pointeurs visibles dans `UI+0x1008`, puis
  `004db994` met à jour les états dans `UI+0xfa8`.
- Cette route ne remplit pas `UI+0x1050/+0x1068`, que `00494a90` construit
  depuis `0069eaac` et que `61cda4` lit pour dessiner les cartes P13. La
  visibilité des fiches dynamiques et leur lien avec les offres restent
  inconnus; la seule sélection de `ani_sloth` ne permet pas de rendre une
  carte.
- `0048c6b4 → 00642f60 → 0069d8e8` remet les deux arbres de la collection à
  vide. `00832ef4` peut recharger les entrées via `0069dd68`, mais son appelant
  identifié `007b196c` ne charge que pour le tag `IOS`; la branche `ANDROID`
  revient sans chargement. Les exports ne prouvent ni le contenu complet du
  profil neuf, ni un chemin depuis le boot vers ce loader.
- La factory `006f8930` connaît d'autres constructeurs de tutoriel. Le
  dispatch explicite retrouvé dans `004c5148` crée la file initiale; `006f6aac`
  ne rappelle pas la factory à son épuisement. Les xrefs directes n'excluent
  toutefois pas tous les appels indirects au slot. Les captures privées
  disponibles s'arrêtent à la bulle d'introduction et ne montrent ni achat, ni
  pose, ni fin du tutoriel.
- Détails : [P13](71-panneau-p13.md),
  [file Habitat/Animal](82-file-habitat-animal.md), [U030](../UNKNOWNS.md).

## 29 décembre 2026

### Ce qui a été exploré

| Piste | Source | Résultat |
|---|---|---|
| Condition de fermeture du logo | `FUN_005f4b2c` (`0x5f4b2c`), champs `+0xd0c`, `+0xd70`, `+0xd98` ; `LogoViewPlugin` (dex) | `LogoViewPlugin.CloseLogo()` n'a **aucun délai** : il est appelé depuis le natif. Le plugin Java ne fait qu'afficher/masquer une vue. |
| Écran de chargement natif | `arm_561ab0` (panneau P=1, branche `0xb`) | Fond `30_003`, astuce `.LANG` ; voir `76` §2.10. |
| Variante de fond | branche `0xb`, test `UI+0x11fea` | Si `+0x11fea != 0`, le fond est `30_001` au lieu de `30_003`. Condition d'activation non encore trouvée. |
| Pages `MainLoading1..4` | `FUN_0061c87c` (`0x61c87c`), `FUN_0061ca5c` (`0x61ca5c`), bloc de dessin `0x59b484` | `FUN_0061ca5c` choisit une page selon une valeur de progression (`0..100` sur le nombre de pages) ; le texte est dessiné avec la police `0x520`. Le placement exact et le lien avec l'écran de chargement restent à confirmer. |
| Écrans de chargement Java | `GL2JNILib.showloading/hideloading/showLoadingScreen/hideLoadingScreen` (dex), classe `d`, `res/layout/loading.xml` | Il existe un **overlay Java** (`LinearLayout` centré, fond `#551b73aa`, `TextView` 18sp blanc, `ProgressBar`) distinct des panneaux natifs. Son texte vient du natif via `showLoadingScreen`. Lien avec le démarrage à établir. |
| Barre de progression / chargement | `FUN_00492a4c` | Compteur `+0xcc0`, accumulation `+0xcd0`, plafond `200` (déjà noté en `76` §2.2). |
| `MainMiscTapToCont` | `FindStr` | Toujours **aucune xréf** : ne pas l'utiliser pour un écran « toucher pour continuer ». |
| HUD complet au premier village | `19_000.bin`, `FUN_005e0850`, `FUN_005540c4`, captures originales 08/09 vs profil niveau 2 | Absent du tutoriel d'ouverture ; conditions de la barre supérieure et des actions non décodées (U029). |

### Découvertes qui ne convenaient pas / corrections

- **Durée de 2 secondes** : ajoutée par erreur comme valeur provisoire ; elle
  ne vient d'aucune fonction. Retirée (`ca6ea3f`, `17d8405`). Le passage
  logo → chargement est désormais lié au préchargement réel, sans minuterie.
- **Retour manuel Espace** : retiré (`ad2cf6d`) ; le passage doit être
  automatique et à sens unique.
- **Astuce invisible** : l'astuce était bien construite mais recouverte par le
  fond. `reborn-render::compose` trie par `(layer, depth)` et, à clé égale,
  dessine l'élément le plus récent en premier ; le texte avait la même couche
  que le fond et passait donc dessous. Correction : `hint.layer = 1`.
  (Le bug venait de notre composition, pas du code d'origine.)
- **`SNS_Game_Title`** : confirmé utilisé uniquement dans du texte social /
  partage (`FUN_00630cfc`, `FUN_007aadbc`), pas comme écran titre.
- **`FUN_0074534c`** : ne fait pas `hideloading` à proprement parler ; c'est un
  appel interne d'initialisation audio/état. L'appel Java `hideloading` passe
  par le pont JNI et `GL2JNILib.hideloading` (à re-vérifier lors du décodage
  de la fin de chargement).

### À faire ensuite

1. Confirmer `U026` : ce qui déclenche `CloseLogo` et l'état de fin de
   chargement (`+0xd0c`, `+0xd70`, `+0xd98`).
2. Décoder l'enchaînement exact : P=1 (astuce) → éventuelle variante `30_001`
   → pages `MainLoading1..4` → écran suivant (titre ou village).
3. Implémenter uniquement ce qui sera confirmé, avec tests et jalon testable.

### Police de l'astuce (U024)

- `FUN_005e0050(UI, 0x51b, …)` désigne la police `0x51b` = offset
  `UI+0x1cf8+0x28d8`, chargée par `FUN_004bfba0(UI, 1, …)` dans
  l'initialisation des polices (`0x3c06ec`) : c'est **`1_001`**.
- `fonts/glyph-map.json` n'a d'entrée que pour `1_000` (même famille, même
  nombre de frames, 312) : ses index de frames sont réutilisés pour `1_001`.
  `crates/reborn-app/src/loading.rs` charge désormais `1_001.png` avec la
  table de `1_000`.

## 29 décembre 2026 — machine à états de démarrage

- `FUN_004a5568` : dispatch par table (`0x15589cc`, 11 entrées) sur
  `UI+0xd0c` → handlers `FUN_004a5bb0` (1, boot), `FUN_004a7ad4` (2, langue),
  `FUN_004a8088` (3, chargement `SYSTEM`), `FUN_004a8408` (4), `FUN_004a8524`
  (5, mises à jour), `FUN_004a9268` (6), `FUN_004a9328` (7, village),
  `FUN_004b1308`/`4b1a58`/`4b22a0`/`4b30b0` (8..11, chargements avec overlay
  Java `showLoadingScreen`).
- `FUN_004a5b58(ui, id)` écrit `+0xd10 = id`, `+0xd14 = 1` ;
  `FUN_00495fd0` bascule `+0xd0c` et appelle `FUN_00746020` →
  `GL2JNILib.showLoadingScreen` (overlay Android `d.m`, `classes2.dex`).
- **U026 résolu** : le logo n'a ni délai ni minuterie ; il est masqué par
  `hideloading` (`FUN_0074534c`) quand le boot (écran 1) a fini de charger, et
  par `CloseLogo` à l'entrée de l'écran 3 (transition `+0xd16`, `+0xd0c == 3`
  dans `FUN_005f4b2c`). Notre enchaînement préchargement → chargement est
  conforme.
- Init des polices (bloc ELF `0x3c06a0`) : slot `0x28d0` = `1_000` (0x51a),
  `0x28d8` = `1_001` (0x51b), `0x2900` = `1_006` ou `1_000` (0x520, pages
  `MainLoadingN`).
- **Correction (essai propriétaire)** : la branche `0xb` du panneau P=1 ne
  trace pas l'astuce avec `0x51b` ; `FUN_005e0050(UI, 0x51b, …)` est dans le
  cas `0x12` du même bloc. L'astuce de la branche `0xb` passe par
  `FUN_0061db0c` dont l'appel final `0x646018` est un `ret` (tracé natif absent
  de ce binaire). Retour à la police bitmap `1_000` (validée au jalon 2).
- `FUN_004bfba0(ui, id, …)` est un chargeur **sprite** (`"<préfixe>_<id>"`),
  pas un chargeur de police : la note antérieure qui l'appelait « chargement
  de police » est corrigée.
- Prochaine étape : décoder le panneau P=1/P=62 et l'ouverture des panneaux
  pendant l'écran 3, puis les pages `MainLoading1..4` (fond `26_002`, police
  `0x520`, position) pour enchaîner après l'astuce.

## 29 décembre 2026 — pages de récit du chargement

- `FUN_0061ca5c(ui, anim, progression)` (reconfirmé sur la décompilation) :
  `pas = 100 / pages_disponibles` (4 pages → 25), page = `progression / pas`,
  bornée à la dernière page ; en village (`+0xd0c == 7`) la page est 0.
- Le bloc de dessin du récit charge `/26` id 2, prend la police `0x520`
  (→ `1_000` en français, table `0x155b810`) puis trace la page via
  `FUN_0053f500` centrée (`align = 3`).
- Textes français inchangés (`MainLoading1..4`, une seule ligne chacun).
- `loading.rs` affiche la page issue de la progression (0 = `MainLoading1`)
  en plus de l'astuce ; la progression est prête à être branchée sur le
  chargeur réel.

## 29 décembre 2026 — clé magenta des polices et couleur du récit

- **Contour rose corrigé** (E2) : les atlas de glyphes BSPRITE `0x4444`
  stockent la couverture dans le canal vert sur fond magenta `(255, g, 255)`
  (`research/45` §4.1). `loading.rs` convertit désormais cette clé en alpha
  avant l'envoi au GPU, uniquement pour les atlas dont l'en-tête vaut `0x4444`
  (`font_pixels` + test), les autres formats restent inchangés.
- **Couleur des pages `MainLoadingN`** : le bloc de dessin du récit
  (`0x49b484`, atteint depuis `0x480ca8`) appelle
  `FUN_0053f910(ui, 0x520, 2)`. En français (`UI+0x11e84` hors 5..15, branche
  par défaut) la variante 2 donne R = 0, G = `DAT_01658728` = 0.208,
  B = `DAT_01658724` = 0.325 (soit RGB 0/53/83, bleu sarcelle foncé) ;
  `FUN_0078e550(R,V,B,police)` applique la teinte. Le texte est tracé une
  seule fois par `FUN_0053f500` (pas d'ombre). Constante `STORY_COLOR` dans
  `loading.rs`, l'astuce reste en blanc.

## Vérification du facteur portrait P55

- REA sur le binaire local : `FUN_006e1844` applique `0x3faa3d71` aux chemins
  `/30`, `/36` et `/28`; pas de surcharge de cette fonction pour `/26`.
- Correction : `assets/27` n'est pas un repli. `tools/aurora_extract.py`
  l'extrait avec statut `ok`; l'entrée 3 est exactement `00\r\n`.
  `FUN_004bfe7c` sélectionne le tableau de groupe 26 et l'index 3;
  `FUN_004c2448` remplit ce tableau depuis `/27`. `FUN_004bfba0` interprète
  ensuite la valeur zéro avec le profil `DAT_019ac290` et les flags du sprite.
  L'échelle effective n'est pas encore confirmée.
- Le chemin initial est également décodé : init 0048c6b4 écrit `+0xa33=1`,
  `+0xa34=0`, `+0xa36=1`; `UndefinedFunction_0082108c` consomme `+0xa36` et
  appelle 00505dc8, qui ouvre P55 via 00504e98 lorsque `+0xa33` est actif.
  La liaison de ce chemin au cycle normal et à la sauvegarde reste à faire.
- La langue d'interface vient de `GetDeviceLanguage()` → `FUN_004b71c0`, puis
  est stockée à `UI+0x11e84`. Mapping relevé : EN 0, FR 1, DE 2, IT 3, ES 4,
  JP/JA 5, KR/KO 6, ZH 7 (TW 15), PT/BR 8, RU 9, TR 10, AR 11, TH 12,
  IN 13. Le client lit désormais l'indice à partir de la locale Linux.
- Facteur portrait : `FUN_007933ac` met X/Y à 1. `FUN_00788b44` copie
  l'en-tête `/26_003` à `+0x2c0` et ses extraFlags à `+0x2c4`. Avec `/27_003=0`,
  `FUN_004bfba0` laisse le facteur à 1 quand `DAT_019ac290=0`; si ce profil
  vaut 1, le masque `+0x2c5 & 3` (extraFlags `0x200`) le réduit à 0,5.
  `FUN_004a5bb0` active ce profil sous 321 px de plus petite dimension. Le
  client lit la valeur ASCII de `blobs/27_003.bin` conservée par l'importeur,
  extrait les extraFlags via le lecteur BSprite, puis reproduit cette branche
  dans P55. L'ancien cache de test n'a pas `blobs/`; le contrôle utilise un
  cache reconstruit directement depuis l'APK.
- Dialogue d'introduction : `FUN_00504e98` pousse six entrées dans la file
  `FUN_006f39f4`, clés `Dialog_NewStoryDialog_1_1`, puis `_1_4` à `_1_8`.
  Le champ latéral passé dans les appels alterne 0/1. `FUN_006f56ac` appelle
  le callback éventuel puis marque l'entrée courante à fermer via
  `FUN_006f3618`; le dernier élément porte `FUN_004c888c`. Le client charge
  ces six textes et choisit les rangées correspondantes de `19_055`; il fait
  avancer au clic dans les bornes dessinées de la flèche. La zone native de
  hit-test et l'état après le callback final restent à valider.

## 28 décembre 2026 — capture de première ouverture et callback P55

- La capture fournie mettait en regard deux états différents : le client
  affichait P=1 (récit et astuce), l'original affichait P55 (Scrat et
  `Dialog_NewStoryDialog_1_1`). La différence de cadrage et de netteté ne
  pouvait pas être attribuée au même état de rendu.
- Le client charge actuellement P55 par le chemin sourcé
  `UI+0xa36` → `FUN_00505dc8` → `FUN_00504e98`. L'ancien rendu de secours
  récit/astuce a été retiré de `loading.rs`, pour qu'il ne puisse pas se
  substituer à cet état.
- Décompilation directe des fonctions de fin : `FUN_004c888c` nettoie les
  panneaux et appelle `FUN_004e6714`; cette dernière ne modifie que les
  drapeaux des badges de nouvelles selon `GetUnreadNewsNumber()`. Elle ne
  charge pas le village. La branche P55 `FUN_005e1844`, case `0x37`, appelle
  `FUN_004e62dc`, qui ferme des panneaux UI (`0x4f`, `0x34`) et joue
  `sfx_ui_retract` si ses drapeaux l'indiquent. Aucun de ces corps ne prouve
  l'état qui suit la file.
- Capture de notre binaire sur le bureau courant : la fenêtre est portrait
  (955×1048), tandis que la référence fournie est paysage. Elle confirme que
  P55 est rendu, mais ne permet pas de valider le cadrage/qualité contre la
  capture. Aucun zoom ou remplacement de texture n'a été appliqué sans preuve.

## 29 décembre 2026 — cible P55 et suite du tutoriel Habitat

- La cible de P55 n'est pas la flèche : `0049d4c8` appelle `0049c398` quand
  `FUN_0072a8ac(0)` est vrai, c'est-à-dire au relâchement (état 3) sans
  coordonnées. Java `v.a.d(MotionEvent)` mappe UP vers l'état 3 via
  `FUN_00744280(0)` et `FUN_0072a2a4`. Le client avance donc sur
  `is_mouse_button_released(Left)` partout (`release_at`).
- Suite du tutoriel : `004954b4` (bouton 79 STUFF) bascule `UI+a27` et appelle
  `006f7164(...,0)` → `006faf54` cas 1 (clé `TutorialsTutorial_1_Habitat_Shop`,
  flèche 50 à `(X87-50,Y87)`). `00494228` (bouton 87) ouvre le panneau `0x13`
  et appelle `006f7164(...,1)` → cas 2 (bulle masquée, `ani_sloth`).
- Le client ajoute les deux étapes au relâchement ; le tiroir animé et le
  panneau `0x13` restent U030.

## 29 décembre 2026 — blocages du parcours P55 → village → tutoriel

- Le logo restait bloqué en mode diagnostic : `Habitat::load` refusait
  `af.flags & 0x3c` ; or la flèche 50 (cas 1) porte `flags = 4`, un quart de
  tour horaire. `Sprite::draw_flags` applique maintenant ce masque autour de
  l'origine du sprite (`0078c64c`, recherche 32), et le chargement accepte
  les bits 0–2 (miroirs + quart de tour) en refusant 0x38.
- En parcours normal, la dernière réplique P55 restait affichée : la scène
  et le HUD n'étaient chargés qu'en diagnostic et `dialogue_open` n'était
  jamais remis à faux. La chaîne `00504e98` (attente 1000, zoom 1000 avec
  callback `004975f8`, attente 1500) et le cas 0 `006faf54` s'exécutent
  maintenant aussi dans le parcours normal ; les relâchements suivants
  atteignent le HUD.
- Animation oubliée : la flèche P55 utilise l'animation 0 de `28_000`, jouée
  en boucle par `0049d4c8` / `008569e8`. Elle est désormais échantillonnée.
- Vérifié à l'écran en 955 × 522 : P55 défilé en six relâchements, attente
  puis zoom, cas 0 avec Objectifs/Menu, clic STUFF → cas 1 (bulle Shop,
  flèche tournée), clic Shop → cas 2 (bulle masquée). Acteurs du village,
  sons et panneau 0x13 restent hors de ce jalon (U003, U016, U027, U030).

## 29 décembre 2026 — remplissage P13 et callbacks vers la file

- `00494a90` reconstruit les rangs de P13 à partir de `0069eaac`, avec 12
  positions UI ; `004945ec` ouvre ce panneau et cherche `ani_sloth` dans la
  collection uniquement sous la garde d'étape type 3. L'index de repli zéro ne
  garantit pas une carte. Le reset `0069d8e8` reste le dernier état profil neuf
  Android prouvé; aucune source ne peuple ensuite son singleton avant P13.
- Dans `0050bf6c`, les cases `0x32/0x33` peuvent rappeler le tuto et
  `006f6aac` si l'article courant n'est pas `UP13SidDiving_T0`. Cette route
  n'identifie ni l'interaction émettrice ni la destination après l'épuisement.
  Elle élargit la piste des callbacks sans prouver une étape ultérieure.
- `0080834c` initialise le portefeuille neuf avec les valeurs lues `5000` et
  `20` dans l'exécution isolée documentée en [82](82-file-habitat-animal.md);
  U021 est maintenant limité au header de sauvegarde opaque et son évolution.


### 29 décembre — [contrôle de pose](85-effets.md)

Le diagnostic market passe par les contrôles de fonds et la coche à
l'origine proposée. La durée de chaque effet est lue dans 46_000.
Rendu des effets et étape Animal à compléter. Le parcours normal reste au cas 2.
