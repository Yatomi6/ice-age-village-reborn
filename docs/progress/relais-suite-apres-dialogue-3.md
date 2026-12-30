# Relais `suite-apres-dialogue-3` — la bulle de quête au-dessus de l'acteur

Branche `agent/suite-apres-dialogue-3`. Preuves :
[137-suite-apres-dialogue-3.md](../../research/137-suite-apres-dialogue-3.md).

## Résultat

Deux commits sur la branche :

1. la **consigne du HUD** peinte par `suite-quete` est retirée (elle n'avait
   pas de source) et la bulle réelle est identifiée dans l'original ;
2. la **bulle orange est dessinée au-dessus du personnage** qui marche, et le
   clic dessus est testé.

| Élément | Source |
|---|---|
| porteur | acteur QuestNPC, numéro `+0x340` comparé au `+0x104` de la définition (`0071eae8`) ; `Breeding1` → acteur 0 |
| sprite | `/24` entrée 4 = `24_004`, animation **48**, échelle **1,0** (`0071e3bc`, `0073c2bc`) |
| ancrage | bornes de l'image 70 : `−42, −100, 85 × 104` → **100 px au-dessus** du point de l'acteur, queue à +4 px ; `param_2 = 0`, `00856608` ne prend que le sprite |
| couche | `00551f60` appelle `+0x60` (corps) puis `+0x80` (bulle) **sur le même élément** : la bulle suit le marcheur dans la liste triée, pas un calque au-dessus |
| clic | `0073cb08` : rectangle de la même image, bornes comprises, position réécrite à chaque image → la zone suit l'acteur ; puis `0071f160` → `006c89b0` |
| état inverse | `006c89b0` remet `+0x52` à 0 en construisant le dialogue, `0071eae8` éteint `+0x2a6` ; `0071ec94` aussi quand `006ca7c8` ne trouve plus la quête |

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/quest.rs` | `SHEET`, `SHEET_KEY` (clé interne de la carte `sheets`), `ANIMATION`, `SCALE`, `ACTORS`, `carrier` (champ `+0x104`), `inside` (rectangle du clic) ; 3 tests. Module rendu visible par `loading/hud.rs` (`pub(in crate::loading)`), plus de copie dans `village.rs`. |
| `crates/reborn-app/src/loading/walkers.rs` | `Walker::actor` : le numéro `+0x340` porté depuis `005328a4` (`acteur` de la boucle de `006cc45c`) ; `Herd::stop` (`0071ed54` + `0071b7fc`). |
| `crates/reborn-app/src/loading/village.rs` | `Sheet::named` (archives chargées par nom : `24_004` et `34_001`, `sprite_archive` ne sait pas les désigner) ; `Projection::marker_frame` (animation 48 → image 70) ; dans `draw`, la bulle puis l'icône sont poussées juste après l'élément du marcheur porteur, au même pivot, échelle `[1., 1.]` ; `marker_rect` mémorise le rectangle ; `set_quest_marker` / `quest_marker_rect` ; arrêt de l'acteur à l'ouverture ; `focus_point` + requête de caméra dans `update_camera` ; 2 tests. |
| `crates/reborn-app/src/loading/hud.rs` | `quest_actor` posé par `006c9af0` (porteur de la quête ouverte), passé à la scène au dessin ; le relâchement dans le rectangle sert le clic (`0071f160`) : journal, `+0x52 = 0`, bulle éteinte ; garde `shows_lines()` (0071f160 sort aussi quand un panneau est ouvert). |

### Deuxième retour du propriétaire : icône, arrêt, cadrage

Le vrai dessin du QuestNPC est `0071e6bc` (slot `+0x80` de `01934c40`), absent
du dump mais lu dans `.rela.dyn` : il dessine la bulle **puis l'icône de la
quête** (`/34` entrée 1 = `34_001`, animation `+0x358` = champ `+0xf0` de la
définition, `0x42` si nul), au point `(x, y − trunc(0,5 × hauteur de la
bulle))` — soit 52 px plus haut, au centre de la bulle. L'animation 36 de
`34_001` (celle de `Breeding1`) est un **œuf**.

`00499958(UI, n)` (action du pas `006f611c`) arrête l'acteur porteur
(`0071ed54` ×2, `0071b7fc`) et pose la caméra sur lui
(`y − (DAT_0198695c >> 2) / échelle`, 160 px divisé par le zoom).

### Correctif du 30 décembre

La première version comparait `quest_marker == actor_of(...)`, deux `Option` :
sans quête ouverte (`None`) et sur un objet sans numéro d'acteur (`None`) les
deux valaient `None`, donc **la bulle sortait sur tout le décor**. Le test est
maintenant `carries_marker`, qui exige un porteur **et** un numéro d'acteur
égaux (`0071eae8` n'arme `+0x2a6` que pour l'acteur trouvé), avec un test de
non-régression.

## Ce que le propriétaire doit voir

Après le second dialogue, l'acteur 0 du village (Sid) porte une **bulle orange**
au-dessus de la tête, qui le suit quand il marche. Cliquer dedans éteint la
bulle (dans l'original, le dialogue `Quest_Intro_Breeding1` s'ouvre à sa
place) et écrit la ligne de journal du clic.

## Commandes exactes

```bash
cargo test --locked -p reborn-app
./dev check
```

Vérifications faites ici : 87 tests `reborn-app` verts ; la chaîne
`24_004` → animation 48 → image 70 → bornes `(−42, −100, 85 × 104)` a été
relue sur le cache du propriétaire (test jetable, retiré) ; `cargo check`
propre ; `rustfmt --check` propre sur `quest.rs`, `village.rs`, `walkers.rs`.
**Aucun lancement graphique** : `xvfb-run` n'est pas installé ici, le rendu
n'a pas été vu à l'écran.

## Journaux attendus

```
006c9af0 : quête « Breeding1 » ouverte au niveau 2 (006ca48c, message Quest_NewQuest).
Bulle de quête /24 entrée 4 (24_004), animation 48, échelle 1.0 sur l'acteur QuestNPC 0 (0071eae8, +0x2a6) pour « Breeding1 ».
0071f160 : clic sur la bulle de quête de l'acteur QuestNPC 0 → 006c89b0, confirmation Quest_Intro_* et +0x52 remis à zéro (dialogue non décodé, U038).
```

## UNKNOWNS à porter par l'intégrateur (U038)

> **Dialogue d'acceptation de quête** — `006c89b0` construit `006f36cc` avec
> `Quest_Intro_<Nom>` (`+0x78` de `21_003`) et `MessageCashConfirmYes` /
> `MessageCashConfirmCancel`, puis remet `+0x52` à 0 ; `004973e0(UI, 9)` suit.
> **Reste à faire** : décoder cet écran (le clic sur la bulle éteint la bulle
> sans l'ouvrir), modéliser l'état « quête en attente » (`+0x52`) dans
> `reborn-core`, et décoder le panneau de quête `006ce860`.
