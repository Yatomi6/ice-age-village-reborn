# Relais · lot `camera-dialogue-niveau2` — écart V7

Preuve complète : [research/184](../../research/184-camera-dialogue-niveau2.md)
(dump `~/tmp/reborn-exports/all.txt` + `libiceage.so` ARM64 extrait dans
`/tmp/reborn-cam`, hors dépôt). Worktree `agent/camera-dialogue-niveau2`, base
`main` = `fe8c357`.

## Établi

1. **Le binaire recentre la vue : la branche qui écrit la caméra est
   `0x499a60`** — `bl 008699d4` (ELF `0x399a60`) dans `00499958`, atteinte
   seulement quand la recherche de l'acteur (`+0x340 == <numéro>`) réussit.
   `008699d4` = `*a = *b` (12 octets, `*DAT_019ac2e8 = {x, y − (DAT_0198695c
   >> 2) / DAT_019ac320}`), copie **immédiate** : aucun seuil, aucun lissage
   (`00869bcc`, seuils 50 et 0,4, est la caméra de navigation). Et
   `DAT_019ac2e8` **est** la caméra de dessin : `00497444` projette
   case → écran par `(px − (DAT_01986960 >> 1)) / DAT_019ac320`. Écrire
   l'ancre déplace donc visiblement la vue.
2. **L'action est bien celle du dialogue niveau 2.** `004e7784` (décompilation
   en échec dans le dump : lu en assembleur) place l'acteur 0 en (8, 7) puis,
   dans le seul cas `param_2 == 2` (`cmp w19, #0x2`, ELF `0x3e77c0`), enfile
   `006f3dfc(file, 1)` (ELF `0x3e7864`, `w1 = 1`) — focus **Manny** —,
   `006f3c24(1000)` (ELF `0x3e7870`), les sept répliques (sautées si
   `UI+b34`, ELF `0x3e7874`), puis `006f3dfc(file, 0)` (ELF `0x3e8604`,
   `w1 = 0`) — focus **Sid**, y compris sur le saut. La file
   `DAT_019ac3a8` est pompée par `006f3fdc` (`004a5bb0`), qui appelle le slot
   `+0x10` de l'action, donc `006f611c` → `00499958`.
3. **Le `pan` du client est donc fidèle** : `y − FOCUS_LIFT / zoom` avec
   `Pan::new` (copie immédiate) reproduit `008699d4`. **Il n'est pas retiré** :
   le faire serait inventer contre `0x499a60`, ce que la règle d'or interdit.
4. **V7 reste donc ouvert sur le *moment*, pas sur le fait** (fichier
   `hud.rs`, hors périmètre de ce lot, à traiter par l'intégrateur) :
   le binaire enfile le focus **à l'entrée du niveau 2** (`004e7784`), avant
   l'attente de 1000 ms et avant la première réplique, alors que le client
   l'applique à l'ouverture de `SecondScreen` (`hud.rs:509`, image où le
   dialogue paraît). C'est la seule explication non encore écartée de
   « la caméra bouge avec le dialogue ».

## Modification (localisée, `village.rs` seul)

- `Projection::focus_story_actor` (l. ~1350) : la formule de l'ancre sort dans
  l'associée `Projection::focus_anchor([x, y], zoom)` ; aucun changement de
  comportement (mêmes coordonnées, même `Pan::new`, même journal stderr) ;
  commentaires portant les adresses du pas de file (`004e7864`, `004e8604`).
- Test ajouté `the_focus_anchor_lifts_the_actor_by_a_quarter_of_the_view` :
  zoom 1 → `(812,5 ; 1080)`, zoom 1,884 → `y = 1240 − 160 / 1,884`, aucun zoom
  → `None` (le binaire divise par `DAT_019ac320`).


## 2ᵉ passe — retour fluide sur Sid (consigne du propriétaire)

`004e8604` (`006f3dfc(file, 0)`) écrit bien l'ancre (008699d4), mais le retour
de la vue passe par le suivi `00869bcc` (facteur 0,4, seuil 50 des appels de
navigation `0050c79c` / `0050ce44`) : la vue **glisse** au lieu de sauter.

- `Pan::glide(target, now)` : part du centre courant, arrive sur la cible en
  `MOVE` ms (008699fc) et s'y pose définitivement (`landing`). `Pan::new`
  (copie immédiate 008699d4) reste pour l'aller sur Manny.
- `focus_story_actor` : glissement quand `self.pan` est déjà posé et que
  l'acteur est 0 (le pas de sortie) ; saut sinon.
- `update_camera` : le `pan` est échantillonné même sans aperçu d'habitat —
  sans quoi le glissement n'aurait jamais avancé après le dialogue.
- Test `the_return_to_sid_glides_and_lands_on_the_actor` (0 → 50 → 100, puis
  100 à 4000 ms ; saut de l'aller inchangé ; cible identique = aucun
  glissement). `cargo test --locked -p reborn-app loading::village` : 63
  réussis ; `-p reborn-app` : 136 réussis.

Critère `actor == 0` : c'est le numéro du pas de sortie `006f3dfc(0)` de
`004e8604`, pas une valeur inventée — mais le distinguo « saut à l'aller,
glissement au retour » reste à confirmer sur capture (UNKNOWN U043).

## Vérifications

- `cargo test --locked -p reborn-app loading::village` : **62 réussis**, dont
  le nouveau test. Aucun autre test touché.
- `./dev check` : voir le rapport de fin de lot (une seule exécution).
- Aucun essai graphique (pas de Xvfb ici) : le propriétaire juge à l'écran.

## Entrées `UNKNOWNS` à ajouter (fichier hors périmètre)

- U043 — V7 : `00499958` recentre l'ancre sur l'acteur (`0x499a60`) et le
  client le reproduit ; le propriétaire constate pourtant que la caméra ne doit
  pas bouger pendant le dialogue Sid / Manny. Contradiction entre le binaire et
  l'essai du 30 décembre : aucune capture privée de l'original pour trancher.
  Suspecter d'abord l'instant du focus (`004e7784`, à l'entrée du niveau 2,
  avant l'attente de 1000 ms) contre l'ouverture de `SecondScreen` dans
  `hud.rs`.
- U044 — le zoom lu par `00499958` est `DAT_019ac320` (variable globale) et
  non celui de la scène : à cet instant les deux coïncident sur le cache du
  propriétaire, non prouvé pour les autres profils.

## Commandes

```bash
cargo test --locked -p reborn-app loading::village
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
