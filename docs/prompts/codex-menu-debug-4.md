# Prompt Codex — direction artistique du menu de debug (rendu moderne)

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-menu-debug.md` et
`crates/reborn-app/src/debug_menu.rs` (+ `debug_paint` dans
`crates/reborn-app/src/loading.rs`).

## Le constat

Le panneau de debug (lot `codex-menu-debug-3`, `476d9c1`) a bien la grille, les
onglets, les états et le clavier — mais **l'aspect reste daté** : palette
bleu-gris terne, bordure de 1 px, boutons textuels `−  +  0`, footer en texte
brut `[Haut/Bas] ligne [Gauche/Droite] valeur…`, compteur `1/5`, pas de vraie
hiérarchie typographique, tout est serré. Capture de référence du rendu actuel :
`/tmp/dbg10.png` (hors dépôt).

**Objectif : le panneau doit ressembler à un outil de développement moderne**
(type panneau de réglages d'un éditeur ou d'une app récente), tout en restant
dans la fenêtre du jeu et lisible à 1280×720.

## Direction artistique à appliquer (strictement)

**Palette** (le panneau est sombre, le jeu reste visible derrière en
semi-transparent) :

| Rôle | Couleur |
|---|---|
| fond du panneau | `#0E1116` à ~92 % d'opacité |
| surface (ligne, carte) | `#161B22` |
| surface surélevée / survol | `#1C2430` |
| séparateur | `#232B36` |
| texte principal | `#E6EDF3` |
| texte secondaire | `#8B98A9` |
| accent (actif, focus) | `#4C8DFF` |
| valeur modifiée | `#D29922` |
| succès | `#3FB950` |
| erreur / désactivé | `#F85149` / `#5B6675` |

**Formes** : coins arrondis (rayon 10 dans l'espace 640), **ombre douce en deux
passes**, **contour intérieur** 1 px à ~6 % de blanc, **aucune** bordure
extérieure grasse. Séparateurs d'un 1 px `#232B36` (ou 8 % blanc).

**Espacement** : grille de 4 (8 / 12 / 16), padding intérieur 16, gouttière 12
entre colonnes, hauteur de ligne 32.

**Typographie** : trois niveaux nets — titre **18–20**, intertitre de section
**11 en capitales espacées**, corps **13–14**, chiffres alignés (tabulaire).
Charger une **police monospace système** lisible (par ex.
`/usr/share/fonts/…/DejaVuSansMono.ttf` ou la première trouvée dans une petite
liste de chemins système) et **repli sur la police du jeu** si absente ; aucun
asset propriétaire, aucune police dans le dépôt. Le contraste texte/fond doit
dépasser 4,5:1.

**Contrôles** :
- champs = **pilules** (fond `#0B0E13`, bord 1 px `#2B3644`, focus accent et
  liseré 2 px), valeur alignée à droite, unité à côté en texte secondaire ;
- boutons = **boutons icône ronds de 22** (`+`, `−`, `↺`, `…`) avec fond
  transparent, fond qui s'éclaircit au survol, **état appuyé** net, curseur
  main au survol ;
- **onglets** = barre segmentée (pilule de l'onglet actif en accent très
  sombre + soulignement accent), badge d'onglet modifié en pastille ;
- **`?`** et **`×`** en boutons icône, pas en texte ;
- **footer** : petit encadré discret (fond surface, coin arrondi) avec une
  **icône** et le texte d'aide, et les raccourcis présentés en **touches**
  (petites capsules `↑` `↓` `←` `→` `⏎` `Échap`) au lieu de `[Haut/Bas]`.

**Micro-animations** (légères) : fondu de 80 ms à l'ouverture/fermeture, hover
animé (couleur), curseur de saisie qui clignote.

## QoL à ajouter dans cette passe

- **Déplacer le panneau** par sa barre de titre (glisser), double-clic sur le
  titre le recentre ; position retenue en session seulement.
- **Pied de page contextuel** (déjà là) mais lisible : icône + phrases courtes.
- **Bandeau d'état** compact : `Horloge 2027-01-01 17:26 UTC · en marche ×1`
  avec des **puces colorées** pour gelé (bleu) / ×N (orange) / avance (vert).
- **Recherche** optionnelle : `/` filtre les lignes par libellé dans l'onglet
  courant (QoL si simple).
- Comportement inchangé : `REBORN_DEBUG_MENU`, `F1`, clavier (flèches, Tab,
  Entrée, Échap, `1`…`5`, Espace), molette, préréglages, `Ctrl+C`, `?` d'aide,
  `[réinitialiser]`, rien sans la variable, aucun clic ni touche volés panneau
  fermé.

## Ce qu'il faut livrer

- `docs/progress/relais-menu-debug.md` mis à jour (palette, métriques, QoL) ;
- l'implémentation (rendu + éventuels helpers de dessin arrondi/dégradé) ;
- **tests** : aucune ligne hors du panneau, pas de chevauchement calculé,
  hit-tests inchangés, comportement inchangé panneau fermé ; tests existants
  verts ;
- **deux captures** (1280×720 et 1920×1080) montrant l'onglet *Ressources* et
  l'onglet *Temps* avec un réglage actif.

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
  panneau de debug et son horloge).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
