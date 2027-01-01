# Prompt Codex — menu de debug : refonte **futuriste** et ergonomique (v5)

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-menu-debug.md` et
`crates/reborn-app/src/debug_menu.rs` (+ `debug_paint` dans
`crates/reborn-app/src/loading.rs`).

## Le constat (encore une fois)

Le lot 4 (`fed525d`) a la bonne palette et de bonnes métriques, mais **le rendu
ne convainc pas** : la fenêtre de jeu tient dans un petit coin, le panneau reste
terne, les polices sont petites et floues, les contrôles sont des tirs de `-` /
`+` minuscules, et l'ensemble ne donne ni l'impression d'un outil **moderne**
ni de quelque chose d'**agréable à utiliser**. Capture de l'état actuel :
`/tmp/dbg11.png` (hors dépôt).

**Objectif : un panneau HUD/sci-fi, lumineux et lisible, avant tout
ergonomique.** Pas un panneau de réglages plat : quelque chose qui donne
l'impression d'un instrument, avec de grosses cibles, des libellés nets et une
hiérarchie de l'information évidente.

## Direction artistique — « HUD néon » (à appliquer strictement)

**Surface et lumière**

- fond : panneau **verre** translucide (`#080C12` à ~78-84 %), léger dégradé
  vertical (plus clair en haut) ;
- **bordure néon 1 px** cyan très clair (`rgba(34, 211, 238, .45)`) avec un
  **halo** (dégradé de transparence autour), plus des **équerres** aux quatre
  coins (4 petits traits cyan de 10 px) ;
- motif discret : grille fine ou lignes diagonales à ~4 % de blanc, et un
  « verre » clair en haut (bande de 1 px à 8 % blanc) ;
- **palette** : accent primaire **cyan `#22D3EE`**, secondaire **violet
  `#A78BFA`**, succès **émeraude `#34D399`**, attention **ambre `#FBBF24`**,
  erreur **rose `#FB7185`**, texte `#E6F1FF`, secondaire `#8A9BB0` ;
- **glow** : une ligne active / un onglet actif / une valeur modifiée portent un
  halo cyan de 2-3 passes.

**Typographie (netteté obligatoire)**

- charger la **police système monospace** (déjà listée dans `loading.rs`,
  `DejaVuSansMono.ttf` et ses chemins) via la police macroquad, avec **repli sur
  la police du jeu** si absente ; rendu **net** (taille entière, pas de
  sous-pixel) ; le texte doit être **plus gros** qu'aujourd'hui :
  - titre 22 en capitales (ex. `DEBUG // OVERLAY`),
  - sections 11 capitales espacées (`+2`),
  - libellés de ligne 15,
  - **valeurs 16 en gras tabulaire**, alignées à droite ;
- chiffres tabulaires, unités en texte secondaire.

**Structure** (ergonomie d'abord)

- **Rail vertical à gauche** (largeur ~120) : un onglet par ligne avec une
  **icône** dessinée en traits (roues, temps, caisse…), le libellé et une barre
  lumineuse pour l'onglet actif. Plus de barre d'onglets horizontale.
- **En-tête** : `DEBUG // vX` à gauche, l'**horloge** au centre sous forme de
  **barre de temps** (piste fine, curseur, valeur `2027-01-01 17:57 UTC`), et à
  droite les **pastilles d'état** (gelé = bleu, ×N = ambre, +avance = vert,
  modifié = violet), codées par couleur et lisibles en un coup d'œil ;
- **Corps** : une **colonne unique** de cartes (une par section : Porte-monnaie,
  Temps, Progression…), cartes en `#0F1620` à bord fin, titres de section en
  haut de carte ;
- **Pied** : barre d'aide à gauche (description de la ligne sélectionnée) et à
  droite les **touches** en capsules.

**Contrôles (gros et lisibles)

- **Barres et pas à pas** : chaque valeur réglable en **slider horizontal**
  (piste 4 px, curseur rond 12 px, graduations) pour les multiplicateurs
  (×1 ×2 ×10 ×60, ÷1…÷100) et **stepper** carré 28×28 pour les ressources et le
  niveau ; jamais de `-` / `+` en caractères de 8 px ;
- **interrupteur** (toggle) pour le gel et les booléens ;
- **champ** = boîte 32 de haut, fond `#060A10`, bord accent au focus, curseur
  clignotant, unité à côté ;
- **boutons d'action** : pleine largeur ou capsule, avec icône + libellé
  (`↺ Réinitialiser`, `⤓ Capture PNG`, `▶ Sauter le tuto`) ;
- **hit-box min 28 px** partout, états `survol` (fond +10 %), `appuyé` (enfoncé
  1 px + glow), `focus` (liseré cyan), `désactivé` (opacité 45 %) ;
- curseur main au survol d'un contrôle.

**Micro-animations** : ouverture en fondu + léger slide (120 ms), halo qui
« respire » sur l'élément actif (période 2 s), curseur de saisie clignotant.

**QoL à conserver et compléter**

- déplacement du panneau par l'en-tête (glisser), double-clic = recentrer ;
- recherche `/` (filtre les lignes de l'onglet courant, champ visible) ;
- préréglages, `Ctrl+C`, `?` (fenêtre d'aide), `[Réinitialiser]`, `1`…`5`,
  flèches, `Tab`, `Entrée`, `Échap`, molette ;
- **rien** sans `REBORN_DEBUG_MENU` : panneau absent, `F1` sans effet, aucun
  clic ni touche volés panneau fermé ;
- tout est **session seulement**.

## Ce qu'il faut livrer

- `docs/progress/relais-menu-debug.md` mis à jour (palette, structure, métriques,
  captures) ;
- l'implémentation (helpers de tracé : halo, dégradé, coins, sliders, toggles) ;
- **tests** inchangés (hit-tests, clavier, préréglages) + tests de géométrie
  (aucune ligne hors du panneau, pas de chevauchement, hit-box ≥ 28) ;
- **deux captures** (1280×720 et 1920×1080) : onglet *Ressources* et onglet
  *Temps* avec un réglage actif (halo visible).

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=open ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : les réglages sont des outils ; une règle du jeu
  manquante va dans `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, panneau de debug et son horloge).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
