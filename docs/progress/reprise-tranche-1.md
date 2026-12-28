# Reprise immédiate — tranche 1 « Démarrage »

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
- **Langue d'affichage : français** (`22.pak_001.bin` pour l'instant, U025).
- Ne pas s'arrêter sans question réelle ou jalon testable. Avant de rendre la
  main : tests, commit ciblé, `git push origin main`, commande de test.
- Consigner aussi les impasses et corrections dans `research/77-journal-decouvertes.md`.
- Mettre à jour `research/76-demarrage.md`, `UNKNOWNS.md`,
  `docs/progress/tranche-1-demarrage.md` et `PROGRESS.md` à chaque étape.
- Les fichiers partagés (`Cargo.toml` racine, `main.rs`, `PROGRESS.md`,
  `AGENTS.md`) sont réservés à l'intégrateur ; en solo, on travaille sur `main`
  après avoir vérifié `git status --short`.

## 2. État courant

- Branche : `main`, synchronisée avec `origin/main`.
- Dernier commit de référence : voir `git log --oneline -5` (la présente fiche
  et le passage automatique logo → chargement sont dans le commit le plus
  récent).
- Jalon 1 validé : écran de démarrage bleu + logo Gameloft (`9bc3e2a`).
- Jalon 2 en cours : écran de chargement `30_003` + astuce `.LANG`.
  Le passage logo → chargement est **automatique** : le logo reste affiché
  pendant le préchargement puis s'efface dès que l'écran suivant est prêt
  (aucune durée arbitraire ; la condition réelle de `CloseLogo` reste U026).
  Le propriétaire a confirmé que l'écran ressemble à l'original et a demandé
  d'enchaîner jusqu'à la fin des écrans de chargement.
- `crates/reborn-app/src/loading.rs` : `LoadingScreen` charge
  `textures/30_003.png`, `fonts/1_000.png`, `fonts/glyph-map.json`, le français
  `lang/22.pak_001.bin`, affiche « Astuce : » + `MessageLoadingScreenHint1`.
- Tests : `cargo test -p reborn-app` (10 tests) et `./dev check` passent.

## 3. Commande de test propriétaire

```bash
./dev run ~/iav-cache
```

Attendu : écran bleu + logo le temps du préchargement, puis écran de
chargement (fond enneigé `30_003` + ligne d'astuce française). `Échap` quitte.

## 4. Environnement de décodage (déjà prêt)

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

1. **Trancher la condition réelle de fermeture du logo** (U026) : identifier
   comment `FUN_005f4b2c` passe `param_1+0xd0c` à `3` puis appelle
   `PackageUtils::CloseLogo()` (champs `0xd0c`, `0xd70`, `0xd98`), et relier
   le passage à l'état de chargement plutôt qu'à un délai.
2. **Enchaînement des écrans de chargement** :
   - identifier dans quel ordre apparaissent le panneau P=1 (astuce), le
     panneau P=62 (`MainMiscLoading`) et les pages `MainLoading1..4` ;
   - décoder le déclencheur de fin de chargement (état `0x517`, `0xd0c == 3`,
     `FUN_0074534c`) et ce qui s'affiche ensuite (village ou pages narratives).
3. **Pages narratives `MainLoading1..4`** : décoder le bloc `0x59b480`
   (fond/asset utilisé, position du texte, police `0x520`, passage de page) ;
   les pages sont dans `22.pak_001.bin` (clés 1..4) et les illustrations
   candidates dans `30_001`/`30_003`/`30_008`/`30_009` du cache.
4. **Reproduction des écrans restants** dans `reborn-app` (assets du cache
   local, textes français), avec tests unitaires sans dépendance au cache.
5. Mettre à jour `research/76-demarrage.md`, `UNKNOWNS.md`, cette fiche,
   `docs/progress/tranche-1-demarrage.md` puis annoncer le jalon testable avec
   `./dev run ~/iav-cache`.

## 7. Inconnues ouvertes liées au démarrage

- `U014` : séquence complète de lancement, écran(s) de chargement, écran titre.
- `U015` : transitions (durées, glissements, sons).
- `U024` : choix de l'astuce affichée et police exacte de l'astuce.
- `U025` : sélection de langue au lancement.
- `U026` : durée exacte d'affichage du logo avant l'écran de chargement.

## 8. Vérifications avant de rendre la main

```bash
bash tools/check.sh        # ou ./dev check
cargo test -p reborn-app
git status --short
```

Ne jamais déclarer un écran terminé sans l'avoir fait tourner ou testé.
