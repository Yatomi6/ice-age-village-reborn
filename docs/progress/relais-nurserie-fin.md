# Nurserie du guide 6 après confirmation

[Relevé 229](../../research/229-nurserie-fin.md). P3/7 valide le premier nid en mémoire une seule fois. P30 lit désormais son état 5 pour la frame 3 et Button_Place. P3/6 reste filtré. La pose suivante et l’écriture sur disque restent hors de cette validation.

## U039 à compléter

- 00672b88 débite la devise 1 par 008085cc. Le minimum de 1 gland précède le plafond et deux annulations. La prévisualisation conserve la branche gratuite de P3 avec MainWait_Button. Relever 0081de64 (+17, +c, +15, UI+4c0 puis +35d), UI+a31 et +ab9 à la demande et au rappel. Décoder également la durée +ec du modèle et le plafond 004929b8(0x25). Tant que la durée manque, le départ du nid reste inchangé.
- Sid. Deux clés FR TutorialsTutorial_Quest_Breeding1_Expand_Button et TutorialsTutorial_Quest_Breeding1_Breed_Menu_Button, aucune référence littérale trouvée dans le dump. Le saut à 006fa854 utilise 11 entrées à 016731e0. La cinquième mène à 006fa868 puis 006f87e0 (flèche). Suivre 006fa5e8 puis les deux appels à 006c6428 en 006fa640 et 006fa6ac pour vérifier si la quête fournit un dialogue indirect. Aucun déclencheur P55 prouvé.

## Vérification

153 tests réussis, 3 ignorés dans loading. Sonde graphique privée réussie avec achat à 1000 pièces, solde 2000, refus, confirmation, second clic sans nouvelle validation ni variation des glands. Comparaison visuelle et essai propriétaire restent ouverts.

```bash
bash tools/agent.sh env cargo test --locked -p reborn-app loading::
bash tools/agent.sh env env REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 cargo test --locked -p reborn-app probe_nursery -- --ignored --nocapture
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

## Reprise après essai du fond et de la sortie

Cette reprise remplace le blocage de la pose décrit en tête de fiche. [Sources](../../research/229-nurserie-fin.md). P30 applique le bit horizontal de la ligne 0. Le clic sur la fiche 5 au moins 450 ms après validation libère le premier nid en mémoire, émet 11 et ferme P30. Le profil market prévisualise ensuite, quand Breeding1 est terminée, les deux consignes P0 de Sid sur les pièces et les glands. Un relâchement par consigne. Le marqueur suivant peut ensuite être calculé.

La sonde privée ci-dessus accepte Breeding1 avant P6 et teste le parcours jusqu'au retour sans consigne. Dessin du nid prêt en 1280 × 720, clics et dialogues en 960 × 640. 154 tests loading réussis, 3 ignorés, sonde isolée réussie. Comparaison visuelle propriétaire encore nécessaire.

U039 reste ouvert pour l'animation P54, le rendu du bébé dans le monde, le panneau de récompense P9, le relevé de l'option 16 et le prix. Dans market, le passage aux consignes simule la fermeture de P9 avec cette option active. Aucun gain ajouté. Les deux consignes de devises sont postérieures à la pose. Aucune réplique supplémentaire prouvée avant la pose. Aucune sauvegarde disque.

## Reprise après essai du bouton de finition et de l’éclosion

Cette reprise remplace les mentions antérieures de gratuité et de saut de P54. Voir le [relevé 229](../../research/229-nurserie-fin.md). Le profil market utilise la branche payante demandée. Les deux soldes affichés tiennent compte de la finition dans P0 et P30, sans écriture sur disque. Le premier nid affiche son délai d’incubation puis son délai de départ. Le bouton de pose ouvre P54, le premier geste ample sur l’œuf démarre l’éclosion. L’événement 11 et les consignes de Sid attendent la fin de P54.

155 tests loading réussis, 3 ignorés. La sonde graphique privée ci-dessus passe avec le prix de 1, une seconde pression sans nouveau débit, la quête en attente à l’ouverture de P54, le geste simulé, l’éclosion et les consignes. Pour P54 le cache P55 ne contient pas /40. Le lecteur utilise les fichiers locaux 40.pak_001.bin et textures/40.pak_001.png de ~/iav-extracted, sans modifier ce cache.

U039 reste ouvert pour le contrôle visuel, le réglage exact du geste (intersection de la trajectoire, temporisation), la jauge et les effets de récompense P54, les sons, le bébé dans le monde, le traitement après expiration du délai de départ, P9 et la persistance. Les prédicats du profil appareil restent à confirmer pour la gratuité et l’option 16.

## Reprise après contrôle des soldes et de la sortie de P54

[Relevé et adresses](../../research/229-nurserie-fin.md). P11 crédite 60 pièces et 1 gland. La sonde passe explicitement au niveau 2, vérifie 20 → 21 → 20, l'achat du bébé, les pièces gagnées par frottement, le nid vide avant validation de Breeding1, puis la fin des compteurs et l'ouverture et la fermeture de P2. Le test avec cache passe, ainsi que 155 tests loading hors cache (3 ignorés).

La fiche 31 utilise maintenant 1_005 palette 1. P54 peint la jauge et les gains de pièces. La fin libère le nid, crédite le gain et attend les délais de 0070bd80 et la durée de l'effet avant les événements 11 et 12. Les deux consignes de devise ne sont plus lancées à la sortie de P54.

U039 reste ouvert pour la comparaison sur appareil, la représentation du bébé et de son arrivée dans le village (chronométrée seulement), les sons, le contenu de P2 au-delà du décor, du titre, de la description et de Continuer (portrait familial, détail du bonus et partage). P9 et son événement 21 restent à traiter avant de réactiver les consignes sur les devises. Solde de prévisualisation uniquement, pas de sauvegarde.

## Reprise après contrôle de la taille de famille

Cette correction remplace la déduction précédente de quatre membres dès le premier bébé. [Sources](../../research/229-nurserie-fin.md). Deux adultes sont présents à la première adoption. P54 progresse spontanément, une traversée de la zone accélère même si les deux extrémités du geste sont extérieures. Capture privée vérifiée sans les traits périodiques de la jauge. Premier bébé → trois membres, événement 11, fin de Breeding1 et récompense P9, puis OK et les consignes sur les devises du profil market. P2 et l’événement 12 sont réservés au quatrième membre.

La sonde privée vérifie le délai sans geste, la progression accélérée, les gains et le passage au panneau de récompense puis les deux relâchements. Le quatrième membre est testé au niveau de la transition seulement. 156 tests loading réussis, 3 ignorés.

U039 reste ouvert pour le rendu de l’arrivée dans le village, les sons, la comparaison de sensibilité, le second bébé jouable et la finition des panneaux. P9 montre les montants de base de la quête sans les icônes de gains, la branche publicitaire ni les multiplicateurs spéciaux. Palette 1 reprise pour les libellés sur fond blanc, correspondance P9 à confirmer. Les gains sont en mémoire.
