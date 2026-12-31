# Consigne · lot `hud-barre-superieure-3` — capturer NOTRE barre, puis corriger

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-superieure-2.md` (7 lignes) et
`research/247-hud-barre-superieure-2.md` (7 lignes).

## Où en est le problème

Le lot -2 a découvert que les captures client précédentes **ne montraient aucune
barre** : elles étaient prises pendant « clique l'habitat » (`Stage::Animal`),
où `bar_visible(stage)` masque la barre. La concordance « 0 u » du lot -1 venait
donc de la **table**, pas d'une image. C'est le trou de six lots — et pourquoi
le propriétaire dit « ça n'a toujours rien à voir ».

Le lot -2 a aussi décrit la **référence zone par zone** (`research/247`) :
plaque bleue très arrondie avec **étoile bleu clair + chiffre « 2 »** et le
titre **« Ice Age Village »** blanc à contour bleu foncé ; **disque d'avatar à
anneau blanc** ; deux **pilules bleues à dégradé** (pièce dorée + « 3,060 » +
bouton **« + » rond vert**, noisette + « 21 » + second « + ») ; **ombre portée**
sous plaque et pilules.

Et l'écart sourcé : la peinture de la barre n'écrit **que** les deux montants
59/60 — **rien n'écrit le titre ni le chiffre de niveau**.

## Ce qu'il faut faire

1. **Obtenir une image de notre barre au bon moment.** Deux voies, choisis la
   plus simple :
   - **test hors écran** (le modèle existe : `level_up_capture` /
     `demarrage_capture` dans `level_up.rs` / `ecran_demarrage.rs`) : construire
     le HUD à un `Stage` où `bar_visible` est vrai (`AnimalUpdate`,
     `AnimalDelay`, `Exhausted`, niveau 2), dessiner, écrire le PNG via
     `REBORN_TEST_CAPTURE` — c'est le chemin fiable, sans jouer ;
   - ou lancer le jeu sur l'écran virtuel et **jouer jusqu'après l'achat du
     bébé** (`Stage::Exhausted`) avant de capturer.
2. **Comparer la bande à la référence** `screenshot-2026-12-30_22-48-26-waydroid.png`
   (1455 × 110) : tableau `zone → référence → chez nous → écart px` pour la
   plaque, l'étoile + chiffre de niveau, le **titre**, l'avatar, les deux
   pilules (pièce/noisette, les deux montants, les boutons « + »), l'**ombre
   portée**.
3. **Trancher le titre et le chiffre de niveau** : sont-ils cuits dans l'art de
   `24_004` 269 / 1, ou manque-t-il une **couche texte** (clé `.LANG`, police,
   position) ? Compare l'image à la frame : si la plaque de notre barre porte
   déjà « Ice Age Village », c'est que le texte est dans l'art ; sinon trouve la
   source du texte et ajoute-la.
4. **Corriger** ce que la comparaison montre, chaque valeur avec sa provenance
   (« mesure, ± n px ») et un test déterministe.

⚠️ Ne casse pas : la barre absente avant la boutique et pendant « clique
l'habitat », le panneau 0xb par-dessus P0, la réplique de Sid, la marche, la
caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/248-hud-barre-superieure-3.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "bar_visible\|BAR_ROWS\|bar_position\|bar_amount_center" crates/reborn-app/src/loading/hud.rs | head
grep -n "level_up_capture\|REBORN_TEST_CAPTURE" crates/reborn-app/src/loading/*.rs | head
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/248-hud-barre-superieure-3.md`,
`docs/progress/relais-hud-barre-superieure-3.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
