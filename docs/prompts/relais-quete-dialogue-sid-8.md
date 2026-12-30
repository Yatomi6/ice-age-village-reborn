# Consigne · lot `quete-dialogue-sid-8` — ce n'est pas le bon dialogue de Sid

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-7.md` (30 lignes, lot **intégré**) et
`research/209-quete-dialogue-sid-7.md` (39 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `d8d8a7d`)

> « Ce n'est **toujours pas le bon dialogue** de Sid qui demande de cliquer sur
> la quête. »

Le lot -7 affirmait « contenu vérifié contre la capture : portrait, bulle,
texte `TutorialsTutorial_Quest_QuestGiver` : conforme » — mais il l'a vérifié
**par le code et les tableaux, pas par une image de notre client**. C'est
exactement ce qui manque.

Référence de l'original (hors dépôt) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
(1305 × 662).

## Ce qu'il faut établir

1. **Où sont les textes de Sid à ce moment.** Cherche dans le cache du
   propriétaire (hors dépôt, `lang/22.pak_*.bin`) **toutes** les clés dont la
   valeur anglaise parle de cliquer sur une quête ou une bulle (par exemple
   `grep -i` sur les valeurs extraites, ou cherche les clés `Tutorials*` /
   `Quest*`). Donne la liste : clé, valeur anglaise, valeur française.
2. **Quel texte le client affiche réellement** : instrumente `intro.rs` /
   `hud.rs` (journal temporaire, retiré ensuite) pour imprimer la clé et la
   ligne affichée au moment de la réplique. Compare avec la valeur visible sur
   la capture (lis-la à l'écran : recopie-la dans la note).
3. **La bonne clé** : si ce n'est pas `TutorialsTutorial_Quest_QuestGiver`, dis
   laquelle et corrige. Si c'est bien elle mais que la **ligne** affichée diffère
   (autre réplique, autre écran), dis quel écran s'affiche à la place (P55
   second dialogue ? le dialogue Manny/Sid ?) et pourquoi.
4. **Compare les images** : capture ton client en 1280 × 720 pendant la réplique
   (`xvfb-run -a -s "-screen 0 1280x720x24"`, `magick import -window root`), et
   mets-la côte à côte avec la référence : panneau, portrait, texte, position,
   flèche. Tableau des écarts (± n px).
5. **Corrige** ce que la comparaison montre, avec le test déterministe qui
   l'exprime (clé attendue, position, taille).

⚠️ Ne casse pas : P24 au clic sur la bulle, le panneau 0xb, la barre du HUD, le
pan `guide_to_habitat`, la marche après la réplique, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/213-quete-dialogue-sid-8.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `intro.rs`, `research/213-quete-dialogue-sid-8.md`,
`docs/progress/relais-quete-dialogue-sid-8.md`.

**Interdits** : le reste (`quest.rs`, `village.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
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
