# 13 - Attributs

> Reference : [Rust by Example - Attributes](https://doc.rust-lang.org/rust-by-example/attribute.html)

## Introduction

Les **attributs** en Rust sont des metadonnees appliquees aux elements du code (fonctions, structs, modules, crate entier). Ils permettent de controler le comportement du compilateur, activer/desactiver des fonctionnalites, et configurer la compilation conditionnelle.

## Syntaxe

Il existe deux formes d'attributs :

- **Attribut externe** (s'applique a l'element suivant) : `#[attribut]`
- **Attribut interne** (s'applique a l'element englobant) : `#![attribut]`

```rust
// Attribut interne : s'applique au crate entier
#![allow(unused_variables)]

// Attribut externe : s'applique a la fonction
#[allow(dead_code)]
fn fonction_non_utilisee() {
    println!("Je ne suis jamais appelee");
}
```

## `#[allow(dead_code)]` - Supprimer les avertissements

Le compilateur Rust emet des avertissements pour le code mort (non utilise). L'attribut `#[allow(dead_code)]` supprime ces avertissements :

```rust
#[allow(dead_code)]
fn fonction_utilitaire_future() -> i32 {
    42
}

fn main() {
    // fonction_utilitaire_future() n'est pas appelee
    // mais aucun avertissement grace a #[allow(dead_code)]
    println!("Programme principal");
}
```

Autres suppressions courantes :
- `#[allow(unused_variables)]` - variables non utilisees
- `#[allow(unused_imports)]` - imports non utilises
- `#[allow(unused_mut)]` - `mut` inutile

## `#[derive(...)]` - Implementation automatique de traits

L'attribut `#[derive]` genere automatiquement l'implementation de certains traits :

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    let p1 = Point { x: 1.0, y: 2.0 };
    let p2 = p1.clone();        // Clone
    println!("{:?}", p1);        // Debug
    assert_eq!(p1, p2);          // PartialEq
}
```

Traits derivables courants :
| Trait | Description |
|-------|-------------|
| `Debug` | Affichage avec `{:?}` |
| `Clone` | Duplication avec `.clone()` |
| `Copy` | Copie implicite (types simples) |
| `PartialEq` / `Eq` | Comparaison avec `==` |
| `PartialOrd` / `Ord` | Comparaison avec `<`, `>` |
| `Hash` | Utilisable dans HashMap/HashSet |
| `Default` | Valeur par defaut |

## `#[cfg(...)]` - Compilation conditionnelle

L'attribut `#[cfg]` permet de compiler du code uniquement sous certaines conditions :

```rust
// Cette fonction n'est compilee que sur Linux
#[cfg(target_os = "linux")]
fn specifique_linux() {
    println!("Code Linux uniquement");
}

// Cette fonction n'est compilee que sur macOS
#[cfg(target_os = "macos")]
fn specifique_macos() {
    println!("Code macOS uniquement");
}

// Compilation conditionnelle avec negation
#[cfg(not(target_os = "windows"))]
fn pas_windows() {
    println!("Tout sauf Windows");
}
```

### La macro `cfg!()`

Contrairement a l'attribut `#[cfg]`, la macro `cfg!()` s'evalue a un booleen **a la compilation** et peut etre utilisee dans des expressions :

```rust
fn main() {
    if cfg!(target_os = "macos") {
        println!("Vous etes sur macOS");
    } else if cfg!(target_os = "linux") {
        println!("Vous etes sur Linux");
    } else if cfg!(target_os = "windows") {
        println!("Vous etes sur Windows");
    }

    if cfg!(target_arch = "aarch64") {
        println!("Architecture ARM 64 bits");
    } else if cfg!(target_arch = "x86_64") {
        println!("Architecture x86 64 bits");
    }
}
```

## Autres attributs courants

### `#[deprecated]`

```rust
#[deprecated(since = "2.0", note = "Utiliser nouvelle_fonction() a la place")]
fn ancienne_fonction() -> i32 {
    42
}
```

### `#[must_use]`

```rust
#[must_use = "Le resultat ne doit pas etre ignore"]
fn calcul_important() -> i32 {
    42
}

fn main() {
    // Avertissement si le resultat est ignore :
    // calcul_important();

    let _resultat = calcul_important(); // OK
}
```

### `#[inline]`

```rust
#[inline]
fn petite_fonction(x: i32) -> i32 {
    x * 2
}

#[inline(always)]
fn toujours_inline(x: i32) -> i32 {
    x + 1
}
```

### `#[cfg(test)]` - Module de tests

```rust
fn addition(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(addition(2, 3), 5);
    }

    #[test]
    fn test_addition_negatifs() {
        assert_eq!(addition(-1, -2), -3);
    }
}
```

> **Note** : Les modules `#[cfg(test)]` ne sont compiles que lors de l'execution de `cargo test` (ou `rustc --test`). Ils sont ignores en compilation normale.

## Resume

| Attribut | Usage |
|----------|-------|
| `#[allow(...)]` | Supprimer un avertissement |
| `#[derive(...)]` | Implementer automatiquement des traits |
| `#[cfg(...)]` | Compilation conditionnelle |
| `cfg!()` | Macro booleenne de compilation conditionnelle |
| `#[deprecated]` | Marquer comme obsolete |
| `#[must_use]` | Obliger l'utilisation du resultat |
| `#[test]` | Marquer une fonction de test |
| `#[cfg(test)]` | Module compile uniquement pour les tests |
