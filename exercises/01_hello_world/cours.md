# 01 - Hello World

> Ref: [Rust by Example - Hello World](https://doc.rust-lang.org/rust-by-example/hello.html)

## Introduction

En Rust, le point d'entree d'un programme est la fonction `main`. On affiche du texte avec la macro `println!`.

```rust
fn main() {
    println!("Bonjour, le monde !");
}
```

Pourquoi un `!` ? Parce que `println!` n'est pas une fonction classique : c'est une **macro**. Les macros sont des mecanismes de metaprogrammation qui generent du code a la compilation. Le `!` signale au compilateur qu'il s'agit d'une macro et non d'un appel de fonction ordinaire.

Pour compiler et executer :

```bash
rustc main.rs && ./main
```

---

## Les commentaires

Rust propose plusieurs types de commentaires :

```rust
// Commentaire de ligne

/* Commentaire
   sur plusieurs lignes */

/// Commentaire de documentation pour l'element qui suit (fonction, struct, etc.)
/// Supporte le Markdown et genere de la doc avec `rustdoc`.

//! Commentaire de documentation pour le module ou le crate courant.
//! On le place en general en tete de fichier.
```

Les commentaires `///` et `//!` sont speciaux : ils sont utilises par `rustdoc` pour generer automatiquement une documentation HTML.

---

## Affichage formate : `println!`, `print!`, `format!`

### Bases

```rust
fn main() {
    // print! sans retour a la ligne
    print!("Je suis ");
    println!("sur la meme ligne !");

    // Placeholder avec {}
    println!("J'ai {} ans", 25);

    // Plusieurs placeholders
    println!("{} + {} = {}", 1, 2, 3);
}
```

### Arguments positionnels et nommes

```rust
fn main() {
    // Arguments positionnels (index a partir de 0)
    println!("{0} a un {1}. {0} aime son {1}.", "Alice", "chat");

    // Arguments nommes
    println!("{nom} a {age} ans", nom = "Bob", age = 30);

    // Melange
    println!("{0} habite a {ville}", "Clara", ville = "Paris");
}
```

### `format!` retourne un `String`

Contrairement a `println!` qui affiche directement, `format!` retourne un `String` :

```rust
fn main() {
    let s = format!("{} + {} = {}", 1, 2, 3);
    println!("Resultat : {}", s);
    // s est de type String
}
```

---

## Specificateurs de format

### Bases numeriques

```rust
fn main() {
    let n = 255;
    println!("Decimal :     {}", n);      // 255
    println!("Binaire :     {:b}", n);     // 11111111
    println!("Octal :       {:o}", n);     // 377
    println!("Hexadecimal : {:x}", n);     // ff
    println!("Hexa maj :    {:X}", n);     // FF
    println!("Scientifique: {:e}", 0.0042); // 4.2e-3
}
```

### Largeur, remplissage et alignement

```rust
fn main() {
    // Largeur minimale de 10 caracteres (aligne a droite par defaut)
    println!("[{:10}]", "test");       // [      test]

    // Alignement a gauche avec <
    println!("[{:<10}]", "test");      // [test      ]

    // Alignement au centre avec ^
    println!("[{:^10}]", "test");      // [   test   ]

    // Alignement a droite avec >
    println!("[{:>10}]", "test");      // [      test]

    // Remplissage avec un caractere choisi
    println!("[{:*<10}]", "test");     // [test******]
    println!("[{:0>5}]", 42);          // [00042]

    // Precision pour les flottants
    println!("Pi = {:.2}", 3.14159);   // Pi = 3.14
    println!("Prix : {:>8.2} EUR", 42.5); // Prix :    42.50 EUR
}
```

---

## Debug : `{:?}` et `{:#?}`

Le trait `Debug` permet d'afficher la representation interne d'une valeur. On l'active avec `#[derive(Debug)]` :

```rust
#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    let p = Point { x: 3.0, y: 4.0 };

    // Affichage compact
    println!("{:?}", p);   // Point { x: 3.0, y: 4.0 }

    // Affichage "pretty-print" (indente)
    println!("{:#?}", p);
    // Point {
    //     x: 3.0,
    //     y: 4.0,
    // }
}
```

Les types de la bibliotheque standard (Vec, HashMap, Option, etc.) implementent deja `Debug`.

```rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{:?}", v); // [1, 2, 3]

    let o: Option<i32> = Some(42);
    println!("{:?}", o); // Some(42)
}
```

---

## Display : `impl fmt::Display`

Le trait `Display` controle comment un type est affiche avec `{}`. Contrairement a `Debug`, il **doit etre implemente manuellement** :

```rust
use std::fmt;

struct Temperature {
    degres: f64,
    unite: char,
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1} {}", self.degres, self.unite)
    }
}

fn main() {
    let t = Temperature { degres: 36.6, unite: 'C' };
    println!("Temperature : {}", t); // Temperature : 36.6 C
}
```

La macro `write!` fonctionne comme `format!` mais ecrit dans un formateur au lieu de retourner un `String`.

### `to_string()` vient de `Display`

Tout type qui implemente `Display` obtient automatiquement la methode `.to_string()` :

```rust
fn main() {
    let t = Temperature { degres: 100.0, unite: 'C' };
    let s: String = t.to_string();
    println!("{}", s); // 100.0 C
}
```

---

## Display pour une liste

Voici comment implementer `Display` pour afficher les elements d'un `Vec` :

```rust
use std::fmt;

struct ListeEntiers(Vec<i32>);

impl fmt::Display for ListeEntiers {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let vec = &self.0;
        write!(f, "[")?;
        for (i, v) in vec.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}: {}", i, v)?;
        }
        write!(f, "]")
    }
}

fn main() {
    let liste = ListeEntiers(vec![10, 20, 30]);
    println!("{}", liste); // [0: 10, 1: 20, 2: 30]
}
```

Le `?` apres `write!` propage l'erreur si l'ecriture echoue (equivalent de `try!`).

---

## Resume

| Macro / Trait | Usage |
|---|---|
| `print!` | Affiche sans retour a la ligne |
| `println!` | Affiche avec retour a la ligne |
| `format!` | Retourne un `String` |
| `{:?}` | Affichage Debug (derive ou manuel) |
| `{:#?}` | Affichage Debug indente |
| `{}` | Affichage Display (impl manuelle) |
| `{:b}` `{:o}` `{:x}` | Binaire, octal, hexadecimal |
| `{:.2}` | Precision (2 decimales) |
| `{:>10}` | Alignement droite, largeur 10 |
| `.to_string()` | Conversion en String (vient de Display) |
