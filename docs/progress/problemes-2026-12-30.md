> **Liste remplacée** par [problemes-ouverts.md](problemes-ouverts.md) (liste unique, sans distinction de date). Page gardée pour l'historique.

# Problèmes signalés par le propriétaire — 30 décembre 2026 (essai du soir)

Liste consolidée de ce qui reste à corriger, telle que le propriétaire l'a
formulée. Chaque ligne est un problème constaté à l'écran sur la version
courante. À transformer en écarts + lots.

## Déjà suivis dans `ecarts-tutoriel.md`

1. ~~**V4** — l'ombre au sol des oiseaux manque.~~ **clos** (lot `v2-ombres-3`, validé le 31 décembre).
2. **B4** — le fond derrière la boutique ne correspond pas. **→ confié à Codex.**
3. **B7** — la croix de fermeture de la boutique est incorrecte. **→ confié à Codex.**
4. ~~**H3** — impossible de déplacer l'habitat pendant le tutoriel.~~ **bon (lot `codex-deplacement-batiments`).**
5. **V5** — la barre supérieure du HUD : agencement et contenu.

## Nouveaux points (30 décembre, soir)

### Montée de niveau et HUD

6. ~~**Écran de montée de niveau** : il ne couvre pas toute la fenêtre, et les
   **étoiles bleues d'XP animées** sont absentes.~~ **clos** (montée de niveau : panneau et étoiles bleues).
7. ~~**Visibilité du HUD** : ne pas afficher le HUD **avant l'ouverture de la
   boutique** au début du tutoriel, ni **quand Sid demande d'appuyer sur
   l'habitat** avant l'achat de l'ami du paresseux. (Précision de V5, qui
   demandait la barre dès le niveau 1 : la visibilité suit l'**étape du
   tutoriel**, pas le niveau.)~~ **clos** (visibilité du HUD).
8. **Barre du haut** : il manque énormément d'éléments et l'agencement reste
   faux (cf. U052, avatar à étirer aux bounds).

### Dialogue de Sid et suite du tutoriel

9. ~~**Flèches vertes parasites** dans le dialogue de Sid~~ **fermé le 1er janvier 2027**.
10. ~~**Flèche orange manquante** (flèche orange qui dit d'appuyer sur la bulle de quête)~~ **fermé le 1er janvier 2027**.
11. ~~**Sid immobile et debout** après le dialogue Manny ↔ Sid : il est immobile
    mais garde son **animation de marche**.~~ **clos** (essai du propriétaire,
    1er janvier 2027).
12. **Onglet de quête** : il doit afficher **« 1 »** et non 0 à ce moment-là
    (une quête est disponible).
13. **Fenêtre de dialogue de Sid** (« Viens qu'on connecte nos cerveaux… ») :
    **mal positionnée**, elle doit être plus **haut**.
14. **Clic sur la bulle de quête pendant ce dialogue** : il doit fonctionner ;
    aujourd'hui le clic ferme seulement la fenêtre de dialogue, sans rien faire
    d'autre.
15. **Fenêtre bleue « vie de famille »** : pas assez grande, et le fond doit être
    **un peu grisé** à ce moment-là.
16. **Onglet de quête** : il manque l'indice « *Each family is composed…* » qui
    arrive en **glissant**.

### Guidage vers l'habitat et achat du bébé

17. ~~**Après GO** : la caméra va bien sur l'habitat des paresseux, mais il manque
    la **flèche orange** qui pointe l'habitat et indique qu'il faut cliquer.~~ **clos** (flèche orange sur l'habitat).
18. ~~**Nom du bébé** : au clic sur l'habitat s'affiche `ani_sloth` au lieu du nom
    localisé (« Bébé paresseux »).~~ **clos** (nom localisé du bébé).
19. ~~**Nurserie** : interface, boutons, fond, flèche sur l'œuf, un seul nid,
    « instant finish » 1 gland.~~ **clos** (essai du 31 décembre : la nurserie
    est bonne).

### Dialogue Manny ↔ Sid (après le niveau 2)

20. **Manny et Sid sont du mauvais côté** de l'écran et **pas assez gros**.

### Boutique

21. ~~**Police des libellés de catégories** (Nouveautés, Animaux, Décorations…) : ce n'est pas la bonne.~~ **corrigé (1er janvier 2027).**
22. ~~**43 animaux débloquables** dans l'APK Waydroid du propriétaire contre
    **41** chez nous.~~ **clos** (essai du 31 décembre : ce n'est plus un
    problème).

### Village

23. ~~**Attraction présente dès le début** : elle possède aussi son **timer de
    récolte** ; il faut l'initialiser et permettre la récolte au bout d'un
    moment, **avec la pastille**.~~ **clos** (timer de l'attraction).
24. ~~**Décorations** censées **booster en pourcentage** attractions et animaux :
    aucun pourcentage visible, aucune répercussion sur le **rendement des
    paresseux**.~~ **corrigé** (lot `decorations-bonus` : bonus cumulé appliqué
    au rendement, `+54` pour 50 avec 9 %). L'affichage d'un « +X % » à l'écran
    n'est **pas** un problème attendu.

### Démarrage

25. ~~**Barre de chargement et son texte trop petits** au lancement du jeu :
    l'écran de chargement (barre de progression + bandeau de texte) n'est pas
    à la taille de l'original.~~ **clos** (chargement (taille, police, logo)).
### Village

26. ~~**Pastille de récolte des animaux et des attractions trop basse** : la
    pastille (production prête) ne se pose pas à la bonne hauteur au-dessus de
    l'animal ou de l'attraction.~~ **clos** (essai du propriétaire, 1er janvier
    2027).

### Codex

- **Renommage du village** — panneau 0x33, lot partiellement intégré (cadre,
  saisie pré-remplie, titre dans la barre). Suite **confiée à Codex** (voir
  `problemes-codex.md` §5).
