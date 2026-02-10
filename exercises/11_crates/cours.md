# 11 - Crates

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/crates.html](https://doc.rust-lang.org/rust-by-example/crates.html)

## Introduction

Une **crate** est l'unite de compilation en Rust. C'est le plus petit morceau de code que le compilateur considere a la fois. Meme un simple fichier `.rs` compile avec `rustc` est une crate.

## Types de crates

Il existe deux types de crates :

### Crate binaire (*binary crate*)

Une crate binaire produit un **executable**. Elle doit contenir une fonction `fn main()`.

```rust
// main.rs - crate binaire
fn main() {
    println!("Je suis un executable !");
}
```

Compilation :
```bash
rustc --edition 2021 main.rs
./main
```

### Crate bibliotheque (*library crate*)

Une crate bibliotheque ne contient **pas de `main()`**. Elle expose des fonctions, types et modules reutilisables.

```rust
// ma_lib.rs - crate bibliotheque
pub fn saluer(nom: &str) -> String {
    format!("Bonjour, {} !", nom)
}

pub fn addition(a: i32, b: i32) -> i32 {
    a + b
}

// Les elements prives ne sont pas accessibles depuis l'exterieur
fn fonction_interne() -> i32 {
    42
}
```

Compilation en bibliotheque :
```bash
rustc --edition 2021 --crate-type=lib ma_lib.rs
# Produit : libma_lib.rlib
```

## Utiliser une bibliotheque

Pour utiliser une crate bibliotheque, on la lie lors de la compilation :

```rust
// main.rs - utilise ma_lib
extern crate ma_lib;  // ancien style (avant edition 2018)

// Edition 2018+ : on peut directement utiliser le nom
use ma_lib::saluer;

fn main() {
    println!("{}", saluer("Rust"));
    println!("2 + 3 = {}", ma_lib::addition(2, 3));
}
```

Compilation avec liaison :
```bash
rustc --edition 2021 main.rs --extern ma_lib=libma_lib.rlib
```

**Note** : En pratique, c'est Cargo qui gere tout cela automatiquement.

## Organisation d'une crate

Une crate peut contenir plusieurs modules. L'organisation interne suit les principes vus au chapitre sur les modules :

```rust
// lib.rs - crate bibliotheque bien organisee

/// Module de mathematiques
pub mod math {
    /// Operations de base
    pub mod base {
        pub fn addition(a: f64, b: f64) -> f64 { a + b }
        pub fn soustraction(a: f64, b: f64) -> f64 { a - b }
        pub fn multiplication(a: f64, b: f64) -> f64 { a * b }
        pub fn division(a: f64, b: f64) -> Option<f64> {
            if b == 0.0 { None } else { Some(a / b) }
        }
    }

    /// Operations avancees
    pub mod avance {
        pub fn puissance(base: f64, exposant: u32) -> f64 {
            base.powi(exposant as i32)
        }

        pub fn racine_carree(n: f64) -> Option<f64> {
            if n < 0.0 { None } else { Some(n.sqrt()) }
        }
    }
}

/// Module de conversion
pub mod conversion {
    pub fn celsius_vers_fahrenheit(c: f64) -> f64 {
        c * 9.0 / 5.0 + 32.0
    }

    pub fn km_vers_miles(km: f64) -> f64 {
        km * 0.621371
    }
}
```

## L'attribut `#![crate_name]`

On peut specifier le nom de la crate dans le code source :

```rust
#![crate_name = "ma_super_lib"]

pub fn bonjour() -> &'static str {
    "Bonjour depuis ma_super_lib !"
}
```

## Re-exports avec `pub use`

`pub use` permet de re-exporter des elements pour simplifier l'API publique :

```rust
// Dans lib.rs
mod implementation_interne {
    pub fn fonction_utile() -> i32 {
        42
    }

    pub struct TypeImportant {
        pub valeur: i32,
    }
}

// Re-export a la racine de la crate
pub use implementation_interne::fonction_utile;
pub use implementation_interne::TypeImportant;

// Les utilisateurs peuvent faire :
// use ma_lib::fonction_utile;
// au lieu de :
// use ma_lib::implementation_interne::fonction_utile;
```

## La crate standard (`std`)

Rust fournit la **bibliotheque standard** (`std`) qui est automatiquement liee. Elle contient :

- `std::collections` : HashMap, BTreeMap, HashSet, VecDeque...
- `std::io` : entrees/sorties
- `std::fs` : systeme de fichiers
- `std::fmt` : formatage
- `std::vec`, `std::string` : types courants (deja dans le prelude)

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert("Alice", 95);
    scores.insert("Bob", 87);

    for (nom, score) in &scores {
        println!("{} : {}", nom, score);
    }
}
```

## En pratique : Cargo vs rustc

| Aspect | `rustc` seul | Avec Cargo |
|--------|-------------|------------|
| Compilation | `rustc fichier.rs` | `cargo build` |
| Dependances | `--extern lib=fichier.rlib` | `Cargo.toml` |
| Resolution | Manuelle | Automatique (crates.io) |
| Tests | Dans le meme fichier | `cargo test` |
| Organisation | Un seul fichier | Arborescence `src/` |

En pratique, **Cargo** est l'outil standard pour gerer les crates. La compilation directe avec `rustc` est surtout utile pour l'apprentissage et les scripts simples.

## Resume

| Concept | Description |
|---------|-------------|
| Crate binaire | Produit un executable, contient `fn main()` |
| Crate bibliotheque | Expose une API, pas de `main()` |
| `--crate-type=lib` | Compile en bibliotheque `.rlib` |
| `extern crate` | Ancien style d'import (avant 2018) |
| `pub use` | Re-exporte pour simplifier l'API |
| `std` | Bibliotheque standard, toujours disponible |
