# 103 — P19, audit des preuves du lot boutique-cartes

## B1 — Retrait de l’affectation aux fiches 84 à 89

La [note 92](92-boutique.md) identifie un lecteur conditionné par la
visibilité de la fiche 173. La [note 95](95-boutique-cartes.md) lui attribue
aussi les fiches 84 à 89 sur la base de leurs dimensions et de leur parent
commun. Elle ne montre aucun appel de ce lecteur pour ces six fiches.

Dans `Market::load`, les contrôles sur les fiches 84 à 89 portent sur leur
structure et leurs dimensions. Ils ne vérifient ni leur visibilité ni leur
lien avec une catégorie. Dans `Market::draw`, l’addition de 84 à l’indice
du vecteur impose cette correspondance. La boucle ignore la sélection,
et `let _ = self.selected` écarte explicitement l’indice calculé. Les tests
du module `shop` vérifient des listes fixes sans charger de panneau.

Autre limite du diagnostic, `tutorial_categories()` passe systématiquement
`true` à `active_categories`. Ce paramètre ne résulte d’aucune observation
du profil courant dans ce chemin Rust. La présence d’une offre selon la
[note 83](83-p19.md) ne démontre pas combien de libellés sont visibles.

Retirer la boucle et ses prérequis de chargement. Le contrôle existant
sur 173 sert aussi à la vérification des glyphes dans `Habitat`. L’audit
n’établit aucun placement de remplacement. Le rôle des fiches, la sélection
et le défilement restent ouverts.

## Limites des autres preuves

- B3. La [note 84](84-suite-dialogue.md) documente la variante de travail.
  La [note 90](90-prix.md) traite du prix. Aucun des deux constats
  n’identifie les lecteurs des soldes dans la barre de la [note 92](92-boutique.md).
- B5. La [note 90](90-prix.md) décrit le bouton au repos et sa zone
  d’appui. Elle ne donne aucune condition d’apparition du marqueur.
- B6. La [note 95](95-boutique-cartes.md) distingue le chemin filtré du
  tutoriel du cas général. Le rappel hors filtre ne prouve pas qu’un appui
  du tutoriel atteigne le verso.

Audit documentaire et lecture du Rust uniquement. Aucune nouvelle observation
du binaire, du profil ou du rendu. B2 hors périmètre.
