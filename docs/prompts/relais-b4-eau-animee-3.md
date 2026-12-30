# Consigne · lot `b4-eau-animee-3` — le fond de la boutique (reprise)

Worktree `agent/b4-eau-animee-3`, créé sur `main` = `49ee7e6`. Tranche 1
ouverte. **Un seul point : le fond de la boutique P19.**

Travaille en français. Lis `AGENTS.md` (règles absolues), puis `research/164-b4-eau-animee.md`
(ce qui est déjà établi et livré) et `docs/progress/relais-b4-eau-animee.md`.
**Ne relis pas** 152 / 147 / 140 / 133 en entier : ils sont résumés par 164.

## Avertissement — le lot précédent a brûlé sa fenêtre de contexte

`b4-eau-animee-2` n'a **rien commité** (worktree rendu propre, zéro diff).
Même sujet, même consigne. Travaille donc comme suit, sans exception :

1. **Écris tôt** dans `research/165-b4-eau-animee-3.md` ; commit après chaque
   étape (au moins trois commits : constat, mesure, correctif).
2. Ne décompile **jamais** une fonction de plus de 300 lignes : lit son
   en-tête et les lignes utiles (`--lines`), ou désassemble par tranches avec
   `llvm-objdump --start-address/--stop-address`.
3. Pas de relecture : un fichier lu une fois est résumé dans ta note, pas relu.

## Le retour du propriétaire (essai du 30 décembre, après `22b3d8e`)

> « fais b4 eau animée, ce n'est toujours pas bon pour le visuel »

L'animation tourne (anim 2 de `/58` entrée 6, 16 images de 99 ms, boucle de
1 584 ms, `SHOP_BACKDROP_ANIM/FRAME/UNIT_MS`). Le litige est **la composition
du fond** : ce qui est peint, où, à quelle échelle, en combien de tuiles, et ce
qui reste de ciel.

## État exact du code (`crates/reborn-app/src/loading/village.rs`, `Stage::Market`)

| Élément | Valeur | Provenance |
|---|---|---|
| `SHOP_BACKDROP_SPRITE` | `606` | `006e17c8("/58", 6)` |
| `SHOP_BACKDROP_TILE` | `[168, 42]` | `0078b830` / `0078b868` sur `0x20` |
| `SHOP_BACKDROP_METRIC` | `2.` | `+0x254` de la feuille (`006e21f8` → `00795324`) |
| `scale` de dessin | `zoom * sheet.factor` | `008565e4` puis `0078bf88` |
| pas du pavage | `[168, 42] × zoom × 2` = `235,2 × 58,8` à `zoom = 0,7` | idem |
| `SHOP_CENTER` | `[-159, -370]` | `00552ddc(UI, 1)` |
| coins du pavage | `GRID.project([[-48, 18], [105, 18]])` + 3 cases | `shop_backdrop_corners` |
| ciel | `clear_background(SKY)` = RVB (41, 173, 255) | `0052adb0` / `0073f208` |

Conséquence mesurable : P19 occupe **924 × 555 à (14, 57)** sur un canevas
960 × 600 → l'eau n'est visible que dans **14 px** de marge gauche/droite et
dans la bande du bas. **C'est le premier chiffre à confronter à l'original.**

## Étapes, dans cet ordre

### 1. Trouver une capture de la boutique dans l'original

