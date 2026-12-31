# 236 — Ancre de la réplique de Sid : `00499958` posée tout de suite, et **la caméra suit l'ancre**

1. **Cause n°1 (ordre)** : le garde `zoom_etabli` de `hud.rs` exigeait que
   `passage.sample(now)` rende son `hud` (`elapsed ≥ WAIT + MOVE = 2000 ms` après
   `Passage::begin`, `loading.rs:384`). Pendant la réplique `sample` rend `None`/`hud = None` :
   `focus_story_actor` n'était **jamais** appelé. `006f611c` appelle pourtant `00499958` **sans
   attendre le zoom** → garde retiré.
2. **Cause n°2 (la vraie, retour du propriétaire du 31 décembre : « Sid n'est pas en bas »)** :
   `village.rs::draw` peignait le village avec la **constante** `CENTER = [-56, 147]`
   (`004c51dc` / `01658680`) pour tout l'étage hors placement et hors boutique. `00869bcc`
   projette pourtant depuis l'**ancre caméra** `DAT_019acfa4/fb0`, celle que `008699d4`
   recopie (`00499958` = `(x, y − 160/échelle)`). La constante n'est que l'ancre de
   **départ** : la réappliquer à chaque image gelait la caméra, donc l'ancre de la réplique
   était écrite dans `pan` sans jamais être **lue** → Sid restait au milieu de l'écran.
   Corrigé : `center = self.pan.get().map_or(CENTER, |pan| pan.center.to_array())` (le
   placement et la boutique gardent leur branche). `update_camera` initialise l'ancre à la
   case du candidat, sinon à `CENTER`, au lieu de rendre `None`.
3. **Re-dérivation par image** : `focus_story_actor` mémorise le point monde (`focus_world`) et
   le mode (`focus_glide` : acteur 0 glisse `00869bcc`, les autres sautent `008699d4`) ;
   `update_camera` re-applique `(x, y − 160 / échelle)` avec l'échelle courante du passage
   (`00504e98`, 1 → 2,2) via `Pan::reanchor`, sans relancer le glissement. L'acteur reste donc
   à `y = 480 / 640` à toutes les échelles.
4. **Tests** : `l_ancre_de_la_replique_pose_l_acteur_a_480_sur_640` (échelles 1 → 2,2, `y = 480`)
   et `l_ancre_suit_l_echelle_sans_relancer_le_glissement`. `cargo test --locked -p reborn-app
   loading::` : 167 passés, 0 échec. Journal ajouté (hors preuve) :
   `Ancre 00499958 : acteur N en (x, y), échelle …`.
5. **Reste ouvert** : contrôle visuel de la réplique (panneau `0,436 · w`, bulle `0,480 · w`,
   portrait à gauche, flèche orange au-dessus) contre
   `screenshot-2026-12-30_21-10-22-waydroid.png` non refait dans ce lot ; disque vide de la
   frame 60 du bas de bulle (`00619f8c`) toujours ouvert (research/223 §7).
