# Consigne · lot `fleche-habitat-nom-bebe` — la flèche orange sur l'habitat et le nom du bébé

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-achat-bebe-2.md` (77 lignes) et
`docs/progress/relais-tuto-achat-bebe-3.md` (69 lignes).

## Le retour du propriétaire (essai du 30 décembre)

> 1. « Quand on clique sur **GO**, la caméra se déplace bien sur l'habitat des
>    paresseux, mais il manque la **flèche orange** qui pointe sur l'habitat et
>    indique qu'il faut cliquer. »
> 2. « Quand on clique sur l'habitat, ce n'est pas le bon nom qui est affiché :
>    il y a écrit **`ani_sloth`** au lieu de "bébé paresseux". »

## Ce qu'il faut faire

1. **La flèche orange** : après GO/croix (fermeture de P8), la caméra glisse sur
   l'habitat (`Projection::guide_to_habitat`). Il faut la flèche animée du
   binaire qui **pointe l'habitat** pendant cette étape. Cherche-la : candidat
   déjà nommé dans les notes : `006fab30` (flèche du tutoriel 6) ; vérifie sa
   planche, son animation, son ancrage (sur l'habitat ou sur l'écran) et sa
   condition d'affichage (`guide6` = 1). Dessine-la, test déterministe à
   l'appui. Non sourçable → `UNKNOWNS`, rien d'inventé.
2. **Le nom du bébé** : P6 (fiche 12) et P30 affichent `ani_sloth`, le nom brut
   du modèle. Trouve la **clé localisée** que le binaire emploie pour ce
   libellé (cherche dans `lang/22.pak_*.bin` les valeurs « Baby Sloth » /
   « Bébé paresseux ») et affiche-la ; donne la clé et sa provenance.
3. Tests déterministes : flèche présente à `guide6 == 1` et pointée sur
   l'habitat ; libellé = chaîne localisée.

⚠️ Ne casse pas : le pan `guide_to_habitat`, la fermeture de P8 (GO/croix), P6
état 3, l'adoption, la barre du HUD, la réplique de Sid, la marche.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/225-fleche-habitat-nom-bebe.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x6fab30 --show --lines 60
grep -rn "ani_sloth\|Baby" crates/reborn-app/src/loading/companion.rs | head
grep -n "guide6\|GUIDE6" crates/reborn-app/src/loading/hud.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `companion.rs`, `village.rs`, `intro.rs`,
`research/225-fleche-habitat-nom-bebe.md`,
`docs/progress/relais-fleche-habitat-nom-bebe.md`.

**Interdits** : le reste (`quest.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