`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (28 PNG, **hors
dépôt**, jamais copiés ni cités comme fichiers versionnés). Repère par script
celles où P19 est ouvert (cadre et rangée de cartes), donne leurs noms dans ta
note. **Si aucune ne montre P19, dis-le et passe à l'étape 3** — ne fabrique
aucune mesure.

### 2. Mesurer, si une capture existe

Par masques de couleur (méthode de `research/163` §5.1), ramené au canevas
960 × 600, avec la précision :

- part de l'écran occupée par le panneau P19 (attendu : 924 × 555 à (14, 57) si
  notre géométrie est juste) ;
- hauteur de la bande de ciel **si** elle existe, et sa teinte ;
- où l'eau est visible : marge gauche/droite, bande du bas, ou **derrière** le
  panneau ;
- **période du motif** d'eau en pixels (largeur entre deux crêtes) à comparer à
  235,2 (= pas du pavage) — c'est le test direct de l'échelle.

### 3. Relire, dans le binaire, ce qui n'a pas été tranché

- **`0052adb0` en entier** (bras boutique) : la boucle de pavage — point de
  départ, nombre de tuiles en x et en y, pas réel, condition d'arrêt — et
  **ce qui est peint avant/après** l'eau (autre image ? la scène du village
  est-elle dessinée puis recouverte ?).
- **`0052b70c`** : `DAT_019ac320 × UI+0x11e50` — d'où vient `0,7` ? Vérifie
  que ce n'est pas l'échelle **du panneau** (P19) appliquée par erreur au fond.
- **`SHOP_BACKDROP_METRIC = 2.`** : tranche la contradiction signalée au lot
  précédent — `+0x254` vaut **1,0** pour `/24` (`007933ac`), seules
  `/30`, `/36`, `/28` et `/46`…`/68` l'écrasent. Si `/58` n'est pas dans ces
  listes, le facteur est **1,0** et non 2,0 : l'eau serait alors deux fois
  plus fine **et le pas deux fois plus serré** (117,6 × 29,4 au lieu de
  235,2 × 58,8). C'est un changement d'image entier en une seule ligne.
- Les **huit animations** de `/58` entrée 6 (164 §1) : seule l'anim 2 est
  jouée par le lecteur `UI+0x1d80` (créé dans `004c8b64`). Vérifie qu'aucune
  autre anim (0, 1, 3, 4–7, offsets `(−56, −38)` et `(152, −108)`) n'est
  tirée ailleurs pour le fond.

### 4. Corriger la géométrie, et seulement elle

Dans `crates/reborn-app/src/loading/village.rs`, avec des tests déterministes
sur les valeurs retenues (pas, échelle, point de départ, nombre de tuiles,
bande de ciel). Une constante qui ne vient pas de la source reste inchangée.

### 5. Contrôles

- la boutique reste couverte : eau animée, ciel, P19 par-dessus, aucun
  villageois ;
- P55, village, marché, P6 inchangés ;
- `cargo test --locked -p reborn-app loading::village` pendant le travail,
  **`./dev check` seulement à la fin**.

## Règles de la maison

On n'invente rien : chaque constante garde sa provenance (adresse Ghidra du
dump, table, asset, ou mesure étiquetée « mesure, précision ± n px »). Si un
paramètre ne peut pas être établi : pas de valeur par défaut, entrée `UNKNOWNS`
listée dans ton relais (l'intégrateur l'ajoute).

## Outils

```bash
python3 tools/cases.py --addr 0x52adb0 --show --lines 200
python3 tools/cases.py --addr 0x52b70c --show --lines 120
python3 tools/cases.py --addr 0x6e21f8 --show --lines 80
python3 tools/cases.py --addr 0x795324 --show --lines 60
python3 tools/resumes.py --query boutique
/usr/bin/llvm-objdump -d --start-address=0x52b70c --stop-address=0x52b900 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so
```

(Adresse Ghidra = vaddr ELF + `0x100000`.) Dump : `~/tmp/reborn-exports/all.txt`.
Ghidra seulement s'il ne répond pas — `-noanalysis` obligatoire, `-readOnly`
sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/165-b4-eau-animee-3.md` (166 et 167 sont réservés
  aux lots `pastille-position-6` et `levelup-etoiles-3`) ;
- `docs/progress/relais-b4-eau-animee-3.md`.

**Interdits** : `crates/reborn-app/src/loading.rs`, les autres fichiers de
`crates/reborn-app/src/loading/*.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock`, `AGENTS.md`, `PROGRESS.md`,
`UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`.

## Livrables

Note `research/165-b4-eau-animee-3.md` (constat, mesure, correction chiffrée,
reste ouvert) + `docs/progress/relais-b4-eau-animee-3.md` (réponse courte,
obtenu / attendu en pixels) + correctif et tests. Commits par responsabilité.
**Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement recopiée en clair avec ce que le propriétaire doit
voir du fond de la boutique.
