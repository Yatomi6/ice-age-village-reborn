# Formats
- Documenter les changements de schéma avant modification. Préserver les API consommées par les autres crates ou coordonner leur migration.
- Employer des cas synthétiques minimaux. Vérifier les erreurs de longueur, les champs facultatifs et les conversions aller-retour pertinentes. Lancer `cargo test --locked -p reborn-formats`.
