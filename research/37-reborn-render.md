# R2 — Composition d’un écran

La bibliothèque emprunte les en-têtes BSPRITE décodés et les métriques du client.
Le client conserve les textures, décode la langue et le JSON et injecte le temps
écoulé depuis le début de chaque animation ou transition. Aucun accès disque,
réseau, GPU ou horloge dans la crate.

## Exemple côté client

```rust
use reborn_render::{compose, Align, Content, Draw, Font, Hud, Item, Transition, Viewport};

fn label(font: &Font<'_>, value: &str, window: [u32; 2], elapsed: u64) -> Option<Vec<Draw>> {
    let view = Viewport::hud(window)?;
    let mut label = Item::new(Content::Text(font, value, Align::Center),
                              Hud::Goals.rect().center());
    label.effect = Transition::PANEL.sample(elapsed, true);
    Some(compose(view, &[label]))
}
```

Le centrage porte sur l’axe horizontal. L’ordonnée désigne le stylo de la
première ligne. Fournir des coordonnées finies et des échelles positives.
Appliquer le même effet à tous les éléments d’un panneau. Dessiner dans
l’ordre retourné. Le rectangle source reste en pixels de texture. Le rectangle
destination est en pixels fenêtre, dimensions déjà permutées pour le quart
de tour. Les flags internes conservent les réflexions X et Y (1 et 2),
le quart de tour horaire (4) et le bit 8 de sens inconnu.

## Correspondances et confiance

- [I1 et D2](30-interface-1to1.md), §5 et §11. Cinq boîtes fixes mesurées
  à ±2 px sur 938 × 522, confiance moyenne. Projection indépendante par axe.
  La barre garde sa boîte mesurée. Les bulles mobiles dépendent de la caméra.
  Le client peut choisir un autre repère avec Viewport::new. Fondu quadratique
  et glissement de 40 pixels de référence sur 220 ms issus de D2, confiance
  faible pour le jeu d’origine. Durée et déplacement paramétrables.
- [F1 et F2](25-glyph-mapping.md). Passer à Font::new la liste mapping
  décodée du schéma 1, les avances par frame, l’avance de secours et la
  hauteur de ligne. Première frame valide à partir de 2, caractère exact
  puis fold_char. Sans table, repli ASCII de reborn-formats. Les espaces
  et caractères absents avancent sans dessin. La correction séquentielle
  au-delà de 1023 suit compose_frame uniquement pour les polices. Confiance
  élevée sur les indices, variable selon les affectations Unicode.
- [R1](32-rendu-animations.md). Timeline et module_placement portent les
  règles de durée et de placement. Inclure le facteur sprite dans Item.scale.
  Les poses sans cible consomment leur temps. Les clés signées fournies par
  le client sont triées par calque puis profondeur, insertion avant les égaux.
  Confiance élevée pour l’ordre interne, ordre entre calques à fournir.
  La clé du village se calcule avant projection. Le client choisit tick_ms.

## Limites

Seuls les modules Image valides produisent des commandes. Plages invalides,
animations absentes et sources débordantes sont ignorées. Les primitives
vectorielles, palettes, les remappages dynamiques, la mise en forme arabe
et le filtrage restent hors périmètre. La conversion de la clé magenta
relève du chargement des textures. Les positions des autres écrans, les
métriques exactes et les durées natives restent à mesurer. La comparaison
visuelle demande l’intégration du consommateur dans reborn-app.
