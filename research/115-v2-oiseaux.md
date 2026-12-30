# 115 — V2, recherche du vol ambiant

## Carte

Dans le cache de prévisualisation, le comptage des noms par préfixe
(`grep -Eio '[a-z]+_\w+' amz/start.data | cut -d_ -f1 | sort | uniq -c`)
donne 676 occurrences env, 76 ld, 6 deco et 1 fun. Les sept noms env
désignent route, rocher et arbres. Aucun spe ou fau. Ce comptage de mots
ne mesure pas le nombre de placements.

Dans `strings tables/21_001.bin`, parmi les chaînes commençant par
env_, spe_ ou fau_, le seul nom contenant bird est `env_footprintbird`,
voisin des empreintes d'ours et de cheval. Absent de la carte, il n'a
aucune citation littérale dans les 20 233 fonctions du dump. Cela laisse
ouverts les accès par indice et les animations intégrées à un autre décor.

## Deux pistes à distinguer

- `ani_littlebird` mène à 008c4fa0 (all.txt, ligne 763030). Ses trois
  appelants directs 008aec8c, 008c3e10 et 008c438c mentionnent tous
  FlyingAnimals. En 008c3e10, le premier argument transmis ligne 762420
  est le nœud Event auquel la fonction vient d'ajouter un type d'animal
  et un nom de classement. Cette référence établit une cible d'événement.
  Elle ne situe aucun sprite sur la carte.
- La seule réponse à « trajectoire », 00717a10, initialise position
  (+30/+34), vitesse (+38/+3c) et type (+48), offsets hexadécimaux.
  Son seul appel direct (418120) vient de 006a2104. L'ajout qui suit
  avance la fin de huit octets, ou appelle 006a64f0 si la capacité est
  atteinte. Le pointeur de base est typé float*, donc les indices
  21c/21e/220 correspondent à +870/+878/+880. Dans 006a3608, une branche
  testant la liste vide écrit +b36 sous conditions. La branche opposée sur +b37 appelle 006a2104 si le total reste sous le seuil +a98 et le compteur +aa0 est négatif (419189). Cette fonction
  d'actualisation gère la musique de Kung-Fu Scrat et les effets des
  piranhas. 006a4980 appelle 006a4f2c (419610, 419617), qui parcourt
  ces pointeurs et appelle 00717ec0 sur chacun. Cette dernière délègue
  au visuel +8 après tests d'état. La boucle ne démontre aucun déplacement
  d'oiseaux dans le village.

## Dessin

Selon [91](91-couches.md), la liste 0 est parcourue via +100 avec appel
du slot +60. Pour les classes connues, village.rs traduit +284 dans
`map_priority`. [113](113-v1-collision.md) décrit la réinsertion 0073b768
quand la clé +274 change. `draw_order` trie les clés courantes.
Aucun des chemins ci-dessus ne relie un oiseau à cette liste, à un slot
+a8 fournissant sa clé ou à une passe indépendante. La priorité des arbres
ne peut donc pas servir de valeur de repli.

Prochaine preuve utile : identifier dans les ressources graphiques un
couple sprite/animation, puis retrouver son chargement numérique et suivre
son propriétaire jusqu'aux appels de mise à jour et de dessin.
