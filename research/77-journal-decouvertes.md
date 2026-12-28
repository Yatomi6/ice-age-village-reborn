# 77 — Journal des découvertes et des impasses (démarrage)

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
