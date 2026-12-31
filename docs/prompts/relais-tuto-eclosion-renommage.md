# Consigne · lot `tuto-eclosion-renommage` — éclosion, flèches vertes des dialogues, renommage du village

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-nurserie-fin.md` (50 lignes, lot **intégré**) et
`research/229-nurserie-fin.md` (34 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `b7a1e30`)

> « Ça a avancé, mais :
> 1. il manque **l'animation du bébé paresseux qui éclot** dans l'habitat des
>    paresseux ;
> 2. la fenêtre avec les **récompenses de quête** apparaît bien ensuite, et les
>    deux **dialogues de Sid** (pièces et glands) sont bons — mais il manque les
>    **flèches vertes en bas à droite** des panneaux de dialogue ;
> 3. il manque **l'événement de renommage du village**. »

## Capturer ton écran (obligatoire pour vérifier)

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 8
GEOM=$(bash tools/infra/fenetre-jeu.sh 1280x720)   # -> "x,y 1280x720"
grim -g "$GEOM" /tmp/shot.png
```

Voir `docs/progress/captures-ecran.md` (et le repli hors écran par test ignoré
`REBORN_TEST_CAPTURE`). Captures **hors dépôt**.

## Ce qu'il faut faire

### 1. L'éclosion dans l'habitat

Après l'adoption, le bébé doit **éclore** dans l'habitat des paresseux (animation
dans le village : l'œuf → le bébé). Cherche dans le binaire la séquence jouée à
la confirmation de la finition (`004e2fc8` / `0066f1c8` / `0056df28` du relais
-3) ou à l'arrivée du bébé : planche, animation, durée, position dans l'habitat
(`0070c830`, `0070b34c`, `0070d28c` pour les occupants et leurs effets).
Dessine-la avec un test déterministe (frame attendue à un temps donné).

### 2. Les flèches vertes des panneaux de dialogue

Le propriétaire les réclame **en bas à droite** de chaque panneau de dialogue
(P55 et les deux dialogues de Sid) : c'est la **flèche verte** qui dit
« continuer » (probablement la flèche animée de P55, `28_000` — attention, un
lot précédent l'avait posée **au centre** de la bulle de quête, ce qui avait été
jugé « flèches vertes qui n'ont rien à faire là » : ici il s'agit du **coin bas
droit du panneau**, la flèche de passage de ligne). Identifie la planche,
l'animation, la position et la condition d'affichage (dernière ligne ? ligne
terminée ?), puis ajoute-la sur les panneaux de dialogue concernés. Test
déterministe : présente en bas à droite quand le dialogue attend un clic.

### 3. Le renommage du village

Il manque l'**événement de renommage du village** (le joueur nomme son village
après le tutoriel). Cherche le panneau de saisie (widget de texte, clavier
logiciel ?) et l'écriture du nom dans le profil/sauvegarde ; décris ce que la
source donne (écran, champ, validation) et implémente ce qui est sourçable.
Sinon `UNKNOWNS` chiffré — **aucune valeur ni écran inventé**.

⚠️ Ne casse pas : la nurserie P30, la récompense de quête, les deux dialogues de
Sid, la barre du HUD, la marche, la caméra, le panneau 0xb.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/232-tuto-eclosion-renommage.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/resumes.py --query éclosion | head -20
python3 tools/resumes.py --query renom | head -20
grep -n "arrow\|Arrow" crates/reborn-app/src/loading/intro.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `intro.rs`, `companion.rs`, `village.rs`,
`research/232-tuto-eclosion-renommage.md`,
`docs/progress/relais-tuto-eclosion-renommage.md`.

**Interdits** : `quest.rs`, `level_up.rs`, `market.rs`, `birds.rs`,
`ecran_demarrage.rs`, `loading.rs`, `main.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
