# Prompt Codex — achat d'animaux en boutique quand l'espèce est déjà au village

Travaille en français. Lis `AGENTS.md`, `research/268-achats-bebes.md`,
`research/262-achats-animaux.md`, `research/261-boutique-verrous.md` et
`docs/progress/codex-achats-bebes.md`.

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query famille`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Le problème signalé par le propriétaire

> « Il y a un problème avec l'achat d'animaux via la boutique quand ils sont
> déjà dans le village : il faut prendre en compte les animaux et œufs déjà
> présents dans le village pour ne pas multiplier les habitats etc. »

Aujourd'hui, quand on **rachète** en boutique (P19) un animal dont l'espèce est
**déjà au village** (habitat posé, membres, œufs dans la nurserie), le client
pose **un second habitat** de la même espèce : `market::Release::Animal(order)`
→ `Habitat::order` → `finish_placement` → `scene.finish_move(true)` →
`scene.arrive_family(cache, name, index, now)`, qui crée une **nouvelle entrée
`families`** et un nouveau `Residents`. Résultat : deux habitats, des effectifs
(`members`, `other_members`, `family_count`, `visible_babies`) comptés deux
fois, des œufs en double (`sync_births`, `village_egg`), les prix/remises
faussés (`free_nursery::member_price`, `other_members`).

## Ce qu'il faut établir (sources Ghidra)

1. **Ce que fait l'original** quand on achète un animal déjà présent :
   - la **carte** est-elle masquée / verrouillée / transformée (le filtre
     `006aea64`, les sections `00621a90`, les prix `00502968`, la liste
     `005f1edc` des entrées modèle/offre) ?
   - ou l'achat **ajoute-t-il un membre** à l'habitat existant
     (`004e1838`, `004e2368`, `004e2bd0`, `004e2fc8` — les mêmes qui servent
     le compagnon et le bébé de la fiche P6) au lieu de poser un habitat ?
   - ou le bouton est-il **refusé** (message, clé `.LANG`) ?
2. **L'état « déjà au village »** : par espèce (`21_001`), ce que le jeu
   compte — habitats posés (`objects` avec `residents`, `families` par index),
   effectif (`hud.members`, `hud.other_members`), **œufs** en nurserie
   (`nursery.slots()`, états `NEST_READY`/`NEST_EXPIRED`, `hud.village_egg`),
   petits visibles (`visible_babies`), bébés en arrivée (`arriving_species`).
3. **La règle exacte** : une seule famille par espèce ? un plafond de 4
   occupants ? que devient l'œuf en cours quand on rachète ?
   **Tout doit venir du dump** — sinon l'entrée va dans `UNKNOWNS.md`.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : ce que fait la boutique pour une
   espèce déjà possédée, avec les adresses et les clés `.LANG`.
2. L'**implémentation** : plus de second habitat de la même espèce ; l'état
   (habitats, effectifs, œufs, prix) est cohérent avec le village réel ; le
   cas « espèce absente » et l'achat d'une **nouvelle** espèce restent
   inchangés. Ne casse pas : les sections de P19, les verrous, les prix, la
   remise d'un membre, l'achat du bébé (P6 fiche 3), l'ami (fiche 13), la
   nurserie, l'éclosion, le menu debug et son « Sauter le tuto ».
3. Des **tests déterministes** : (a) espèce déjà au village avec 1 puis 3
   occupants → l'achat ne crée pas de deuxième habitat ; (b) espèce déjà au
   village avec un **œuf** en cours → l'état des œufs reste unique ;
   (c) une espèce jamais possédée s'achète et se pose normalement ;
   (d) le catalogue et les prix restent ceux de l'original.
4. Une **capture** de la boutique et du village avant/après un rachat.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

(Le menu debug `F1` → « Sauter le tuto » met le village au niveau 2 avec les
trois paresseux, pratique pour tester un rachat.) Voir
`docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse,
  table, clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`, ou `REBORN_DEBUG_MENU=1` pour le panneau de debug).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, et la commande de
  lancement recopiée.
