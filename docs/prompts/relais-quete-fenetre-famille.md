# Consigne · lot `quete-fenetre-famille` — la fenêtre « vie de famille » et l'onglet de quête

Travaille en français. Lis `AGENTS.md` et l'en-tête de
`crates/reborn-app/src/loading/quest.rs` (les phases `Intro` / `Tasks` de P24).

## Le retour du propriétaire (essai du 30 décembre)

> 1. « La **fenêtre bleue "vie de famille"** n'est pas assez grande, et à ce
>    moment-là le **background doit être un peu grisé**. »
> 2. « Dans l'onglet de la quête il manque **l'indice : "Each family is
>    composed…"** qui vient **en glidant**. »
> 3. « L'**onglet de quête** doit afficher **"1"** et non 0 à ce moment-là, car
>    il y a une quête de disponible. »

## Ce qu'il faut faire

1. **Taille de la fenêtre** : P24 (`quest::Panel`, phase `Intro`) est dessinée à
   sa taille de fiche. Mesure sur la capture de référence et corrige l'échelle /
   la boîte (`Panel::paint`, `block`, `rows`). Donne obtenu / attendu.
2. **Le fond grisé** : pendant l'ouverture de P24, la scène est assombrie.
   Cherche dans le binaire le voile de P24 (le `glScissor` / le rectangle plein
   écran de `005f68d0` pour ce panneau, ou l'alpha de la couche scène) : c'est
   probablement un `FUN_00740224` avec une couleur sombre à alpha partiel.
   Cite l'adresse et la valeur ; si elle n'est pas sourçable, `UNKNOWNS`.
3. **L'indice glissant** : la ligne « *Each family is composed…* » arrive en
   glissant. Cherche la clé `.LANG` (langue du profil) et l'animation de
   glissement (déplacement x/y par frame) ; ajoute le texte et son animation.
4. **L'onglet de quête affiche 1** : le compteur de l'onglet (badge) doit valoir
   **1** quand une quête est disponible. Trouve qui écrit ce compte (binaire ou
   `19_000`/badge) et corrige — sinon `UNKNOWNS` chiffré.

⚠️ Ne casse pas : le clic sur la bulle, l'acceptation dans P24, P8 et ses
compteurs, le panneau 0xb, la barre du HUD.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/224-quete-fenetre-famille.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "fn paint\|fn block\|Intro" crates/reborn-app/src/loading/quest.rs | head
python3 tools/cases.py --addr 0x5f68d0 --show --lines 60
python3 tools/resumes.py --query quête | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (`lang/22.pak_*.bin`).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/quest.rs`, `hud.rs`,
`research/224-quete-fenetre-famille.md`,
`docs/progress/relais-quete-fenetre-famille.md`.

**Interdits** : le reste (`village.rs`, `intro.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app quest` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
