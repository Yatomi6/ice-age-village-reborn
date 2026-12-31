# Problèmes confiés à Codex

Problèmes que les lots d'agents n'ont pas résolus et qui passent à Codex.
Chaque entrée donne : le constat du propriétaire, ce qui a été tenté, les
fichiers et les captures de référence. **Règle d'or inchangée** : aucune valeur
inventée, `UNKNOWNS` quand la source manque.

## Capturer l'écran (indispensable pour ces problèmes)

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 8
GEOM=$(bash tools/infra/fenetre-jeu.sh 1280x720)   # -> "x,y 1280x720"
grim -g "$GEOM" /tmp/shot.png
```

Voir `docs/progress/captures-ecran.md` (méthode réelle + repli hors écran par
test ignoré avec `REBORN_TEST_CAPTURE`). Les captures restent **hors dépôt**.

---

## 1. Dialogue de Sid (`TutorialsTutorial_Quest_QuestGiver`) — placement et flèche

**Constat du propriétaire** (31 décembre, après `eb28632`) :

> « Toujours pas bon : des **flèches vertes** qui n'ont rien à faire là, la
> **fenêtre de dialogue mal positionnée** (elle doit être plus haut), et
> **Sid doit être en bas de l'écran** (les changements avec Sid en bas ne se
> voient pas). »

**Ce qui est acquis** (sourcé, ne pas refaire) :

- la réplique est le widget **P55** (`19_055`), clé
  `TutorialsTutorial_Quest_QuestGiver` (valeur FR/EN vérifiée sur la capture) ;
- elle s'affiche **pendant le glissement** de caméra après le dialogue
  Manny ↔ Sid (`sid_glide`, `00869bcc` après `004e8604` → `006f3dfc(0)` →
  `006f611c`), une seule fois, et se ferme au clic ;
- clic sur la **bulle** pendant la réplique ⇒ **P24 s'ouvre** (`0071f160` →
  `006c89b0(+0x344, 1, 0)`) ; un clic ailleurs ne fait que refermer ;
- l'ancre `00499958` vaut `y − 160 / échelle` → l'acteur tombe à **480 / 640**
  (en bas de l'écran) — c'est la mesure de la capture du 31 décembre.

**Ce qui ne marche pas à l'écran** :

1. **Sid n'est pas en bas de l'écran** : `focus_story_actor` était conditionné
   par le zoom établi (`passage.sample(now)` rendant son `hud`) ; le lot
   `eb28632` projette désormais depuis l'ancre caméra
   (`village.rs`, `00869bcc`) et pose l'ancre tout de suite, mais le
   propriétaire ne voit toujours pas le résultat → vérifier l'ordre réel
   d'écriture de l'ancre vs le `draw` de la scène, et que la caméra ne
   réécrit pas le centre après (le pan de `00869bcc` glisse ensuite vers Sid).
2. **Des flèches vertes parasites** restent affichées (le sprite `28_000`
   anim 0 posé au centre de la bulle pendant un lot précédent ?). La flèche
   attendue est **orange**, au-dessus de la bulle de quête, pointe sur son bord
   haut (`POINTERS[0]`, anim 50 de `01673110`, voir `draw_quest_pointer`).
3. **Position de la fenêtre de dialogue** : trop basse ; la référence de
   l'original est `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
   (1305 × 662) et les boîtes mesurées sont dans `research/216` (cadre
   `400..1299 × 50..439`, bleu intérieur `427..1287 × 84..411`, portrait
   `22..399 × 66..375`, texte `494..1184 × 160..274` — 3 lignes de 27 px,
   interligne 44 px, bulle de quête `815..934 × 454..661`, flèche
   `818..935 × 454..599`).

**Fichiers** : `crates/reborn-app/src/loading/hud.rs` (`draw`, `release_at`,
`quest_greeting`, `draw_quest_pointer`), `intro.rs` (`Dialogue::draw_widget`,
`quest_arrow_origin`), `village.rs` (`focus_story_actor`, `Pan::glide`).

**Notes** : `research/216`, `research/223`, `research/236`,
`docs/progress/relais-quete-replique-placement.md`.
