# Consigne · lot `quete-dialogue-sid-10` — la réplique est recouverte par la file P55

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-9.md` (27 lignes, lot **intégré**) et
`research/216-quete-dialogue-sid-9.md` (la mesure complète de la référence).

## Le retour du propriétaire (essai du 30 décembre, après `2dcabd8`)

> « Pour le dialogue de Sid, je n'ai vu **aucun changement**. »

Le lot -9 a corrigé **la flèche** (ancrée dans la bulle, pointe à 53 % de sa
hauteur, sommet 16 px au-dessus du bord) — mais rien d'autre. Et il a laissé
noir sur blanc le blocage réel :

> `loading.rs` redessine la **première file P55** après `hud.draw` : tant que
> cette file est ouverte, **elle recouvre la réplique et la flèche**.

## Ce qu'il faut faire

### 1. L'ordre d'affichage (le blocage)

`loading.rs` (autorisé à ce lot) : `self.intro.dialogue.draw(...)` est appelé
**après** `hud.draw`. Deux corrections possibles, **à trancher par une source** :

- (a) `loading.rs` dessine la file P55 **avant** `hud.draw` ;
- (b) `loading.rs` ne dessine pas la première file pendant que la réplique
  `QuestGiver` est ouverte.

Cherche dans le binaire laquelle correspond (ordre `005f4b2c` / `005f68d0` de la
pile des panneaux : la réplique est-elle un panneau de la pile, dessiné après ou
avant P55 ?). Cite l'adresse. Corrige, avec un test déterministe.

### 2. L'agencement mesuré (données fournies, à appliquer)

La mesure de la référence est déjà dans `research/216` :

| Élément | Mesure (capture 1305 × 662) |
|---|---|
| cadre de la bulle | `400..1299 × 50..439` |
| bleu intérieur | `427..1287 × 84..411` |
| portrait | `22..399 × 66..375` |
| texte | `494..1184 × 160..274` — 3 lignes de **27 px**, interligne **44 px** |
| bulle de quête | `815..934 × 454..661` |
| flèche | `818..935 × 454..599` (pointe à 53 %, déjà fait) |

Applique ces boîtes (ramenées au canevas, provenance « mesure, ± n px ») dans
`intro.rs` / `hud.rs` — c'est ce que le propriétaire appelle « mal agencé ».

### 3. Vérifie à l'écran

Capture ton client pendant la réplique (`xvfb-run -a -s "-screen 0 1280x720x24"`,
`magick import -window root`, hors dépôt) et compare avec
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`.

⚠️ Ne casse pas : P24 au clic sur la bulle, le panneau 0xb, la barre du HUD, le
pan `guide_to_habitat`, la marche après la réplique, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/218-quete-dialogue-sid-10.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading.rs`, `hud.rs`, `intro.rs`,
`research/218-quete-dialogue-sid-10.md`,
`docs/progress/relais-quete-dialogue-sid-10.md`.

**Interdits** : le reste (`quest.rs`, `village.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
