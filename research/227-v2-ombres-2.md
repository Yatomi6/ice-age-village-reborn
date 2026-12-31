# 227 — `v2-ombres-2` : décompilation du dessin du Critter (oiseaux)

Adresse Ghidra `00713b44` = ELF `0x613b44` (Ghidra = vaddr + `0x100000`) ; le dump `all.txt`
ne couvre pas ce trou, tout vient du désassemblage brut de `libiceage.so`.

- Fonction complète lue : `0x613b44 → 0x613e34` (prologue `stp d11,d10` ; `ret` en `0x613cd4`,
  queue d'appel virtuelle `br x1` en `0x613e34`).
- Un **seul** objet de rendu est manipulé : `x20 = [x19, #0x110]` (rechargé à chaque étape).
  Aucune seconde planche, aucun second nœud : **un seul chemin de dessin**.
- Sémantique des helpers, établie par leur code (pas de symbole, `.so` strippé) :
  `0x7565dc` = `stp s0,s1,[x0,#8]` position ; `0x7565e4` = `stp s0,s0,[x0,#0x10]` échelle ;
  `0x7565f4` = `str w1,[x0,#0x28]` alpha (0..255) ; `0x75686c` = `switch w1 0..7` sur `[x0,#0x18]` ;
  `0x756608` = drapeau `[x0,#0x34]=1` + remise à zéro du nœud ; `0x756964` = mise à jour du transform.
- L'unique `setPosition` (`0x613d64`) relit `[x20,#8]`/`[x20,#0xc]` et n'ajoute que le
  flottement vertical : `y += (this+0x244) * [0x1558658] * global[0x1e50]` (cf. `0x613d30..0x613d64`).
  L'alpha par défaut est `0xd2` (210) hors de la fenêtre `0x155b9f0`…`0x15743e8`, sinon 0/100/255.
- **Conclusion** : le binaire ne dessine aucune ombre pour le Critter. `birds.rs` non modifié,
  aucune valeur inventée → entrée `UNKNOWNS` (ombre des oiseaux sans source).
