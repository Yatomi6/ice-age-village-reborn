# Reprise immédiate — tranche 1 « Démarrage »

## Essai du passage P55 → village → consigne Habitat

Avec un cache complet produit par `./dev prepare`, en paysage 1280 × 720,
lancer `REBORN_HUD_PREVIEW=start REBORN_P55_LANG=1 ./dev run <cache>`.
Avancer six fois avec la flèche. Vérifier la neige et les placements,
l'attente, le zoom puis la bulle et la flèche du menu. Langue 0 pour
l'anglais. `REBORN_HUD_PREVIEW=1` isole la consigne.

[Sources et limites](../../research/79-hud-habitat.md). Le parcours de
contrôle sélectionne explicitement la branche de première ouverture.
Le lancement normal reste à P55. Essai propriétaire en attente.

**Tranche 1 — [dialogue P55](../../research/78-dialogue-p55.md)**. Le chemin de première ouverture chargé par le client est P55, avec la langue `FUN_004b71c0`, le facteur de portrait décodé et les six répliques sourcées. L'ancienne capture comparait le panneau de chargement P=1 (récit + astuce) au dialogue P55 de l'original : ce ne sont pas le même état. Pour contrôler le P55 actuel, lancer `./dev run <cache>` sur une fenêtre paysage 16:9. U027 reste ouvert pour la cible tactile, le placement précis du texte, la condition de sauvegarde et l'état après le callback final.


**Mise à jour 29/12 — U024** : le choix de l'astuce est décodé et implémenté (`21_000` clé 847 = 23, MT19937 `FUN_0072ac9c` à graine `time(NULL)`, clé `MessageLoadingScreenHint<index+1>`). La police exacte de la ligne d'astuce côté Java reste à confirmer.

> Fichier de passation. Si la session précédente s'est interrompue, lire ce
> fichier en entier avant toute action. Dernière mise à jour : 29 décembre 2026.

## 1. Mission et règles absolues

- Projet : **Ice Age Village: Reborn**, réimplémentation 1:1 en Rust,
  reconstruction **uniquement** à partir de l'APK original (`libiceage.so`,
  tables `21_0xx`, `.LANG`, assets du cache local).
- **Rien d'inventé** : tout texte, asset, position, couleur, durée doit avoir
  une source (adresse Ghidra, table, clé `.LANG`, asset APK). Sans source :
  entrée dans `UNKNOWNS.md`, pas de valeur par défaut ni de repli.
- **Pas d'assets propriétaires dans Git** (dépôt public). Cache local
  `~/iav-cache` en lecture seule.
- **Langue d'affichage : locale système** via `FUN_004b71c0`; l'essai avec
  l'original anglais peut forcer `REBORN_P55_LANG=0`.
- Ne pas s'arrêter sans question réelle ou jalon testable. Avant de rendre la
  main : vérifications, commit local ciblé et commande de test. Ne pas pousser
  sans accord explicite du propriétaire.
- Consigner aussi les impasses et corrections dans `research/77-journal-decouvertes.md`.
- Mettre à jour `research/76-demarrage.md`, `UNKNOWNS.md`,
  `docs/progress/tranche-1-demarrage.md` et `PROGRESS.md` à chaque étape.
- Les fichiers partagés (`Cargo.toml` racine, `main.rs`, `PROGRESS.md`,
  `AGENTS.md`) sont réservés à l'intégrateur ; en solo, on travaille sur `main`
  après avoir vérifié `git status --short`.

## 2. État courant

- Le propriétaire a validé le logo. La fermeture est liée au chargement
  effectif (U026 résolu, recherche 76 §2.12).
- Pour le chemin de première ouverture, le client affiche P55 et sa file de
  six répliques. Le contrôle visuel joint à la conversation montre l'ancien
  rendu P=1 à gauche et P55 à droite ; il ne valide donc ni le placement ni
  la qualité du rendu P55 courant.
- Le callback final `FUN_004c888c` nettoie les états de panneaux puis appelle
  `FUN_004e6714`, qui ne fait que mettre à jour les badges des nouvelles. Il
  ne prouve pas l'entrée dans le village. La transition native reste à relier.
- Le choix de police de l'astuce P=1 n'est pas une preuve pour le texte P55.
  Voir les [commandes de contrôle et de recherche](tranche-1-loupe.md).

## 3. Commande de test propriétaire

Le cache historique ~/iav-cache manque de panneaux et de blobs.
Suivre le [guide de préparation](../import.md) pour créer un cache privé
avec `./dev prepare <apk> <cache>`, puis lancer `REBORN_P55_LANG=0 ./dev run <cache>`.

Après le logo, cliquer six fois sur la flèche en suivant ses déplacements.
Le sixième clic doit signaler une seule fin de file dans le terminal.
Le rendu conserve la dernière image (U027). Échap quitte.

## 4. Environnement de décodage (déjà prêt)

Consulter le [guide de lecture des exports](tranche-1-sonde.md) avant de
relancer Ghidra. Pour retrouver les écritures directes et celles qui passent
par un paramètre, utiliser `python3 tools/champs.py /tmp/reborn-t1 0xd10 --ecritures --origines 2`.
Pour isoler les valeurs transmises au deuxième argument, utiliser
`python3 tools/appels.py /tmp/reborn-t1 0x4a5b58 --arg 2`.
Pour situer une constante dans les branches imbriquées, utiliser
[Loupe](tranche-1-loupe.md) avec `python3 tools/loupe.py /tmp/reborn-t1/p1-p62.txt --find 0x51b`.
Vérifier ensuite les branches citées dans les fichiers locaux.

