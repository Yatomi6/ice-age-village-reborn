# Relais · lot `v2-ombres` (écart V4 : ombre des oiseaux)

**État : bloqué sur la source, aucun code écrit.**

## Résultat

- La fonction de dessin du Critter (`00713b44`) et ses voisines (`00713788`, `00713e40`) sont
  **absentes du dump** `~/tmp/reborn-exports/all.txt` : trou `00713724` → `00713e80`, et aucune
  occurrence de `713b44` dans le fichier (ni en-tête, ni appel).
- Aucune chaîne `shadow` / `ombre` dans le binaire ; aucune planche d'ombre identifiable.
- Donc : pas de preuve d'un second dessin → **aucune valeur inventée**, `birds.rs` non modifié.
- Note : `research/159-v2-ombres.md`.

## Commandes exécutées

```bash
python3 tools/cases.py --addr 0x713b44 --show --lines 70   # aucune fonction à 0x00713b44
python3 tools/cases.py --str shadow                        # 0 fiche
python3 tools/resumes.py --query ombre                     # aucun dessin d'ombre
grep -n "713b44\|713788\|713e40" ~/tmp/reborn-exports/all.txt   # aucune ligne
grep -o "@ 00713[0-9a-f]\{3\}" ~/tmp/reborn-exports/all.txt | sort -u  # 00713724 … 00713e80
```

## Limites / suite

- Ghidra est le seul moyen restant : `-noanalysis` obligatoire, `-readOnly` sur
  `/home/yatomi/tmp/ghidra_proj_shop` (verrou exclusif), `DecompNew.java` sur une copie jetable
  pour créer la fonction à `00713b44`.
- À vérifier dans la fonction : nombre d'appels de dessin (un seul = pas d'ombre dans le binaire),
  puis, s'il y en a deux, la planche, la frame, l'écart vertical, l'échelle, l'opacité et l'ordre.
- Le vol des oiseaux, la marche, la caméra, le HUD et le fond de la boutique sont intacts
  (aucun fichier de code touché).
