# Consigne · résumé d'un lot de fonctions décompilées

Tu reçois **un seul fichier** : un lot de fonctions extrait du dump de
`libiceage.so` (`/home/yatomi/tmp/reborn-exports/batches/lot-NNN.txt`), hors du
dépôt Git. Chaque bloc commence par :

```
===== FUN_004cff30 @ 0x004cff30 size=728
```

Tu écris **un seul fichier** : `/home/yatomi/tmp/reborn-exports/resumes/lot-NNN.json`.

## Travail demandé

Pour **chaque** bloc du lot, une ligne en français qui dit ce que fait la
fonction. Format strict :

```json
[
  {"addr": "0x004cff30", "resume": "remplit UI+0x10b0 avec les catégories de la boutique à afficher"},
  {"addr": "0x005f75ac", "resume": "compare deux identifiants d'élément"}
]
```

Règles :

1. **Une ligne par fonction, 6 à 20 mots**, en français, à l'infinitif.
2. Cite les **champs et tables** visibles dans le code (`UI+0x10b0`,
   `21_002`, `ani_sloth`) — c'est ce qui rend le résumé cherchable.
3. **N'invente rien** : si le corps est tronqué ou incompréhensible, écris
   `"résumé impossible : code tronqué"` ou `"rôle non établi"`. Ne devine pas
   un nom de panneau ou une intention.
4. Un résumé est une **piste**, jamais une preuve : il ne remplace ni la
   lecture de la branche ni `research/`.
5. N'ouvre aucun autre fichier, ne lance aucune commande, ne modifie rien
   d'autre. Une seule lecture, une seule écriture.
6. Vérifie que le JSON est valide et que **toutes** les adresses du lot y sont
   (même celles que tu ne comprends pas).
