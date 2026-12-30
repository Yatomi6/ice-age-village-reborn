# Consigne · lot `quete-dialogue-sid-7` — bon moment, mais le bon contenu, Sid figé et la flèche

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-6.md` (29 lignes, lot **intégré**) et
`research/206-quete-dialogue-sid-6.md` (36 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `5889990`)

> « La fenêtre de dialogue avec Sid apparaît **au bon moment** — mais :
> 1. je ne pense pas que ce soit **la bonne** (contenu à vérifier) ;
> 2. **Sid bouge encore** ;
> 3. il n'y a **pas la flèche** qui dit de cliquer sur la quête de Sid. »

La capture de l'original (hors dépôt) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
(1305 × 662) — c'est **elle** qui dit à quoi la fenêtre doit ressembler.

## État après le lot -6

- La réplique s'arme **pendant le glissement** de la caméra vers Sid
  (`sid_glide: Cell<bool>`, `arms_the_sid_glide(actor)`, `00869bcc` après
  `004e8604` → `006f3dfc(0)` → `006f611c`), pour l'acteur 0 seulement.
- Widget P55 : portrait `26_003` frames 8/9, bulle `28_002` 58/59/60, queue
  `24_004`, flèche `28_000` frame 36 (celle du **passage de ligne** P55),
  texte `TutorialsTutorial_Quest_QuestGiver`.
- `hud.rs` : `quest_greeting_due(sid_glide, offerte, montrée)`, bloc remonté
  juste après le second dialogue.

## Ce qu'il faut faire — trois points

### 1. Le contenu de la fenêtre

Compare ta fenêtre à la capture : **même portrait** (Sid, cadrage, taille) ?
**même bulle** (forme, couleur `#29ACFF`) ? **même texte** ? **même position**
(bas de l'écran ?) ? S'il y a un écart, mesure-le sur la capture (± n px) et
corrige. Si le texte affiché n'est pas celui de la capture, reviens à la clé
`TutorialsTutorial_Quest_QuestGiver` et relis sa valeur **dans la langue du
profil**.

### 2. Sid doit rester immobile

Pendant la réplique (et pendant le glissement qui la précède), **Sid ne doit
plus marcher**. Aujourd'hui il bouge encore : `00499958` l'arrête
(`herd.stop(actor, now)`), mais quelque chose le réactive ensuite — cherche le
`herd.activate` ou la remise en marche (`resumed_actor` dans `village.rs`, ou
l'horloge d'arrêt). Cite l'adresse qui relance le porteur, puis empêche-la
**tant que la réplique est ouverte**. Test déterministe : `update()` pendant la
réplique → position et direction inchangées.

### 3. La flèche qui désigne la bulle de quête

Il n'y en a pas. Cherche dans le binaire la **flèche animée** de ce moment :
candidate connue pour les tutoriels : `006fab30` (flèche du tutoriel 6) ; pour
P55 c'est `28_000` frame 36. Quelle flèche le binaire pose-t-il quand la
réplique `QuestGiver` est affichée, et **vers quoi** pointe-t-elle (la bulle de
Sid) ? Donne la planche, l'animation et la cible, puis dessine-la au-dessus de
la bulle, avec un test déterministe. Si la source ne la donne pas : `UNKNOWNS`
chiffré, ne l'invente pas.

⚠️ Ne casse pas : P24 au clic sur la bulle, le panneau 0xb, la barre du HUD, le
pan `guide_to_habitat`, la marche après la réplique, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/209-quete-dialogue-sid-7.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`research/209-quete-dialogue-sid-7.md`,
`docs/progress/relais-quete-dialogue-sid-7.md`.

**Interdits** : `quest.rs`, `level_up.rs`, `market.rs`, `companion.rs`,
`birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`.

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; commits par responsabilité ; **ne pousse pas, ne fusionne
pas**. Termine par : SHA complet (`git rev-parse HEAD`), résultat de
`./dev check`, `git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de
lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
