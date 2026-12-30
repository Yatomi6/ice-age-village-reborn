# H1 — L'emplacement proposé pour l'habitat diffère

**Détail** : [97-pose-habitat.md](../../research/97-pose-habitat.md), [81-marche-placement.md](../../research/81-marche-placement.md), U034–U036.
**Fichier à modifier** : `crates/reborn-core/src/village.rs` (et `tutorial.rs` si la case de départ change).

## Ce qui est déjà fait (lot `pose-habitat`, fusionné)

- La chaîne décodée est rejouée : `004d68c0` / `00498d84` → `004da8c4` →
  `00531dc4` → `0065d4f0` ×2. Le cœur **suit le binaire** et rend **`(8, 3)`**,
  la même case avant et après le lot.
- Un cas limite corrigé : `market_anchor` rendait `None` quand aucune empreinte
  n'était libre du bit `0x400` ; `00531dc4` conserve alors l'origine bornée.
- `0065d37c` (masque `0x801`) n'appartient **pas** à la pose de l'habitat :
  son seul appelant est `006cc8b0` (circuit des personnages).

## Pistes ouvertes, par valeur

1. **U034** — `UI+0xa14` et `w20` (`004c45xx`) au démarrage d'un profil neuf :
   ils décident si le filtre de création de `004bba68` s'applique (seuil
   41/55/69/97). S'il s'applique, le mur en `(4,3)` et les routes ne sont pas
   créés et **la proposition devient `(4, 3)`**. C'est la piste la plus
   probable.
2. **U035** — `004c6014` (`00832a04`/`00832a34`) et le retour de `004ba74c`
   sur une sauvegarde neuve : un déverrouillage supplémentaire déplace la case.
3. **La caméra** — la case de départ passée par le client (`GRID.cell(CENTER)`)
   doit suivre `00497504` sur la caméra réelle : un décalage de caméra suffit à
   déplacer la proposition à algorithme identique.

⚠️ Ne « répare » pas l'algorithme pour coller à une valeur non prouvée.
