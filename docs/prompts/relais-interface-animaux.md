# Consigne · lot `interface-animaux` — l'interface des animaux de l'habitat

Travaille en français. Lis `AGENTS.md`, `docs/progress/problemes-2027-01-01.md`
(problème **F**), `research/88-p6.md`, `research/90-marche.md`.

## Le retour du propriétaire (1er janvier 2027)

> « Dans l'interface des animaux, il faut que le **nombre d'empreintes**
> corresponde au **nombre d'animaux présents dans l'habitat** — là il reste
> bloqué à 1 même après l'achat du bébé ou l'éclosion. De plus **l'achat du
> deuxième bébé paresseux ne marche pas** depuis l'interface (où il y a d'ailleurs
> écrit **Paresseux** au lieu de **bébé**, et où **l'image n'est pas celle du
> bébé** mais celle de l'adulte, de même dans la boutique où il faut celle du
> bébé). »

## Ce qu'il faut établir

1. **Les empreintes** de P6 (ou du panneau de l'habitat) : leur nombre vient de
   quel compteur (nombre d'animaux de l'habitat, ou des emplacements ?) et
   pourquoi il reste à 1. Donne l'adresse/la table qui le fixe.
2. **L'achat du deuxième bébé paresseux** : le flux adopt (bouton, prix,
   confirmation, apparition) et ce qui bloque le deuxième.
3. **Le libellé** : clé `.LANG` du nom du bébé — `ElementName_Ani_Sloth_Baby`
   ou équivalent (voir le lot `tuto-achat-bebe` : `ElementName_Ani_Sloth`) ;
   il faut « Bébé … » et non « Paresseux ».
4. **L'image** : la vignette/planche du **bébé** (pas de l'adulte), dans
   l'interface **et** dans la boutique (`research/83-p19.md`).
5. Si une valeur n'est pas sourcée : `UNKNOWNS` chiffré — **aucune valeur inventée**.

## À implémenter

- empreintes = nombre d'animaux présents dans l'habitat (et non 1) ;
- achat du 2ᵉ bébé paresseux fonctionnel ;
- libellé « Bébé … » et image du bébé partout (interface + boutique) ;
- tests déterministes + captures avant/après.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

⚠️ Ne casse pas : P6/P30, adoption, éclosion, récompense, renommage, HUD, tuto.

## Règles

- Provenance pour chaque constante (adresse, table, clé `.LANG`) ; `UNKNOWNS` sinon.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). Aucune autre variable.
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours,
  `./dev check` une fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable : SHA complet, résultat de `./dev check`, `git log --oneline main..HEAD`,
  les `UNKNOWNS` ajoutées, la commande de lancement recopiée.
