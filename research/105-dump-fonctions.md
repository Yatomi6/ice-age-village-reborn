# 105 — Dump de toutes les fonctions et catalogue de cases

**30 décembre 2026.** Objectif : ne plus relancer Ghidra (8 s de JVM par appel,
projet verrouillé en exclusif, copies de 744 Mo) pour retrouver une fonction.

## Ce qui a été mesuré sur `libiceage.so`

| Mesure | Valeur |
|---|---|
| Fonctions (`ListFns.java 0x100000 0x900000`) | **20 233** |
| Code total | 3 974 524 octets, 196 octets par fonction en moyenne |
| Débit de décompilation en une passe | 12 070 fonctions en 7 min |
| Taille du dump complet | **22,7 Mo** de texte, 20 233 blocs |
| Temps du dump complet | 22,4 min en une passe |
| Échecs | **12** sur 20 233 (0,06 %) |
| Appels recensés dans le graphe | 34 300 |

Le dump est un fichier texte unique, **hors du dépôt** :
`~/tmp/reborn-exports/all.txt`. Format d'un bloc :

```
===== FUN_004cff30 @ 004cff30 size=728

void FUN_004cff30(void)
{
  ...
}
```

## Production

```bash
# 1. liste des fonctions (une ligne par fonction : adresse, taille, nom)
analyzeHeadless ~/tmp/ghidra_proj_shop iav -process libiceage.so \
  -noanalysis -readOnly -scriptPath tools/ghidra \
  -postScript ListFns.java 0x100000 0x900000 > /tmp/fns.txt
# 2. dump, une seule passe, ~20 min
analyzeHeadless ~/tmp/ghidra_proj_shop iav -process libiceage.so \
  -noanalysis -readOnly -scriptPath tools/ghidra \
  -postScript DecompBatch.java ~/tmp/reborn-exports/all.txt @/tmp/all-addrs.txt
```

`DecompBatch.java` règle `setMaxPayloadMBytes(512)` et `setDefaultTimeout(300)`.
Le plafond par défaut (8 Mo) était la **vraie** cause du « decompile failed » de
`005faf64` : elle rend au bout de 666 s avec `Response buffer size exceeded`,
pas par manque de temps. `DecompAt.java` porte le même réglage.

⚠️ Le projet Ghidra est verrouillé en **exclusif** même en `-readOnly`
(`LockException: Unable to lock project!`) : deux processus ne peuvent pas s'en
servir en même temps. Le dump partagé est donc la seule façon de travailler à
plusieurs.

## Requêtes : `tools/cases.py`

Une « case » par fonction : adresse, taille, appels, appelants, chaînes citées,
constantes utilisées. Lecture du dump en flux, ~1,8 s pour 14 000 fonctions.

```bash
python3 tools/cases.py --stats
python3 tools/cases.py --addr 0x4cff30 --show --lines 40
python3 tools/cases.py --find 0x86          # qui manipule la valeur 134
python3 tools/cases.py --str Mainstore      # qui cite cette chaîne
python3 tools/cases.py --called-by 0x5faf64 # qui appelle cette fonction
python3 tools/cases.py --dossier 0x86       # tout sur un terme, en un seul appel
python3 tools/cases.py --tree 0x4cff30 --depth 2   # graphe d'appels, ↓ et ↑
python3 tools/cases.py --grep FUN_004c      # nom de fonction
```

`--dossier` est la requête à préférer : elle reconnaît une constante, une
fiche ou une chaîne, liste les fonctions concernées avec leur nombre d'appels
et d'appelants, et les chaînes qu'elles citent — une seule réponse là où
`loupe.py` + `appels.py` + `champs.py` en demandaient trois.

Contrôle réel sur le dump partiel (jusqu'à 0x694378) :

```
FUN_004cff30 @ 0x004cff30 size=728
  appels   : 0x005f75ac 0x00621a90 0x00657fbc
  appelée  : 0x00494228 0x0051ad10
  constantes: 0xff0 0xff8 0x10b0 0x1148 …
```

On retrouve en une requête les champs `UI+0xff0..+0xff8` (liste d'offres) et
`UI+0x10b0` (liste active des catégories) déjà décrits dans
[95](95-boutique-cartes.md) — sans ouvrir Ghidra.

## Limites

- Le graphe d'appels vient du **texte décompilé** : les appels indirects et les
  sauts par table ne sont pas vus. `DecompXrefs.java` reste la référence pour
  un doute.
- Les constantes sont des littéraux du C : une fiche atteinte par calcul
  (`base + indice`) n'apparaît pas.
- Le dump ne remplace pas l'analyse : il donne la case, pas la preuve. La
  règle d'or et la vérification des branches ne changent pas.
- Aucun contenu du dump n'entre dans Git : seul l'outil est versionné.

## Résumés en une ligne (`tools/resumes.py`)

Les 3 513 fonctions du jeu de 200 octets ou plus ont un résumé français,
produit par lots de sous-agents (`docs/prompts/resume-fonctions.md`) :

    resumes.py --prepare --size 40 --min-size 600   # 28 lots
    resumes.py --merge
    resumes.py --query prix

Résultat : **3 513 résumés, 19 sans résumé exploitable (0,5 %)** dans
`~/tmp/reborn-exports/resumes.json` (hors dépôt). Un résumé est une **piste**,
jamais une preuve.

## Table de correspondance (`tools/correspondance.py`)

`docs/evidence/correspondance.json` relie une adresse d'origine à sa
réimplémentation :

    correspondance.py --lookup 0x4cff30
    0x004cff30 · réimplémenté
      rust : crates/reborn-core/src/shop.rs
      note : research/95, research/104, research/105

**1 447 adresses**, dont **277 réimplémentées** et 1 170 citées seulement dans
`research/`. Régénérer avec `correspondance.py --build` après un lot.
