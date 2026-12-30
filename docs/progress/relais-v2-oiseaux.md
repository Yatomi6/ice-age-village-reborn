# Relais V2 — vol ambiant non établi

[Enquête 115](../../research/115-v2-oiseaux.md). Les références retrouvées
concernent un événement et le mini-jeu. Aucun changement Rust. V2 reste ouvert.

## Entrée proposée à l’intégrateur pour UNKNOWNS.md

V2 — Quel identifiant graphique correspond aux oiseaux du village ?
Retrouver le créateur, le stockage des instances, la boucle et le temps
de déplacement, puis la passe de dessin et, si liste 0, la priorité +284
et la clé de tri. Aucun rattachement démontré aux marcheurs.

## Reproduction

Depuis la racine, avec le cache indiqué ci-dessous pour les fichiers de carte.

```bash
python3 tools/cases.py --dossier env_footprintbird
python3 tools/cases.py --dossier ani_littlebird
for q in oiseau vol trajectoire; do python3 tools/resumes.py --query "$q"; done
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Lancement interrompu volontairement par timeout après 12 s au second essai.
Aucune capture ni validation visuelle. Le propriétaire retrouve la
prévisualisation existante, sans ajout de vol. Contrôle final par `./dev check`.
