# Consigne · lot `b4-fond-image` — l'image de fond derrière la boutique

Worktree `agent/b4-fond-image`. Tranche 1 ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-b4-fond-boutique.md` et `research/133-b4-fond-boutique.md`
(le lot précédent), puis `research/92-boutique.md` et
`docs/evidence/B4-fond-boutique.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « On voit toujours le village en fond, ça ne va pas : **il manque l'image de
> fond**. »

## Ce que le lot précédent a établi (et où il s'est arrêté)

- La **fiche 0** de `19_019` (racine, `parent = -1`) porte le sprite **102** =
  **`26_002` frame 4**, bornes `(-480, -320, 962, 640)`, ancrée en `(469, 320)`
  — **un fond plein écran**. Mais son mot **`+0x14` (visible) vaut 0** :
  `0055e500` n'appelle `0054313c` que si `fiche[+0x14] != 0`, et **aucun
  écrivain de `+0x14` n'a été trouvé** pour cette fiche.
- À l'ouverture de P19, `00552ddc(UI, 1)` pose le drapeau `UI+0x1204f` et
  `DAT_019ac320 = 0.7` (le monde est dessiné à 70 %).
- Aucun voile plein écran pour `0x13` (`005f68d0` n'en pose que pour `0x1e`,
  `0x2c`, `0x39`).

Le lot a donc implémenté « le monde à 0,7 » — insuffisant : **le propriétaire
voit toujours le village et attend l'image**.

## Ce qu'il faut trouver

1. **Qui rend la fiche 0 visible** (`+0x14`) dans l'original ? Cherche
   **tous** les écrivains de ce mot pour la fiche 0 de P19 : peut-être
   dépend-il d'un état (premier affichage, configuration, niveau) ou d'un autre
   panneau.
2. **Ou une autre image** : un fond plein écran peut aussi venir d'un autre
   sprite (`26_002` autres frames, `30_001`, `24_004`, …) ou d'un autre chemin
   de dessin (`005f68d0`, `0054313c`, `0055e500`). Compare avec ce que la note
   dit de P13 (`research/71-panneau-p13.md` §2) : même constat y est fait.
3. **L'ordre relatif** : si l'image est dessinée, passe-t-elle *avant* le monde
   (donc le remplace) ou *après* (donc par-dessus) ? `005f68d0` parcourt la pile
   `UI+0x238…+0x240` (P0 puis P19) après le monde `0052adb0`.
4. Vérifie si le **monde à 0,7** est bien ce que l'original fait à ce moment
   (le lot l'a déduit de `DAT_019ac320 = 0.7`) ou si ce 0,7 sert autre chose.

## Outils

```bash
python3 tools/cases.py --addr 0x55e500 --show --lines 90
python3 tools/cases.py --addr 0x54313c --show
python3 tools/cases.py --addr 0x5f68d0 --show --lines 90
python3 tools/resumes.py --query fond
python3 tools/correspondance.py --lookup 0x55e500
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

Le groupe `19_019` est dans `~/iav-cache/blobs/19_019.bin` ; `26_002` dans
`~/iav-cache/textures/26_002.png` (+ méta).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-app/src/loading/market.rs`,
`research/140-b4-fond-image.md`, `docs/progress/relais-b4-fond-image.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `walkers.rs`, `birds.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
boutique ouverte.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**L'image doit apparaître derrière P19 cette fois.** Ne peins rien sans source :
si la preuve manque, dis précisément quelle fonction ou quel champ reste, et
propose `UNKNOWNS`. Note `research/140-b4-fond-image.md`, fichier de
progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
