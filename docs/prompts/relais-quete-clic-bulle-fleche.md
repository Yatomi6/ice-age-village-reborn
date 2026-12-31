# Consigne · lot `quete-clic-bulle-fleche` — cliquer la bulle pendant le dialogue, et la bonne flèche

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-10.md` (25 lignes) et
`docs/progress/relais-quete-dialogue-sid-9.md` (27 lignes).

## Le retour du propriétaire (essai du 30 décembre)

> 1. « Quand il y a ce dialogue, **il faut pouvoir cliquer sur la bulle de
>    quête** ; là quand je clique, ça enlève juste la fenêtre de dialogue sans
>    rien faire d'autre. »
> 2. « Il manque la **flèche orange** qui dit d'appuyer sur la bulle de quête. »
> 3. « Il y a des **flèches vertes** qui n'ont rien à faire là. »
> 4. La fenêtre de dialogue de Sid est **mal positionnée**, elle doit être
>    **au-dessus**.

## Ce qu'il faut faire

1. **Le clic sur la bulle pendant la réplique** : aujourd'hui `release_at`
   ferme la réplique et s'arrête (le clic est consommé). Il faut qu'il **ouvre
   P24** (le clic sur la bulle, `0071f160`, chemin déjà en place quand la
   réplique n'est pas ouverte). Cherche l'ordre exact dans le binaire : le clic
   ferme-t-il la réplique **et** ouvre P24, ou la réplique reste-t-elle ouverte
   pendant P24 ? Corrige en conséquence, test déterministe à l'appui.
2. **La flèche orange** : la flèche actuelle (`28_000` anim 0) est verte — ce
   n'est pas la bonne. Cherche dans le binaire la **flèche orange** de ce
   moment (celle qui désigne la bulle de quête) : planche, animation, position,
   pointage. Donne l'adresse, puis remplace le sprite. Si elle n'est pas
   sourçable : `UNKNOWNS` chiffré, ne l'invente pas.
3. **Retirer les flèches vertes** : identifie d'où vient le sprite vert affiché
   aujourd'hui (le `28_000` anim 0 du lot 9 probablement, ou une autre
   animation de `28_000`) et supprime-le de cet écran.
4. **Position de la fenêtre** : la réplique doit être **plus haute** — mesure
   sur la capture de référence
   `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
   (panneau, portrait, bulle, texte) et corrige l'ancrage.

⚠️ Ne casse pas : P24 au clic hors réplique, le panneau 0xb, la barre du HUD,
le pan `guide_to_habitat`, la marche après la réplique, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/223-quete-clic-bulle-fleche.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "quest_greeting\|quest_reply_open\|draw_quest_arrow" crates/reborn-app/src/loading/*.rs | head
python3 tools/cases.py --addr 0x71f160 --show --lines 40
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png -resize 96x48\! txt:- | head -30
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `intro.rs`, `quest.rs`,
`research/223-quete-clic-bulle-fleche.md`,
`docs/progress/relais-quete-clic-bulle-fleche.md`.

**Interdits** : le reste (`village.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app quest` et `story` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
