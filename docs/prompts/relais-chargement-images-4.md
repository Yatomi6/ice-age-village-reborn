# Consigne · lot `chargement-images-4` — rendre le logo Gameloft et faire voir les studios

Worktree `agent/chargement-images-4`, créé sur `main` = `b628900`. Tranche 1
(démarrage) ouverte. **Un seul point : la séquence de démarrage.**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-chargement-images-3.md`,
`research/162-chargement-images-3.md`, puis `docs/import.md` (l. 22) et
`research/76-demarrage.md`.

**Aucune vérification visuelle** : pas de capture, pas de comparaison d'images.
Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre, après `148e323` / `15c83ea`)

> « ça a modifié le logo Gameloft initial sans raison ; j'ai vu la page avec le
> chargement mais pas celle avec skydive, peut-être que ça va trop vite. »

Deux faits à traiter, dans cet ordre.

## Fait 1 — le logo Gameloft a été remplacé par le mauvais asset

`crates/reborn-import/src/main.rs`, `extract_splash` (~l. 586) extrait
`res/drawable/data_downloader_spash_logo.png` vers `splash/logo.png`, et le
client l'affiche **sur blanc**, recadré sur la boîte `(216, 220, 568, 188)` à
50 % de la hauteur (`crates/reborn-app/src/loading/ecran_demarrage.rs`,
`draw_logos`).

Or l'APK possède **deux** logos distincts :

| Drawable | Taille | Ce que c'est |
|---|---|---|
| `res/drawable/gameloft_logo.png` | 295 093 o | le **logo Gameloft** (écran initial) |
| `res/drawable/data_downloader_spash_logo.png` | 60 700 o | le logo du **downloader** (studios) |

et `res/layout/gi_layout_logo.xml` + `res/drawable/logo_background_color.xml`
(le dégradé bleu) sont les ressources de l'écran Gameloft — c'est ce que faisait
le client **avant** `15c83ea` : dégradé lu depuis `splash/background.json`,
logo en `centerCrop` (scaleType 6), et `docs/import.md` l. 22 documente
« fond bleu + logo Gameloft ».

À faire :

1. **Établir dans l'APK** (pas à l'œil) : quel drawable `gi_layout_logo.xml`
   référence (lire le layout, `unzip -p … res/layout/gi_layout_logo.xml`,
   c'est de l'AXML binaire : un parseur en `tools/` ou une lecture d'octets
   suffit), son `scaleType`, et la couleur/dégradé de `logo_background_color.xml`.
   Vérifie aussi que `data_downloader_spash_logo.png` n'appartient pas à ce
   layout (il vient du downloader).
2. **Extraire `gameloft_logo.png`** dans le cache (`splash/gameloft_logo.png`
   ou équivalent) depuis `reborn-import --splash`, **sans casser** l'extraction
   existante (les 9 fichiers de `LOADING_ASSETS` restent identiques octet pour
   octet). Garder `data_downloader_spash_logo.png` pour l'écran studios.
3. **Rétablir l'écran Gameloft** tel qu'il était avant `15c83ea` : dégradé de
   `splash/background.json` + logo en `centerCrop` (le code supprimé par
   `15c83ea` est encore dans `git show 15c83ea -- crates/reborn-app/src/main.rs`,
   relis-le avant d'écrire). Aucune valeur choisie par le client.
4. Relance l'extraction sur le cache privé du propriétaire
   (`/var/tmp/reborn-p55.qVWSpREh`) et prouve la présence du nouveau fichier.

## Fait 2 — l'écran studios (« skydive ») n'est pas visible

Le propriétaire a vu **la page de chargement** (Sid + barre) mais **pas** celle
des studios. Le code actuel enchaîne `Phase::Logos` (1 000 ms,
`LOGO_MIN_VISIBLE_MS`) → `Phase::Loading` (200 ms : `PROGRESS_RATE_PER_MS = 1`,
plafond 200 → `PROGRESS_ACCUMULATION_MAX`) → `P55`. Trois choses à vérifier :

1. **L'ordre n'est pas démontré.** Établis-le quand c'est possible dans le
   binaire (`00561ab0` est absent du dump ; `UI+0x11f18` est le taux
   d'accumulation). Si l'ordre n'est pas sourçable, il reste
   `UNKNOWNS U028` — mais **l'ordre à retenir est celui observé par le
   propriétaire** : Gameloft (dégradé) → studios (blanc) → chargement → P55.
   Écris-le comme observation, pas comme preuve.
2. **La durée.** Le propriétaire dit « peut-être que ça va trop vite » : la
   phase studios dure 1 s et la phase de chargement 200 ms — l'inverse de la
   sensation. Cherche les durées natives (Kotlin/Java : `classes2.dex` contient
   `showLoadingScreen`, `slideshow` ; cherche un `postDelayed` / `Handler` avec
   le délai du splash). **Si aucune durée native n'est établie** : chaque écran
   doit rester lisible (≥ 1 s), la valeur retenue est écrite en clair avec sa
   provenance « choix de lisibilité, durée native inconnue » et versée à `U026`.
   Ne baisse pas le minimum de lisibilité sous celui d'aujourd'hui.
3. **Le contenu de l'écran studios.** Ne pas recadrer à l'aveugle : la boîte
   `(216, 220, 568, 188)` du code actuel est une observation. Soit tu
   l'expliques par une source (asset + layout), soit tu affiches l'image entière
   et tu notes l'écart. Le résultat attendu : logos sur blanc, centrés, sans
   texte ni bouton, lisibles au moins 1 s.

## Ordre et durées à livrer

Séquence attendue au final, chaque étape testée de façon déterministe
(`Sequence`) :

| Phase | Contenu | Durée minimale |
|---|---|---|
| 1 | Gameloft : dégradé bleu + logo `gameloft_logo.png` `centerCrop` | ≥ 1 s |
| 2 | studios : `data_downloader_spash_logo.png` sur blanc | ≥ 1 s |
| 3 | chargement : `loading_bg.png` + bande + barre de progression | jusqu'à 100 % |
| 4 | P55 | — |

## Fichiers que tu peux écrire

- `crates/reborn-import/src/main.rs` ;
- `crates/reborn-app/src/main.rs` ;
- `crates/reborn-app/src/loading/ecran_demarrage.rs` ;
- un **nouveau** `research/168-chargement-images-4.md` (165, 166 et 167 sont
  réservés aux lots `b4-eau-animee-3`, `pastille-position-6` et
  `levelup-etoiles-3`) ;
- `docs/progress/relais-chargement-images-4.md`.

**Interdits** : les autres fichiers de `crates/reborn-app/src/loading/*.rs`,
`crates/reborn-app/src/loading.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Méthode et livrables

1. `cargo run --locked -p reborn-import -- --splash ~/apks/iav-orig-resign.apk /var/tmp/reborn-p55.qVWSpREh`
   réussit, `splash/` contient le logo Gameloft, `splash/loading/` reste complet.
2. Pendant le travail : `cargo test --locked -p reborn-app` et
   `cargo test --locked -p reborn-import`.
3. Tests déterministes : ordre des phases, durée minimale de chacune, présence
   des deux logos distincts, extraction du nouveau fichier, non-régression de
   `LOADING_ASSETS`.
4. Note `research/168-chargement-images-4.md` + `docs/progress/relais-chargement-images-4.md`.
5. **`./dev check` seulement à la fin** (doit finir par OK).
6. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la **commande de lancement recopiée en clair** :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

avec la liste de ce que le propriétaire doit voir, dans l'ordre : logo Gameloft
sur dégradé bleu → logos studios sur blanc → écran de chargement avec la barre
→ P55.
