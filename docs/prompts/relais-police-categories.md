# Consigne · lot `police-categories` — la police des libellés de la boutique

Travaille en français. Lis `AGENTS.md` et le point **21** de
`docs/progress/problemes-2026-12-30.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « Je crois que la **police** des textes de la boutique suivants :
> **Nouveautés, Animaux, Décorations** etc. n'est pas la bonne. »

## Ce qu'il faut établir

1. **Où ces libellés sont dessinés** : la liste des catégories de P19
   (`crates/reborn-app/src/loading/market.rs`), les clés `.LANG` du catalogue
   (`_new`, `_animals`, `_decoration`… voir
   `docs/evidence/B1-categories.md`).
2. **La police qu'ils emploient aujourd'hui** : nom de la table/planche de
   police du client (par ex. `1_000`, `1_001`, `0x51b`, `0x520`), sa taille.
3. **La police de l'original** : cherche dans le binaire / les fiches de
   `19_019` (ou `19_000`) quelle **police** (index, taille) est liée à ces
   libellés — `00542f48` est cité pour le libellé de la catégorie courante
   (fiche 173) dans `B1-categories`. Donne l'adresse et la table.
4. **Corrige** la police/taille si l'écart est sourcé, avec un test déterministe
   (métrique ou largeur du texte attendue).
5. Si la police exacte n'est pas établissable : `UNKNOWNS` chiffré — **aucune
   valeur inventée**.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

⚠️ Ne casse pas : la liste des catégories (déjà validée), la carte et sa face
avant, le prix, la croix, les soldes, le HUD.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/249-police-categories.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "font\|Font\|police\|category" crates/reborn-app/src/loading/market.rs | head -20
python3 tools/cases.py --addr 0x542f48 --show --lines 40
python3 tools/resumes.py --query catégorie | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/market.rs`, `research/249-police-categories.md`,
`docs/progress/relais-police-categories.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app market` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
