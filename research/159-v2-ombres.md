# 159 · V2 oiseaux — ombre au sol (V4) : rien d'établi

- **Le dessin du Critter `00713b44` n'est pas dans le dump** `~/tmp/reborn-exports/all.txt`
  (20 233 fonctions, 0x3a5070 → 0x8fffec) : trou entre `00713724` et `00713e80`, et
  `grep 713b44` sur `all.txt` ne renvoie **aucune** ligne, ni fiche ni appelant.
  Idem `00713788` (déplacement) et `00713e40` (clé) : les trois adresses du lot sont
  dans ce même trou, donc `cases.py --addr` répond « aucune fonction à 0x00713b44 ».
- **Aucune chaîne `shadow` ni `ombre`** dans le binaire (`cases.py --str shadow` : 0 fiche) ;
  `resumes.py --query ombre` ne remonte que des faux positifs (« de nombreux »).
  Aucune planche d'ombre générique n'est donc identifiable par nom.
- **Conclusion : l'ombre des oiseaux n'est pas établie.** Aucun second dessin, aucune frame,
  aucun écart vertical, aucune échelle, aucun ordre de dessin n'a de source : **rien n'est codé**
  (`crates/reborn-app/src/loading/birds.rs` inchangé, le vol reste celui validé en V2).
- **Seule voie restante** : Ghidra sur `/tmp/ghidra_proj_shop` (`-noanalysis`, `-readOnly`,
  verrou exclusif) avec `DecompNew.java` sur une **copie jetable** du projet pour sortir
  `00713b44` et sa boucle de dessin, puis relire s'il y a un appel de dessin supplémentaire
  (sprite à plat sous l'oiseau) ou seulement la frame de `58_002`.
- **À ne pas inventer** : si la fonction ne contient qu'un seul appel de dessin, la réponse est
  « le binaire ne dessine pas d'ombre » et l'écart V4 se traite en décision produit, pas en code.
