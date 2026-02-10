# 12 - Cargo

> Rust by Example : [Cargo](https://doc.rust-lang.org/rust-by-example/cargo.html)

Cargo est le gestionnaire de paquets et outil de build de Rust. Ce chapitre est **théorique** — notre projet utilise `rustc` directement.

## Commandes principales

```bash
cargo new mon_projet       # Crée un nouveau projet
cargo build                # Compile
cargo run                  # Compile et exécute
cargo test                 # Lance les tests
cargo doc --open           # Génère et ouvre la documentation
cargo check                # Vérifie sans compiler complètement
```

## Structure d'un projet Cargo

```
mon_projet/
├── Cargo.toml       # Manifeste : nom, version, dépendances
├── src/
│   ├── main.rs      # Point d'entrée (binary crate)
│   ├── lib.rs       # Bibliothèque (library crate)
│   └── bin/         # Binaires supplémentaires
├── tests/           # Tests d'intégration
├── benches/         # Benchmarks
└── examples/        # Exemples
```

## Cargo.toml

```toml
[package]
name = "mon_projet"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = "1.0"              # Dépendance de crates.io
serde_json = { version = "1.0", features = ["raw_value"] }

[dev-dependencies]
rand = "0.8"               # Seulement pour les tests
```

## Dépendances

Les crates (paquets Rust) sont publiées sur [crates.io](https://crates.io/). Cargo télécharge et compile automatiquement les dépendances.

```bash
cargo add serde            # Ajoute une dépendance
cargo update               # Met à jour les dépendances
```

## Tests avec Cargo

```rust
// Dans n'importe quel fichier .rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exemple() {
        assert_eq!(2 + 2, 4);
    }
}
```

```bash
cargo test                 # Lance tous les tests
cargo test nom_du_test     # Lance un test spécifique
```

## Build scripts

Un fichier `build.rs` à la racine est exécuté avant la compilation. Utile pour :
- Générer du code
- Compiler du C/C++ (via la crate `cc`)
- Détecter des bibliothèques système

## Sans Cargo (notre approche)

```bash
# Compiler un fichier
rustc fichier.rs && ./fichier

# Compiler avec les tests
rustc --test fichier.rs && ./fichier
```
