# Consigne · lot `niveau-montee-etoiles` — continuer la recherche des étoiles bleues d'XP

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-levelup-etoiles-6.md` (54 lignes) et
`research/214-levelup-etoiles-6.md` (58 lignes).

## Le retour du propriétaire (essai du 30 décembre)

> « C'est mauvais : **il ne faut rien inventer**, **ce n'est pas l'UI bleue qui
> doit faire tout l'écran**, et il faut que **ça continue les recherches pour
> les étoiles bleues**. »

Le lot `niveau-montee-ecran` avait peint le panneau `0xb` **plein écran**
(`PANEL_FULL = [0, 0, 1, 1]`) : c'était une invention, **elle a été annulée**
(`git revert`). Le dessin est donc revenu à la géométrie mesurée (panneau
78,05 % × 62,21 % ancré en bas, intérieur bleu 1424 × 605, 5 cartes, titre,
bouton `CONTINUE`, 2 étincelles).

**Objet de ce lot : uniquement les étoiles bleues d'XP animées.**

## Ce qui est établi (à ne pas refaire)

- Émetteur `FUN_0073de04`, appelé par `FUN_00721d20` : quatre branches, couleur
  `0x29ACFF` (41,172,255), centre `(int[param_1+0x264], int[param_1+0x268])`,
  décalage `f = (DAT_019ac320 × f32[UI+0x11e50]) × 2`.
- Il manque : la **valeur de `f`**, la **taille des quads**, et la **fiche
  porteuse** (seuil `0x23` de `FUN_00721d20`).
- Candidats inventoriés dans les tables : `36_004` anims **9, 10, 11** (19
  frames), `24_001` anims **7–19** ; aucune fiche de `19_011` ne les cite
  (lots 155, 162, 167).
- Boîtes mesurées sur la capture du propriétaire : `80 × 108` à
  `(255,400)..(335,508)` et `58 × 94` à `(621,723)..(679,817)`.

## Ce qu'il faut faire

1. **Lire `FUN_00721d20` en entier** (`--lines 90`, par tranches de 40) : qui
   l'appelle, avec quel `param_1`, et **quelle planche/animation** il joue. Le
   seuil `0x23` désigne-t-il une fiche de `19_011` ou une animation de `36_004`
   (dont les anims 9–11 ne sont citées par aucune table) ?
2. **Trancher `f`** : `DAT_019ac320 × f32[UI+0x11e50]` — quelles valeurs
   prennent ces deux grandeurs à l'ouverture de `0xb` ? (lire les écrivains de
   `UI+0x11e50` ; ne rien supposer).
3. **Si l'animation est identifiée** (planche + anim + frame) : la dessiner à
   la position et la taille mesurées, avec un test déterministe.
4. **Sinon** : `UNKNOWNS` chiffré (ce qui a été lu, ce qui manque, l'adresse
   suivante à lire) — **aucune valeur inventée**, aucun plein écran.

⚠️ Ne touche **pas** à la géométrie du panneau, au fond bleu, aux cartes, au
titre, ni au bouton : ils sont mesurés et validés par le propriétaire.
Ne casse pas : la barre du HUD, la réplique de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée d'un bloc.
- Écris 5 lignes dans `research/228-niveau-montee-etoiles.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x721d20 --show --lines 90
python3 tools/cases.py --addr 0x73de04 --show --lines 60
python3 tools/resumes.py --query étoile | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`, `research/228-niveau-montee-etoiles.md`,
`docs/progress/relais-niveau-montee-etoiles.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app level_up` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
