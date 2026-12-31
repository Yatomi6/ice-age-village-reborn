# Consigne · lot `animaux-43-41` — 43 animaux débloquables dans l'APK, 41 chez nous

Travaille en français. Lis `AGENTS.md` et le point **22** de
`docs/progress/problemes-2026-12-30.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « Il y a **43 animaux débloquables** dans l'APK Waydroid que j'ai contre **41**
> sur notre réplique : voir ce que ça signifie. »

**Tâche d'investigation, pas de code à écrire** (au plus une note) : elle doit
dire **d'où vient l'écart**.

## Ce qu'il faut faire

1. **Compter chez nous** : où le client compte-t-il les animaux débloquables ?
   Cherche la source de la liste (table `21_001` / `21_00x`, `Catalog`,
   `reborn-core`, `market.rs`, `companion.rs`) et donne la liste des 41 avec
   leurs identifiants.
2. **Compter dans les données de l'APK** : la table des éléments de `21_001`
   (ou l'équivalent) contient combien d'animaux ? La différence peut venir :
   - d'entrées **filtrées** par le client (visibilité, niveau, catégorie) ;
   - de **deux entrées en double** ou d'un **alias** ;
   - d'animaux **réservés** (VIP, événement, non débloquables).
3. **Compare les deux listes** : donne les **2 identifiants manquants** (nom,
   `loc_key`, type, niveau requis) et explique pourquoi ils sont absents chez nous.
4. **Conclus** : soit c'est un **bug de notre filtre** (et donne la ligne à
   corriger, sans la corriger ici), soit c'est **normal** (animaux non
   débloquables au profil neuf) et confirme-le avec la source.
5. Si la liste ne peut pas être établie (fonction absente du dump) : dis-le et
   donne la prochaine adresse à lire.

## Livrables

Note `research/237-animaux-43-41.md` : les deux listes (ou les comptes et la
liste des 2 en écart), la raison, et la suite (bug ou normal). Aucune valeur
inventée.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Commits par étape. À la moitié de ta fenêtre : arrête, écris, commite, rends
  le relais.

## Fichiers que tu peux écrire

`research/237-animaux-43-41.md`, `docs/progress/relais-animaux-43-41.md`.

**Interdits** : tout code (`crates/**`), sauf si tu dois lire.

## Outils

```bash
python3 tools/resumes.py --query animal | head -20
grep -rn "ani_" crates/reborn-core/src/*.rs | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (tables `21_001.bin`, `21_002.bin`…).
APK : `~/apks/iav-orig-resign.apk`.
