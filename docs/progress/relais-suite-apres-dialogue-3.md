# Relais `suite-apres-dialogue-3` — la bulle de quête est un sprite de l'acteur

Branche `agent/suite-apres-dialogue-3`. Preuves :
[137-suite-apres-dialogue-3.md](../../research/137-suite-apres-dialogue-3.md).

## Résultat

La consigne peinte par `suite-quete` sur le HUD P0 est **retirée** : aucune
fonction du dump ne la relie à l'ouverture de quête. Ce que l'original affiche
est **une bulle orange portée par le personnage**, et elle est maintenant
prouvée jusqu'au pixel de l'asset :

| Élément | Source |
|---|---|
| porteur | acteur QuestNPC (`006cc45c`), numéro `+0x340` |
| sprite | `/24` entrée 4 = **`24_004`**, `006e1844` dans `0071e3bc` (slot `+0xd0`) |
| animation | **`0x30` = 48** par `0085664c(sprite, 0x30, 0, 0)` ; une seule image (frame 70), bornes `(−42, −100, 85, 104)` : bulle orange à queue, ancrée 100 px au-dessus |
| apparition | `0071eae8` : définition de quête `+0x104` = numéro d'acteur, enregistrement `+0x52 ≠ 0` → `+0x2a6 = 1` |
| dessin | `0073c2bc` (slot `+0x80` de `01934d90`), position projetée de l'acteur, échelle **1,0** (le corps garde `0,75`, `0071c050`) |
| clic | `0073cb08` = rectangle du même sprite, consulté par `005522d0` |
| ouverture | `0071f160` → `006c89b0` : dialogue `006f36cc` avec `Quest_Intro_*` et `MessageCashConfirmYes/Cancel`, puis `+0x52 = 0` |
| instant | `006c9af0` pose `+0x52 = 1` avant `006ca48c`, qui le laisse à 1 ; c'est le même instant que le dialogue `004e7784` |

Découverte d'outil utile : **le dump est décalé de `+0x100000`** par rapport aux
adresses du fichier `libiceage.so`. Les tables virtuelles se lisent dans
`.rela.dyn` (`R_AARCH64_RELATIVE`, addend = adresse de la fonction) :

```bash
llvm-objdump -d lib/arm64-v8a/libiceage.so   # VAs du fichier = VA du dump − 0x100000
```

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/quest.rs` | réécrit : `SHEET` (4), `ANIMATION` (0x30), `SCALE` (1,0), `ACTORS` (12), `carrier` (champ `+0x104`) ; 2 tests. Les `TAB_ROW`, `POINTER_ANIM`, `POINTER_LIFT`, `bubble_frame`, `consigne_key` et `Consigne` du lot refusé sont supprimés. |
| `crates/reborn-app/src/loading/hud.rs` | consigne supprimée (`quest_consigne`, `quest_open`, `quest_shown`, la branche de dessin et la condition de couche P0) ; le journal de `006c9af0` nomme maintenant le porteur et le sprite. Le dessin des pas du tutoriel (`draw_consigne`, extrait par le lot refusé) est inchangé. |
| `crates/reborn-app/src/loading/intro.rs` | `SecondScreen::done()` retiré (il ne servait qu'à la consigne). |
| `research/137-suite-apres-dialogue-3.md` | **nouveau** : la source complète. |

Aucun autre fichier n'est modifié. **Rien de nouveau n'est peint** : la bulle se
dessine dans le dessin de l'acteur (`village.rs`), interdit dans ce lot.

## Ce que le propriétaire verra

Plus de bulle ni de flèche sur l'onglet des quêtes après le second dialogue :
le HUD revient à l'état d'avant `suite-quete`. La bulle orange au-dessus de
l'acteur n'est pas encore peinte.

## Prochain lot (20 lignes, `village.rs`)

Dans `Projection::draw`, après l'élément du marcheur porteur (même boucle
`ordered`, même clé de tri pour rester à sa profondeur) :

```rust
// 0073c2bc : bulle de quête de l'acteur, 24_004 animation 48, échelle 1,0.
if self.quest_actor == obj.walker {
    let mut item = Item::new(Content::Frame(atlas_24_004, 70), pivot);
    item.scale = [quest::SCALE; 2];
    items.push(item);
}
```

`quest_actor` = `quest::carrier(def)` de la quête offerte par `006c9af0`
(`Breeding1` → acteur 0) ; l'état « en attente » (`+0x52`) reste à modéliser
dans `reborn-core`. Le clic (`0073cb08` → `0071f160` → `006c89b0`) vient après.

## Commandes exactes

```bash
cargo test --locked -p reborn-app quest
./dev check
```

Vérifications faites ici : les deux tests de `quest.rs` passent, `cargo check
-p reborn-app` est propre, `cargo test --locked -p reborn-app` donne 85 tests
verts. La bulle a été contrôlée à l'œil sur l'asset du cache
(`24_004`, animation 48) : bulle orange, queue vers le bas. **Aucun lancement
graphique** : le rendu n'a pas été vu à l'écran.

## Journaux attendus

```
006c9af0 : quête « Breeding1 » ouverte au niveau 2 (006ca48c, message Quest_NewQuest).
Bulle de quête /24 entrée 4 (24_004), animation 48, échelle 1.0 sur l'acteur QuestNPC 0 (0071eae8, +0x2a6) : dessin non branché (village.rs, U038).
```

## UNKNOWNS à porter par l'intégrateur (U038)

> **Bulle de quête au-dessus du personnage** — sprite `/24` entrée 4
> (`24_004`) animation 48, `0071e3bc` (slot `+0xd0` de `01934c40`) ;
> visibilité `+0x2a6` posée par `0071eae8` (définition `+0x104` = numéro
> d'acteur `+0x340`, enregistrement `+0x52`) ; dessin `0073c2bc` (slot `+0x80`
> de `01934d90`) ; clic `0073cb08` puis `0071f160` → `006c89b0`. **Reste à
> faire** : brancher le dessin dans `loading/village.rs` (slot du marcheur) et
> modéliser l'état « quête en attente » (`+0x52`) ; le `param_2` de `0073c2bc`
> (nul dans le seul appelant du dump, `0052bde0` → `00551f60`) reste à
> confirmer.
