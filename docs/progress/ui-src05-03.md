# SRC05-03 — Arbitrage des bandeaux

main.rs, visible_banner retourne une seule variante. Priorité à l’échec de sauvegarde, puis notice, puis succès. Durée commune de 2,5 s, temps écoulé même sous une modale. Choix client, research/65 §2 ne prouve pas ces paramètres. Les deux appels de place_inventory_item reçoivent la langue. banner_label filtre les marqueurs. MainOKLabel générique au succès, MessageQuestionMark en rouge à l’échec et en jaune au refus de pose. Aucun libellé spécifique fiable identifié pour ces trois cas, à vérifier avec EXT12. Le texte de montée de niveau reste chez EXT06.

cargo test --locked -p reborn-app isolé, 270 réussis, un ignoré. Tests de priorité, échéance, masquage, longueur et lock_reason. Profil synthétique de purchase_and_harvest_publish_once_after_durable_save étendu au refus de pose, à persist_snapshot avec destination bloquée par un dossier puis au succès. Le refus est déterministe sans changer les permissions du profil utilisateur.

Base du lot `263ff0dadc5a2fcf057d2bcac1519d55fdbaae72`, branche `agent/ui-lot-src05-suites`.
