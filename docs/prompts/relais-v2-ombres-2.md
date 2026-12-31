# Consigne · lot `v2-ombres-2` — l'ombre des oiseaux, par Ghidra

Travaille en français. Lis `AGENTS.md`, `docs/evidence/V2-oiseaux.md` et
`docs/progress/relais-v2-ombres.md` (32 lignes : le lot -1 est bloqué).

## Le retour du propriétaire

> « Il faut **ajouter l'ombre des oiseaux**. » (écart **V4**)

Le lot -1 a établi que la fonction de dessin du Critter **`00713b44`** et ses
voisines (`00713788`, `00713e40`) sont **absentes du dump** `all.txt` (trou
`00713724 → 00713e80`), et qu'aucune chaîne `shadow`/`ombre` n'existe dans le
binaire.

## Ce qu'il faut faire — Ghidra est le seul chemin restant

1. **Décompiler `00713b44`** avec Ghidra :
   - `-noanalysis` **obligatoire** (sinon `-process` rejoue 20 min d'analyse) ;
   - `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop` (verrou exclusif : un
     seul processus à la fois) ;
   - **`DecompNew.java`** pour créer la fonction, sur une **copie jetable** du
     projet.
   Le binaire : `~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra =
   vaddr ELF + `0x100000`).
2. **Compter les appels de dessin** dans la fonction : **un seul** → il n'y a
   pas d'ombre dans le binaire, dis-le et ne code rien. **Deux** → relève pour
   le second : planche, frame, position (projection de la case au sol ?),
   écart vertical avec l'oiseau, échelle, opacité, ordre de dessin.
3. **Se replier sur le désassemblage brut** si la décompilation échoue :
   `llvm-objdump -d --start-address=0x613b44 --stop-address=0x613e40 ~/apks/iav_work/lib/arm64-v8a/libiceage.so`
   (40 instructions par bloc) — les appels `BL` vers les fonctions de dessin
   suffisent à compter.
4. **Implémente** si et seulement si la source donne l'ombre : `birds.rs`, avec
   un test déterministe (position de l'ombre pour deux positions de caméra).
5. Sinon : `UNKNOWNS` chiffré (l'adresse, ce qui a été lu) — rien d'inventé.

⚠️ Ne casse pas : le vol des oiseaux, la marche, la caméra, le HUD, le fond de
la boutique.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Écris 5 lignes dans `research/227-v2-ombres-2.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/birds.rs`, `research/227-v2-ombres-2.md`,
`docs/progress/relais-v2-ombres-2.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app birds` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
