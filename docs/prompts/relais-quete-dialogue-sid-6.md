# Consigne · lot `quete-dialogue-sid-6` — la réplique de Sid pendant le mouvement de caméra

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-5.md` (28 lignes) et
`research/193-quete-dialogue-sid-3.md` (le widget et la clé `.LANG`).

## Le retour du propriétaire (essai du 30 décembre, après `88b77cd`)

> « La fenêtre de dialogue de Sid qui dit de **cliquer sur la bulle de quête**
> doit venir **pendant le mouvement de caméra** après le dialogue entre Manny
> et Sid. »

Elle n'apparaît **jamais** aujourd'hui (les sondes `U042` n'ont rien affiché :
le lot -5 n'a pas pu atteindre le niveau 2 en interactif). Le correctif doit
donc régler les deux : **le déclencheur manquant** et **le moment**.

## Ce qui est en place

- `intro.rs` : `Dialogue::quest_giver` + `draw_widget` (widget P55, portrait
  `26_003` 8/9, bulle `28_002` 58/59/60, texte `TutorialsTutorial_Quest_QuestGiver`).
- `hud.rs` : `quest_dialogue`, `quest_greeting`, `quest_greeting_due(retour,
  offerte, montrée)` appelé dans `draw` (~l. 866), sondes `point(code)` et
  triplet `U042 · réplique de Sid : …` **encore en place** (à retirer au commit final).
- `village.rs` : `Pan::glide` (00869bcc) = le retour glissé de la caméra vers
  Sid ; `focus_story_actor` arme l'ancre.

## Ce qu'il faut faire, dans l'ordre

1. **Trouver pourquoi la réplique ne s'affiche pas** : lis les sondes (ou
   ajoute un journal) — le triplet `retour= offerte= montrée= widget=` et le
   dernier `point 0x..` disent exactement quelle condition manque et si `draw`
   sort avant. Corrige cette cause.
2. **La déplacer au bon moment** : elle doit s'ouvrir **pendant le mouvement de
   caméra qui suit le dialogue Manny ↔ Sid** — donc au début du `Pan::glide`
   (ou juste après la dernière ligne du `second` dialogue), et **pas** attendre
   le retour au village. Cite l'adresse qui marque la fin du dialogue et le
   début du glissement.
3. **Tests déterministes** : la réplique s'arme quand le dialogue Manny/Sid se
   termine (camera en mouvement), une seule fois, se ferme au clic **sans ouvrir
   P24**, et P24 reste réservé au clic sur la bulle.
4. **Retire les sondes** U042 avant le commit final.

⚠️ Ne casse pas : P24 au clic sur la bulle, la barre du HUD, le panneau 0xb, le
pan `guide_to_habitat`, la marche, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/206-quete-dialogue-sid-6.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `intro.rs`, `village.rs`,
`research/206-quete-dialogue-sid-6.md`,
`docs/progress/relais-quete-dialogue-sid-6.md`.

**Interdits** : `quest.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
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
