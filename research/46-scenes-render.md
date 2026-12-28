# R5 — Scènes déclaratives et contrôle du rendu

Le module public `reborn_render::scenes` produit un plan de dessin en mémoire.
Le catalogue couvre 13 vues pour les 11 [fiches V4](../docs/archive/validation/README.md).
Le titre et le chargement sont séparés, comme les vues VIP et événements.
Le village inclut le HUD.

## Origine des données

| Fiche | Structure vérifiable dans le catalogue | Confiance |
|---|---|---|
| 01 | Logo, titre centré, invitation dessous, chargement et nouvel essai | Clés élevées, disposition qualitative |
| 02 | Terrain, barre, VIP, objectifs, boutique et badge | Boîtes de capture moyennes à ±2 px |
| 03 | Neuf catégories, exemple de ligne avec icône, nom, prix et actions | Catégories élevées, placement inconnu |
| 04 | États de quête, tâches, progression et récompense | Rôles documentés, ordre indicatif |
| 05 | Trois emplacements dont deux verrouillés dans le cas initial décrit | Exemple de profil neuf, aucun état de jeu lu |
| 06 et 07 | Exemple de collection à quatre animaux et exemple de succès avec progression | Structure des tables élevée, voir [30 §6](30-interface-1to1.md) |
| 08 | Aide et rubriques du menu | Regroupement de contrôle |
| 09 | Progression VIP, avantages, activités quotidiennes et communautaires | Rôles documentés, lien entre vues indicatif |
| 10 | Nom, six catégories de statut et social | Catégories documentées, accès depuis la barre indicatif |
| 11 | Quatre entrées de sélection par rôle | Périmètre de la fiche, disposition inconnue |

Seul le HUD emploie des boîtes mesurées, via `Hud::rect` dans le repère
938 × 522 de [30 §5](30-interface-1to1.md). Les autres vues utilisent le
partage égal des lignes et colonnes comme convention de visualisation.
Leurs proportions, couleurs et contours de focus ne sont pas des mesures.
Les exemples de listes montrent les rôles d'une entrée sans embarquer le
contenu des tables. Les identifiants techniques restent remplaçables.

## Utilisation

```rust
use reborn_render::{scenes::{Navigation, Screen}, Transition};

let mut nav = Navigation::new(Screen::Village.scene());
let action = nav.current_mut().click([30., 460.], [938, 522]).cloned();
if let Some(action) = action {
    nav.dispatch(action);
}
assert_eq!(nav.current().screen, Screen::Quests);
let svg = nav.current().to_svg();
nav.open(Screen::Collections.scene());
let frame = nav.to_svg(Transition::PANEL, 110);
```

- `Screen::ALL` énumère les contrôles. `Screen::layout()` rend un arbre
  modifiable. Remplacer les exemples avec les données du client puis appeler
  `Scene::new(screen, root)`. `Screen::scene()` compile directement l'exemple.
- `Node::Panel` superpose les enfants dans l'ordre déclaré. `Row` et
  `Column` distribuent les cellules. `at(rect)` recadre une cellule en
  coordonnées locales, avant de distribuer ses descendants. Les boîtes
  invalides ou vides disparaissent. `Scene::elements()` donne les primitives
  ordonnées et les rectangles de référence. Le client résout les clés de
  sprite et les libellés, puis peut construire ses propres `Item`.
- `focus()` indexe les éléments résolus. `cycle(false)` avance et
  `cycle(true)` recule en boucle. `activate()` consulte l'action courante.
  `click` projette les boîtes sur la fenêtre et privilégie le dernier bouton
  dessiné. Un bouton désactivé bloque ceux du dessous. Les décorations
  laissent passer les clics.
- `Navigation::dispatch` suit les liens du catalogue, traite le retour et
  délègue les commandes métier à l'appelant. `open` accepte toute scène,
  y compris les écrans ouverts par raccourci ou chargement externe.
  L'historique conserve le focus. Le client décide quand autoriser les
  entrées pendant une transition, car `current_mut` vise la destination
  dans sa position finale dès le changement.
- `layers` reçoit le temps écoulé depuis le dernier changement et une
  `Transition`. Le profil `PANEL` de [30 §11](30-interface-1to1.md)
  (220 ms, 40 px, confiance basse) est provisoire pour collections et
  succès. Aucun profil n'est imposé. Une durée nulle coupe immédiatement.
- `Scene::to_svg` et `Navigation::to_svg` indiquent le rôle, l'index,
  l'interactivité et le focus. Le balisage réutilise le formatage et
  l'échappement de [R4](42-rendu-svg.md). Les octets sont reproductibles.
  La police système du lecteur SVG peut modifier la rasterisation des
  libellés. Les atlas et glyphes réels restent du ressort de `scene_to_svg`.

## Validation restante

Mesurer les panneaux sur des captures appariées avant de remplacer les
dispositions proportionnelles. Contrôler ensuite les zones interactives,
le débordement des traductions et les durées sur le client. Les vues de
contrôle ne simulent ni achats, ni progression, ni mini-jeux.
