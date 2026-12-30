# Niveau 2 · retour de P8 au village

[Sources et branches](../../research/186-tuto-guidage-niveau2.md). Tranche 1 ouverte.
Dans le profil neuf de Breeding1, GO ou croix ferme P8 et demande une fois
le pan vers le pivot du premier habitat, remonté d’une hauteur de module
à l’échelle de la scène. Aucun achat ni changement de compteur.
Aucune modification de focus_story_actor ou de FOCUS_LIFT.

## Zones à intégrer

- hud.rs, champ guide_habitat, initialisation, draw et release_at de P8.
- quest.rs, Panel::guides_first_family et test privé go_to_private_cache.
- village.rs, Pan et Projection::guide_to_habitat, test du centre à seuil nul.

## Entrées UNKNOWNS pour l’intégrateur

- U038 · Le profil neuf est reconnu par la commande de tâche 10 disponible.
  Reste à relier le drapeau 019b2630, 0073dae4, la famille +ec et les nids
  au cycle réel du tutoriel 6. Vérifier la notification qui fait avancer
  de 0 à 1 par 006f7114, le moment du pan et la flèche 006fab30.
  006fa474, 006fa7c4 et 006facac sont absentes du dump comme fonctions
  autonomes, contrôlées dans le binaire ARM64. Comparaison originale à faire.
- U010 · 006fad2c exige un clic sur la cible puis 006fad40 filtre P6 fiche 3.
  Décoder la sélection UI+710 et le P6 à deux adultes. companion.rs impose
  l’état 1 et reste hors lot. Ne pas réouvrir ce panneau pour l’achat du bébé.
  Vérifier les gardes 006704f8, 00670738 et la confirmation de 004e1838.
  Suivre 004e2368 vers P30 fiche 5, le choix du nid, le prix et 004e2fc8
  avant de construire Baby. Aucun appel client à adopt, aucune installation.

## Besoin dans reborn-core

Exposer l’état de la famille sélectionnée et les disponibilités de la nurserie.
Transmettre le résultat de l’adoption au journal du HUD après validation du prix.
Signaler l’installation sur transfert confirmé du bébé dans la famille.

## Contrôles et essai

- `bash tools/agent.sh env cargo test --locked -p reborn-app loading::` réussi, 123 tests et un ignoré.
- `bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh cargo test --locked -p reborn-app go_to_private_cache -- --ignored` réussi, anglais et français. P8 injecté, les deux clics
  sont testés séparément puis la projection est appelée avec le cache.
  Le test ne rejoue pas le démarrage ni le mouvement à l’écran.

Au niveau 2, accepter P24 et cliquer sur GO dans P8. Refaire le parcours
avec la croix. Vérifier le mouvement vers l’habitat du paresseux et l’absence
d’achat automatique. Essai propriétaire encore requis.

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
