# Consigne · lot `hud-barre-haut-4` — le HUD dès le niveau 1, et bien agencé

Travaille en français. Lis `AGENTS.md` et les 40 dernières lignes de
`docs/progress/relais-hud-barre-haut-3.md` (section « Fait »). Rien d'autre.

## Le retour du propriétaire (essai du 30 décembre)

> 1. « **Au niveau 1, l'HUD doit être visible aussi.** »
> 2. « L'HUD est **mal agencé**. »

## Étape 1 — rendre la barre visible au niveau 1

`crates/reborn-app/src/loading/hud.rs` : la fonction `bar_visible(level)`
n'accepte que `level >= 2`. Or le lot précédent a **réfuté** la source de cette
condition : `FUN_004b4e48`/`FUN_004b4ba0` ne sont pas le prédicat de la barre
(ils vident `UI+0x8e0` et annulent des travaux asynchrones).

→ Retire la condition de niveau (ou remplace-la par la condition sourcée : les
drapeaux du blob de `19_000`), et ajoute au test existant : **niveau 1 → barre
peinte**.

## Étape 2 — corriger l'agencement par la mesure

1. Trouve une capture de l'original où la barre est visible : `screenshots/` à
   la racine du dépôt (captures du 26 décembre ; la capture de profil niveau 2
   montre le HUD complet) ou `~/Pictures/Screenshots/`.
2. Mesure la position de chaque élément (plaque, étoile de niveau, montants,
   bouton +, VIP, avatar) en px du canevas avec `magick`, et compare à ce que le
   client pose (`bar_position`, `bar_amount_center`, `anchor` des fiches).
3. Corrige les ancres qui ne collent pas ; la valeur mesurée (± n px) va dans
   la note.

Élément sans source → `UNKNOWNS`, aucune position ni texte inventés.
Ne casse pas : panneau 0xb par-dessus P0, dialogue de Sid, barre peinte sous les
panneaux, marche, caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/203-hud-barre-haut-4.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/203-hud-barre-haut-4.md`,
`docs/progress/relais-hud-barre-haut-4.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; commits par responsabilité ; **ne pousse pas, ne
fusionne pas**. Termine par : SHA complet (`git rev-parse HEAD`), résultat de
`./dev check`, `git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de
lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
