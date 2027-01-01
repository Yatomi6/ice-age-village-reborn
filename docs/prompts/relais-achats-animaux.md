# Consigne · lot `achats-animaux` — acheter les animaux : famille, spécial, ami

Travaille en français. Lis `AGENTS.md`, `docs/progress/problemes-2027-01-01.md`
(problème **D**), `research/259-boutique-libre.md` et U065.

## Le retour du propriétaire (1er janvier 2027)

> « Il n'est pas possible d'acheter d'animaux, ni de **spécial**, ni **ami** sur
> lequel on ne peut même pas aller. »

## Ce qu'il faut établir

1. **Les onglets de la boutique d'animaux** (P19, `research/83-p19.md`,
   `research/259-boutique-libre.md`) : familles normales, **spéciaux**,
   **amis**. Quels onglets existent, lesquels sont **verrouillés** et sous
   quelle condition (« on ne peut pas aller sur l'onglet ami »).
2. **Les achats possibles** : pour un animal spécial et pour un animal ami, le
   flux complet — fiche, prix (pièces/glands), validation, décrément du solde,
   apparition dans le village/la nurserie, message de confirmation ou d'échec
   (fonds insuffisants).
3. **Ce que le client fait aujourd'hui** : la boutique libre n'a raccordé que
   « la première famille disponible » (U065) ; il manque probablement le
   critère d'éligibilité et l'état des onglets.
4. Si un critère (niveau, quête, collection, VIP) n'est pas sourcé :
   `UNKNOWNS` chiffré — **aucune valeur inventée**.

## À implémenter

- l'**onglet Amis** accessible selon le critère sourcé ;
- **l'achat** d'un animal spécial et d'un animal ami (fiche, prix, solde,
  apparition) ;
- tests déterministes (achat spécial, achat ami, fonds insuffisants) et
  captures de chaque onglet.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

⚠️ Ne casse pas : boutique et son fond (`codex-fond-boutique`), croix de
fermeture, catalogues/catégories, HUD, tuto complet, ménagerie du village.

## Règles

- Provenance pour chaque constante (adresse, table, clé `.LANG`) ; `UNKNOWNS` sinon.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). Aucune autre variable.
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours,
  `./dev check` une fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable : SHA complet, résultat de `./dev check`, `git log --oneline main..HEAD`,
  les `UNKNOWNS` ajoutées, la commande de lancement recopiée.