- Binaire : `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
  (SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`).
  Adresse Ghidra = vaddr ELF + `0x100000` (ex. `NewApp` ELF `0x35bd18` →
  Ghidra `0x45bd18`).
- Projet Ghidra privé : `/tmp/reborn-t1/proj/projet iav` (copie de
  `~/tmp/ghidra_proj_e7`). S'il a disparu :
  `cp -r ~/tmp/ghidra_proj_e7 /tmp/reborn-t1/proj`.
- Outil :
  `/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless`
- Scripts maison : `tools/ghidra/` (`DecompAt.java`, `DecompXrefs.java`,
  `FindStr.java`, `ListFns.java`, `At.java`, `Asm.java`, `UiSlice.java`,
  `UiArmFlow.java`, `Sym.java`, `MemStr.java`, `MemVal.java`).
- Exemple de décompilation :
  ```bash
  /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
    /tmp/reborn-t1/proj iav -process -noanalysis -readOnly \
    -scriptPath "$PWD/tools/ghidra" -postScript DecompAt.java 0x5f4b2c
  ```
- Journaux de décodage déjà produits : `/tmp/reborn-t1/*.log` et
  `*.txt` (`startupend.log`, `p1-p62.txt`, `asm-intro*.txt`,
  `drawhelpers.log`, `hintfunc.log`, `memstr.log`, `memval.log`).
  **Les réutiliser avant de relancer Ghidra.**

## 5. Ce qui est déjà décodé (démarrage)

- `GL2JNILib_init` (`0x7444a4`) → `FUN_007433b4` ; ponts JNI LogoViewPlugin.
- `GL2JNILib.ShowLogo` → `LogoViewPlugin.ShowLogo` ;
  `GL2JNILib.hideloading` → `FUN_0074534c`.
- `FUN_005e4b2c` (en réalité `FUN_005f4b2c`) : état de démarrage, musique
  `m_title`, traitement `MessageUpdateCheck`/`MessageSpacePrompt`/
  `MessageConnectionPrompt`/`MainHealth_Info` ; ferme le logo via
  `PackageUtils::CloseLogo()` quand `param_1+0xd0c == 3`, puis appelle
  `FUN_0074534c` si `param_1+0xd70 == 1 && param_1+0xd98 == 0`.
- Boucle principale `FUN_010c7750` ; `NewApp` (`0x45bd18`) →
  `glf::Application` ; `Application::SecondaryInit` (`0x45bee0`) appelle
  `PackageUtils::ShowLogo`.
- `FUN_004a5bb0` initialise l'état de jeu, pose `+0xd80 = 0x517`, appelle
  `FUN_0074534c`.
- Panneau de chargement P=1 (branche `0xb` de `arm_561ab0`) :
  - charge `/30` id 6 → `30_003` (frame 0 : 768×577), échelle X =
    `largeur_logique / 768` (`FUN_00743f98` : hauteur de référence 640,
    largeur = largeur_écran × 640 / hauteur_écran), échelle Y = 1.0, centré ;
  - construit l'astuce (`FUN_00493a74`) : `MessageLoadingScreenHintTip` +
    `MessageLoadingScreenHint<N>` ; position centrée à `y = H - 40`
    (`DAT_019860d0 = 1.0`, `DAT_01658788 = -40.0`) ;
  - redessine ensuite `30_003` avec les modes 2/3 puis réinitialise le scissor.
- Panneau P=62 (`0x563304`) : affiche `MainMiscLoading` (« Chargement... »)
  centré, police `UI+0x1cf8+0x28d0`, via `FUN_0053f500`.
- Pages narratives `MainLoading1..4` : constructeur `FUN_0061c87c`
  (`0x61c87c`) appelé depuis le bloc `0x59b4c8` (grosse fonction d'interface
  `arm_561ab0`, font `0x520`, helper `0x61ca5c` pour le numéro de page).
  Textes FR présents dans `22.pak_001.bin`.
- Aides de dessin : `FUN_006e1844`/`FUN_006e1f58` (chargement ressource),
  `FUN_0078bccc`/`FUN_0078bf34`/`FUN_0078bf88` (sprite), `FUN_0053f500`
  (texte localisé), `FUN_005e07c8` (remap d'ids), `FUN_0066637c` (préfixes
  de noms de ressources).

## 6. Prochaines étapes, dans l'ordre

1. Comparer P55 au bon état original sur une fenêtre paysage 16:9 : fond,
   portrait, texte et flèche (U027).
2. Décoder la cible native de la flèche et l'état de sauvegarde qui choisit
   cette file (U027).
3. Suivre la branche 008219d4 de l’écran 7 et la valeur de Breeding1
   dans 006c9aa4. La fermeture via 006f3fdc et 004cc024 est établie.
   Déterminer le rendu du monde derrière P55 et les panneaux encore ouverts.
4. Continuer la séquence de démarrage (U014/U015), notamment le chargement
   P=1 lorsqu'il est effectivement atteint.

## 7. Inconnues ouvertes liées au démarrage

- `U014` : séquence complète de lancement, écran(s) de chargement, écran titre.
- `U015` : transitions (durées, glissements, sons).
- `U024` : choix de l'astuce affichée et police exacte de l'astuce.
- `U025` : sélection de langue au lancement.

## 8. Vérifications avant de rendre la main

```bash
bash tools/check.sh        # ou ./dev check
cargo test -p reborn-app
git status --short
```

Ne jamais déclarer un écran terminé sans l'avoir fait tourner ou testé.
