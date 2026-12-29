# 76 — Démarrage : chargement, écran titre, entrée dans le village

## 29 décembre — contrôle du second dialogue

[Note 84](84-suite-dialogue.md). La version Waydroid est modifiée.
Exclure les soldes observés. P13 retiré du diagnostic P19.
`REBORN_HUD_PREVIEW=story2 REBORN_P55_LANG=0 ./dev run /var/tmp/reborn-p55.qVWSpREh`
isole les sept répliques de 004e7784. Le parcours normal reste au cas 2.
Reprendre sur les cartes de 19_019, puis le placement et P6 (U030).
La fin de la file Habitat/Animal ne valide pas la fin du tutoriel.

Analyse du 28 décembre 2026. Sources : `libiceage.so` (copie privée du projet
Ghidra `~/tmp/ghidra_proj_e7`, lecture seule, base d'image `0x100000`,
SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`),
cache local `~/iav-cache` (lecture seule), notes antérieures
[30](30-interface-1to1.md), [34](34-audio-jeu.md), [64](64-ui-panneaux.md),
[66](66-panneau-ui.md).

Adresse Ghidra = vaddr ELF + `0x100000`. Les sorties brutes restent hors dépôt.

## 1. État de l'analyse

Analyse **en cours**, première passe. Ce document distingue les faits vérifiés
(lus dans le binaire ou le cache) des hypothèses restant à confirmer.

## 2. Faits vérifiés

### 2.1 Chaînes `.LANG` présentes et référencées

Cache local (16 langues, 13 784 entrées) :

| Clé | Section | Texte EN | Texte FR |
|---|---:|---|---|
| `SNS_Game_Title` | 23 | Ice Age Village | L'Âge de Glace : Le Village |
| `MainMiscLoading` | 37 | Now Loading... | Chargement... |
| `MainMiscTapToCont` | 38 | Tap the screen to continue | Touche l'écran pour continuer |
| `MainContinue` | 44 | CONTINUE | CONTINUER |
| `MessageLoadingScreenHintTip` | 555 | Tip: | Astuce : |
| `MessageLoadingScreenHint1`…`23` | 532–554 | astuces de chargement | idem |

Chaînes et xréfs dans `libiceage.so` (script `FindStr.java`) :

| Chaîne | Adresse | Xréfs (Ghidra) | Note |
|---|---|---|---|
| `MainMiscLoading` | `01662152` | `004b2610`, `004b31fc`, `00563320` | `563320` tombe dans le corps P=62 (`563304`) |
| `SNS_Game_Title` | `01662dc9` | `00630ddc`, `006359b0`, `007aaedc` | `630cfc` : grand corps UI ; `7aadbc` : texte de partage social |
| `MessageLoadingScreenHint` | `0165c6d5` | `00493108`, `00492a4c`, `00495fd0`, `00493a74` | astuces de chargement |
| `MessageLoadingScreenHint` | `0166236b` | `00493a98` | `493a74` construit la clé `MessageLoadingScreenHint<N>` et formate le texte |
| `m_title` | `0165f46f` | `004bcdb0`, `0053a59c`, `00523e54`, `005e0e34` | arrêt/lecture de la musique du titre |

### 2.2 Panneaux liés au chargement (carte 64)

| P | Corps (bloc UI) | Rôle | Preuve |
|---:|---|---|---|
| 1 | `561ab0` | Chargement / astuce | `MessageLoadingScreenHintTip` |
| 62 | `563304` | Chargement | `MainMiscLoading` |
| 42 | `5601f8` | Téléchargement | `MessageDownloadPrompt` |
| 53 | `562530` | Pourcentage | format `%d %%` (usage exact à confirmer) |
| 39 | `55f5a8` | Quitter / réessayer | `MainQuit`, `MainRetry` |

`FUN_00493a74` (Ghidra `0x493a74`) construit la clé d'astuce :
`"MessageLoadingScreenHint" + index` (concaténation à `0x493a98`) puis appelle
`0x72ea74` (résolution de texte) et `0x641c3c`. Confiance élevée sur le
mécanisme, index restant à préciser.

`FUN_00492a4c` (Ghidra `0x492a4c`) contient la progression de chargement :
compteur `+0xcc0`, accumulation `+0xcd0`, plafond `200`, et une série de
drapeaux globaux `019ac2a4..019ac2b2` qui déclenchent des étapes (boutique,
nurserie, message, etc.). Confiance élevée sur la lecture du code ; le lien
exact avec l'écran de chargement initial reste à établir.

### 2.3 Pages d'introduction « MainLoading1..4 »

Le cache local contient quatre textes de récit d'ouverture (EN/FR) :

| Clé | Début (EN) |
|---|---|
| `MainLoading1` | Life in the Ice Age was peaceful. Sloths were slothing and mammoths were... mammothing. |
| `MainLoading2` | All the animals were happy in their frigid habitat, living in perfect glacial harmony. |
| `MainLoading3` | But little did they know that underneath the surface... |
| `MainLoading4` | And then... one day... a tiny acorn and a persistent saber-toothed squirrel changed the whole world... forever. |

`FUN_0061c87c` (Ghidra `0x61c87c`) construit dynamiquement la clé
`"MainLoading" + index` (xref `0x61c8b4` vers la chaîne `0166235f`) puis
résout le texte localisé via `0x72ea74`. Le mécanisme est identique à celui des
astuces (`FUN_00493a74`). Confiance élevée sur la construction de clé.

Ses appelants directs sont des entrées de tables de données
(`017870c4`, `017b84b8`, `01880a9b`) et un site d'appel direct à `0059b4c8`
(dans le bloc UI, précédé d'un appel à `0061ca5c` qui calcule probablement
l'index de page). Le gestionnaire de séquence complet reste à identifier.

### 2.4 Chaînes non référencées (à ne pas utiliser)

- `MainMiscTapToCont` : présente dans le cache `.LANG`, **aucune xréf** dans
  `libiceage.so` (recherche `FindStr`). Elle ne doit pas servir à inventer un
  écran « toucher pour continuer ».
- `SNS_Game_Title` : xréfs uniquement dans du texte social/partage
  (`FUN_00630cfc`, `FUN_007aadbc`), pas dans un écran titre.

### 2.5 Entrée native et écrans de chargement Java

- Export JNI `Java_com_gameloft_android_ANMP_GloftIAHM_GL2JNILib_init`
  (ELF `0x6444a4`, Ghidra `0x7444a4`) : initialise les ponts JNI puis appelle
  `FUN_007433b4` (Ghidra `0x7433b4`).
- `FUN_007433b4` récupère des méthodes Java de `GL2JNILib` :
  `showloading()`, `hideloading()`,
  `showLoadingScreen(IIILjava/lang/String;Ljava/lang/String;Z)V`,
  `hideLoadingScreen()`, `isShowingLoadingScreen()`, `hasEnoughFreeSpace()`,
  `getZipFilePath(String)`. Confiance élevée (chaînes et signatures lues).
  Il existe donc un **écran de chargement côté Java/Android** distinct des
  panneaux UI internes (P=1, P=62).
- Export `…GL2JNILib_stateChanged` (Ghidra `0x744964`) → `FUN_00743e38` :
  bascule pause/reprise (arrêt et relance de l'interface), pas la séquence de
  démarrage.
- Exports liés au démarrage Android :
  `…PackageUtils_JNIBridge_NativeSplashScreenFunc` (Ghidra `0x45fba0`) et
  `…SplashScreenActivity_splashScreenFuncGLOT` (ELF `0x385470`, Ghidra
  `0x485470`). Leur contenu reste à décompiler.

### 2.6 Aides de dessin et ressources (d'après 63/71 et lecture)

- `FUN_006e1844(res, nom, id)` : charge une ressource par nom (`"/30"`, `"/32"`,
  `"/34"`…) ; le sous-index est `id % 100`. Les noms `"/30"`, `"/32"`, `"/34"`
  correspondent aux atlas du cache (`textures/30_*.png`, `34_*.png`, …).
- `FUN_0078bccc` / `FUN_0078bf34` : dessin de cadre/d'image (respectivement
  sprite simple et tirage avec facteur d'échelle).
- `FUN_0053f500(échelle, UI, police, texte, x, y, largeur, alignement, 0x11, 0x10000)` :
  dessin de texte localisé (mécanisme documenté dans
  [71](71-panneau-p13.md), confiance élevée).
- Corps P=1 (`561ab0`) : une branche (indice `0xb`) charge les atlas `"/30"`,
  calcule un rapport de progression, dessine l'image/fond et une barre, puis
  construit l'astuce (`MessageLoadingScreenHint<N>`) et son préfixe
  (`MessageLoadingScreenHintTip`) avant de l'afficher via `53f500`.
  D'autres branches (`0x2f`, `0x5f`, `0x58`, `0x22`…) correspondent à d'autres
  variantes/écrans partagés du même bloc ; l'index réellement utilisé au
  démarrage reste à déterminer.

### 2.7 Écran de démarrage Android (fond bleu + logo)

Le premier écran de l'APK original est un écran de démarrage Android, décrit par
les ressources de l'APK (aucune capture utilisée comme source) :

- `res/layout/gi_layout_logo.xml` : `LinearLayout` plein écran, `FrameLayout`
  de fond plein écran, `ImageView` plein écran `scaleType=6` (centerCrop) avec
  `src = res/drawable/data_downloader_spash_logo.png`.
- `res/drawable/logo_background_color.xml` : dégradé linéaire, `angle=90`,
  `startColor=#ff04bffb`, `endColor=#ff038ffa` (fond bleu).
- Le fond racine `gi_gameloft_logo_background_color` est noir (`#ff000000`).

Extraction : `reborn-import --splash <apk> [cache]` écrit `cache/splash/logo.png`
et `cache/splash/background.json` (couleurs et angle lus dans le XML binaire).
Confiance élevée (ressources APK lues). **Jalon 1 validé par le propriétaire**
(le logo et le fond correspondent à l'original).

Affichage et fermeture : c'est un plugin Android, pas un panneau du moteur :
- `GL2JNILib.<init>` (constructeur Java) gonfle d'abord `R$layout.m`
  (`LinearLayout` superposé) puis appelle `GL2JNILib.ShowLogo()` (journal
  « show logo on GL2JNILib ctor »), qui passe par `LogoViewPlugin`.
- `PackageUtils.LogoViewPlugin.ShowLogo(int, int, int)` (Java) gonfle
  `gi_layout_logo` par-dessus l'activité ; le tirage par défaut est
  `R$drawable.gameloft_logo` (`gi_layout_logo` référence
  `data_downloader_spash_logo` pour l'ImageView).
- `LogoViewPlugin.CloseLogo()` est appelé par `GL2JNILib.hideloading()`
  (méthode Java) ; côté natif, `hideloading` correspond à `FUN_0074534c`
  (Ghidra `0x74534c`), appelée notamment par `FUN_005f4b2c`
  (`0x5f4b2c`) et `FUN_004a5bb0`.
- `FUN_005f4b2c` joue `m_title` si inactif puis appelle `hideloading` à
  l'issue du chargement initial ; elle traite aussi les messages de
  vérification de mise à jour (`MessageUpdateCheck`, `MessageSpacePrompt`,
  `MessageConnectionPrompt`, `MainHealth_Info`).
- `JNI_OnLoad` (Ghidra `0x45f294`) ne fait qu'initialiser la machine JNI et
  charger les classes ; aucune table `RegisterNatives` supplémentaire.

Reste à établir : l'état/stade affiché juste après la fermeture du logo
(écran de chargement interne ou village), et la durée/condition exacte de
fermeture.

### 2.8 Boucle principale native

- `GL2JNILib.NativeInit` (Ghidra `0x45f834`) → `Internal::Init` puis
  `FUN_010c41fc` (`0x10c41fc`) qui crée un thread `pthread_create` sur
  `FUN_010c4158`.
- `FUN_010c4158` appelle `NewApp(0, "")` (fabrique d'application) puis entre
  dans la boucle `FUN_010c7750` (`0x10c7750`) : machine à états
  `param_1+0x130` (états 0..3 : attente surface, rendu, arrêt) avec
  `eglSwapBuffers`, et appels de rendu via le vtable de l'application
  (`**(code**)(**(long**)(app+8) + 0x50)`).
- `NativeSurfaceChanged` (`0x45f8b4`) transmet la surface et ses dimensions au
  moteur ; `NativeOnTouch` (`0x45f930`) route les événements tactiles vers
  `FUN_00744280`.
- `NativeOnPause` / `NativeOnResume` (`0x45f888` / `0x45f85c`) passent par
  `Internal::PreGamePause/Resume` et `FUN_010c4268` / `FUN_010c42e0`.

La scène de jeu réelle (menu, chargement, village) est créée via `NewApp` et
pilotée par cette boucle ; c'est le prochain point à décoder pour établir
l'enchaînement après le logo.

### 2.9 Application `glf` et état immédiatement après le logo

- `NewApp` (`0x45bd18`) construit un `glf::Application` (taille `0x3b0`).
- `glf::Application::SecondaryInit` (`0x45bee0`) règle les dimensions via
  `PackageUtils::GetWidth/GetHeight`, appelle `PackageUtils::ShowLogo(&0)` puis
  `FUN_00743948`.
- `glf::Application::Update` (`0x45be98`) → `FUN_00744114` (`0x744114`) :
  rendu de la vue racine (`PTR_DAT_01982398`) et gestion des événements.
- `FUN_004a5bb0` (initialisation de l'état de jeu, console de debug
  `ADDHOUR`, `TOLEVEL`, etc.) met le marqueur `UI+0xd80 = 0x517` puis appelle
  `hideloading` (`FUN_0074534c`) : la fermeture du logo est donc liée à
  l'initialisation de l'état de jeu.
- `FUN_005f4b2c` (`0x5f4b2c`) traite ce marqueur `0x517` et dessine l'image
  centrale associée (table `UI+0x1cf8`), puis gère les messages de mise à jour
  (`MessageUpdateCheck`, `MessageSpacePrompt`, `MessageConnectionPrompt`).

Point à trancher : le marqueur `0x517` correspond à l'écran de chargement
interne ou directement à la première image du village ; le décodage de
`NewApp` / des vues `glf` et de `FUN_00744114` doit le confirmer.

### 2.10 Écran de chargement (panneau P=1, branche `0xb`)

Le corps `FUN_00561ab0` (`0x561ab0`, panneau P=1) dessine, quand la
condition `UI+0x11fea == 0` est vraie :

- ressource `/30` avec l'identifiant `6` : `FUN_006e1844` force l'index à `3`
  lorsque l'identifiant modulo 100 vaut 2, 5 ou 6 (`0x100`), ce qui charge
  **`30_003`** ; la largeur de la frame 0 (768) sert à calculer l'échelle
  horizontale `largeur_logique / largeur_frame` ; `FUN_0078bf34` dessine
  l'image centrée `(W/2, H/2)` avec `scaleY = 1.0` et `alpha = 0xff` ;
- l'astuce localisée : `FUN_00493a74` construit la clé
  `MessageLoadingScreenHint<N>`, `FUN_0061db0c` l'associe au préfixe
  `MessageLoadingScreenHintTip` ; le texte est positionné à
  `y = H + DAT_019860d0 * DAT_01658788 = H - 40` (`1.0 * -40.0`), centré ;
  texte : la branche `0xb` construit l'astuce (`FUN_00493a74`) puis le préfixe
  (`MessageLoadingScreenHintTip`) et les passe à `FUN_0061db0c`. L'appel final
  de `FUN_0061db0c` vise `0x646018`, un simple `ret` dans ce binaire : le tracé
  natif de l'astuce est absent de cette version. **Correction** : l'emploi de
  `FUN_005e0050(UI, 0x51b, …)` appartient à un autre panneau (cas `0x12`), pas
  à la branche de chargement. Le rendu validé (jalon 2) utilise la police
  bitmap `1_000` (slot `0x28d0`, police `0x51a`).
- une seconde image `30_003` est ensuite dessinée à la même position avec
  les modes `2`/`3`, puis le scissor est réinitialisé à l'écran entier.

Dimensions logiques : `FUN_00743f98` (`0x743f98`) fixe la hauteur de
référence à 640 et calcule `largeur = largeur_écran * 640 / hauteur_écran`
(images `0x140`, `0x400x0x300`, etc. traitées explicitement).

### 2.8 Musique

- `m_title.wav` présent dans `~/iav-cache/audio/`.
- Lecture de `m_title` sur l'état d'écran `0x22` et arrêt avec fondu 300 ms
  sur la fermeture des panneaux `0x0c`/`0x12` (notes 34, confiance élevée sur
  l'appel, moyenne sur le nom d'écran).

### 2.11 Machine à états de démarrage (`FUN_004a5568`)

`FUN_004a5568` (`0x4a5568`, ELF `0x3a5568`) lit l'écran courant
`+0xd0c`, le décale de 1 et saute par la table `0x15589cc` (11 entrées
i32, ELF) :

| Écran (`0xd0c`) | Handler (ELF / Ghidra) | Rôle décodé |
|---:|---|---|
| 1 | `3a5bb0` / `4a5bb0` | Boot : vérification OBB (`DAT_019ac294`), init des systèmes, puis `+0xd80 = 0x517` et `FUN_0074534c()` (hideloading) |
| 2 | `3a7ad4` / `4a7ad4` | Détection de langue (`GetDeviceLanguage`), `0xd74 = 0`, `0xd78 = 4` (langue supportée) ou 6, demande l'écran 3 |
| 3 | `3a8088` / `4a8088` | Chargement `SYSTEM` (chargeur `0xd74`, voir ci-dessous) ; à la fin demande l'écran `0xd78` |
| 4 | `3a8408` / `4a8408` | `FUN_0074534c()` (hideloading) puis demande l'écran 5 |
| 5 | `3a8524` / `4a8524` | Vérifications mise à jour/connexion (sous-état `0xed4`) ; hors ligne : `0xd80 = 0`, puis le cas `0xffffffff` recharge l'écran 3 avec `d78 = 7`, `d74 = 1` ; l'écran 3 demande ensuite 7 (`FUN_004bf8a0`) |
| 6 | `3a9268` / `4a9268` | Langue non détectée : ouvre le panneau 0x1b, sinon demande l'écran 4 |
| 7 | `3a9328` / `4a9328` | Village (HUD) |
| 8 | `3b1308` / `4b1308` | Chargement gameplay (`-- LOADING GAMEPLAY : `, 7 étapes), overlay Java mode 2, puis demande l'écran 7 |
| 9 | `3b1a58` / `4b1a58` | Chargement avec overlay Java mode 1 |
| 10 | `3b22a0` / `4b22a0` | Overlay Java mode 3, texte `MainMiscLoading`, ouvre le panneau 10, puis demande l'écran 7 |
| 11 | `3b30b0` / `4b30b0` | Variante (mode 3, `MainMiscLoading`) |

Chaque handler reçoit `param_2` : `0` = entrée, `1` = mise à jour, `2` = dessin,
`3` = sortie.

Le trajet automatique qui appelle `FUN_0048c6b4` (pose de `UI+0xa33/a34/a36`,
ouverture de P55) depuis l'écran 7 n'est pas prouvé : ses seuls callers sont
`FUN_0050e170`, `FUN_00525ff0` et les entrées des écrans 8/9, déclenchés par
des interactions ou des callbacks (voir [79](79-hud-habitat.md)). Inconnue
U028. Le client sélectionne explicitement cette branche de première ouverture.

- `FUN_004a5b58(ui, id)` = **demande de changement d'écran** : écrit
  `+0xd10 = id`, `+0xd14 = 1`, appelle `FUN_00745f6c()` (sauf id == 3) et
  `PackageUtils::SetKeepScreenOn(id == 7)`.
- `FUN_00495fd0` applique la transition quand `+0xd14 & 0xff` et `+0xd16`
  sont posés : `+0xd08 = +0xd0c`, `+0xd0c = +0xd10`, puis appelle
  `FUN_00746020(mode, 0, 100, titre, texte, 0)` pour les états 8/9/10/11
  (modes respectifs 2, 1, 3, 3).
- `FUN_00746020` appelle la méthode JNI
  `GL2JNILib.showLoadingScreen(int, int, int, String, String, boolean)` →
  `d.m(...)` (classes2.dex) : overlay Android `LinearLayout` avec image de fond
  par mode (0 → `R$drawable.F`, 1 → `R$drawable.A`, 2 → `R$drawable.G`,
  3 → `R$drawable.F` + `R$drawable.j`), `TextView` de texte et `ProgressBar`.
  Masquage par `d.k()` (`hideLoadingScreen`).

### 2.12 Fermeture du logo (U026 tranché)

- `FUN_005f4b2c` : si `+0xd16 != 0` (transition d'écran), alors
  - si `+0xd0c == 3` : `PackageUtils::CloseLogo()` (une seule fois, drapeau
    global `DAT_019acfe1`), puis si `+0xd70 == 1 && +0xd98 == 0` →
    `FUN_0074534c()` (hideloading) ; `+0xd16 = 0` ;
  - si `+0xd0c == 5` : `+0xd16 = 0`.
- `FUN_004a5bb0` (écran 1, boot) ferme aussi le logo par
  `FUN_0074534c()` une fois le chargement réel terminé (`+0xd80 = 0x517`).

Conclusion : **aucune durée** ; le logo est masqué quand l'écran 3 (chargement)
devient actif, c'est-à-dire à la fin du chargement effectif du boot.

### 2.13 Polices de l'interface (`UI+0x1cf8` + slot × 8)

`FUN_004bfba0(ui, id, …)` crée un objet sprite nommé `"<préfixe>_<id>"`.
L'initialisation des polices (bloc ELF `0x3c06a0`) garnit les slots :

| Slot | Police | Atlas |
|---|---|---|
| `0x28d0` | `0x51a` | `1_000` (id 0) |
| `0x28d8` | `0x51b` | `1_001` (id 1) — autre panneau (cas `0x12`) |
| `0x28e0` | `0x51c` | `1_002` (id 2) |
| `0x28e8` | `0x51d` | `1_003` (id 3) |
| `0x28f0` | `0x51e` | `1_004`…`1_007` selon plateforme (id `w26`) |
| `0x28f8` | `0x51f` | id `w25` |
| `0x2900` | `0x520` | `1_006` si `w20`, sinon `1_000` |

Table de langue `0x155b810` (langues 5..15) : `0x51b` ou `0x520` ; défaut
`0x520`. Les pages `MainLoadingN` (police `0x520`) utilisent donc `1_000` en
français (langue 1, branche par défaut).

## 3. Points à établir

- Identifier le gestionnaire de séquence qui appelle `FUN_0061c87c` (pages
  `MainLoading1..4`) et l'ordre exact affichage chargement → récit → suite.
- Confirmer l'absence (probable) d'écran titre : aucune chaîne de titre n'est
  référencée par le code UI ; l'ancien écran titre du client était inventé.
- Décompiler les corps `561ab0` (P=1, chargement/astuce) et `563304` (P=62,
  `MainMiscLoading`) : premier passage effectué, structure de dessin
  (textes, sprite, appels `0x53f500`/`0x54313c`) à détailler.
- Identifier le ou les panneaux/stades réellement affichés au lancement.
- Trouver l'appelant initial (boucle principale / entrée native) et l'ordre
  exact des étapes jusqu'à l'écran titre.
- Identifier les ressources visuelles (textures/atlas) référencées par ces
  corps et les clés `.LANG` utilisées.
- Conditions et durée d'affichage de `MainMiscTapToCont`, transitions.
- Confirmer l'état `0x22` (écran titre) et son déclencheur.

Ces points restent ouverts tant qu'ils ne sont pas prouvés par le code de
l'APK ; une capture de l'original ne sert qu'à confirmer le rendu final, pas à
établir le comportement. Voir [`UNKNOWNS.md`](../UNKNOWNS.md) (U014, U015).

Journal des découvertes et impasses : [`77-journal-decouvertes.md`](77-journal-decouvertes.md).

### 2.15 Choix de l'astuce de chargement

- `FUN_004a5bb0` (cas 0, démarrage) lit `FUN_0067cd78(FUN_00643000(), 0x34f)` :
  la table `21_000` (clé 847) vaut **23.0** dans le cache livré.
- `FUN_0072ac9c((int)23.0)` initialise un MT19937 (graine `time(NULL)`,
  init `69069 * état`, torsion `0x9908b0df`, masques standards) et retourne
  `valeur % 23` (0..22) ; le résultat est stocké dans `UI+0x11ec4`.
- `FUN_00493a74(ui, dst, index)` construit `"MessageLoadingScreenHint"` +
  `(index + 1)` (`FUN_00657b20` formate l'entier) puis résout le texte ; le
  préfixe est `MessageLoadingScreenHintTip` (section 555).
- `FUN_0061db0c` transmet le préfixe et le texte séparément à
  `FUN_00746018` (pont `showLoadingScreen` côté Java) ; `FUN_00746020` fait
  de même avec `FUN_0045e224` (méthode 0x538 = nouvelle chaîne JNI).
- `loading.rs` porte ce MT19937, lit la clé 847 de `21_000` et choisit
  `MessageLoadingScreenHint<index+1>`. La police exacte de la ligne d'astuce
  dans la couche Java reste à confirmer (U024).

### 2.14 Pages de récit `MainLoadingN` : dessin et couleur

- Bloc `0x49b484` (atteint depuis `0x480ca8` dans `arm_561ab0`), chargé de
  dessiner le texte de la page de récit :
  - `FUN_0053f910(ui, 0x520, 2)` règle la couleur de la police `0x520`
    (variante 2).
  - `FUN_0061ca5c(ui, &objet, progression)` choisit la page parmi les frames
    visibles (`bit 0x20` de l'objet) : `pas = 100 / pages`,
    `page = progression / pas` ; en village (`+0xd0c == 7`) la page vaut 0.
  - `FUN_0061c87c(out, ...)` construit la clé `MainLoading<page>`.
  - `FUN_0053f500(1.0, ui, police, texte, x, y, largeur, 3, 10000, 0xff, 0)`
    trace le texte centré (alignement 3), sans ombre.
- En français (`UI+0x11e84` hors `5..15`, branche par défaut de `53f910`
  cas 2) : `R = 0`, `G = DAT_01658728 = 0.208`, `B = DAT_01658724 = 0.325`
  (soit RGB 0/53/83, bleu sarcelle foncé), appliqué par
  `FUN_0078e550(R, V, B, police)`.
- `loading.rs` applique cette teinte (`STORY_COLOR`) aux pages de récit ;
  l'astuce reste blanche (aucune couleur n'est posée dans la branche `0xb`
  de P=1).


### 29 décembre — [contrôle de pose](85-effets.md)

Le diagnostic market passe par les contrôles de fonds et la coche à
l'origine proposée. La durée de chaque effet est lue dans 46_000.
Rendu des effets et étape Animal à compléter. Le parcours normal reste au cas 2.
