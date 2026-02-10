# 08 - Controle de flux (Flow of Control)

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/flow_control.html](https://doc.rust-lang.org/rust-by-example/flow_control.html)

## Introduction

Rust offre un ensemble complet de structures de controle de flux. Contrairement a C/Java, pas de parentheses autour des conditions, et beaucoup de ces structures sont des **expressions** (elles retournent une valeur).

## `if` / `else`

Pas de parentheses autour de la condition. Les accolades `{}` sont obligatoires.

```rust
fn main() {
    let n = 5;

    if n < 0 {
        println!("{} est negatif", n);
    } else if n > 0 {
        println!("{} est positif", n);
    } else {
        println!("{} est zero", n);
    }

    // if/else comme expression
    let description = if n % 2 == 0 { "pair" } else { "impair" };
    println!("{} est {}", n, description);
}
```

## `loop` - Boucle infinie

`loop` cree une boucle infinie. On en sort avec `break`.

```rust
fn main() {
    let mut compteur = 0;

    loop {
        compteur += 1;
        if compteur == 5 {
            break;
        }
    }

    println!("Compteur : {}", compteur); // 5
}
```

### `loop` retourne une valeur

`break` peut retourner une valeur, ce qui fait de `loop` une expression :

```rust
fn main() {
    let mut compteur = 0;

    let resultat = loop {
        compteur += 1;
        if compteur == 10 {
            break compteur * 2;  // retourne 20
        }
    };

    println!("Resultat : {}", resultat); // 20
}
```

### Labels de boucles

Les labels (`'label:`) permettent de controler des boucles imbriquees :

```rust
fn main() {
    let mut compteur = 0;

    'externe: loop {
        let mut interne = 0;

        loop {
            interne += 1;
            if interne == 3 {
                break;  // sort de la boucle interne
            }
            if compteur == 2 {
                break 'externe;  // sort de la boucle externe
            }
        }

        compteur += 1;
    }

    println!("Compteur final : {}", compteur); // 2
}
```

### `continue`

`continue` passe a l'iteration suivante :

```rust
fn main() {
    for i in 0..10 {
        if i % 2 == 0 {
            continue;  // saute les nombres pairs
        }
        println!("{}", i); // 1, 3, 5, 7, 9
    }
}
```

## `while`

Boucle tant qu'une condition est vraie :

```rust
fn main() {
    let mut n = 1;

    while n < 100 {
        n *= 2;
    }

    println!("n = {}", n); // 128
}
```

## `for` et les iterateurs

### Ranges (intervalles)

```rust
fn main() {
    // 1..5 = [1, 2, 3, 4] (exclusif)
    for i in 1..5 {
        print!("{} ", i);
    }
    println!(); // 1 2 3 4

    // 1..=5 = [1, 2, 3, 4, 5] (inclusif)
    for i in 1..=5 {
        print!("{} ", i);
    }
    println!(); // 1 2 3 4 5
}
```

### Iterateurs sur les collections

Trois facons d'iterer sur une collection :

```rust
fn main() {
    let noms = vec!["Alice", "Bob", "Charlie"];

    // .iter() - emprunte chaque element (&T)
    // La collection reste utilisable apres
    for nom in noms.iter() {
        println!("Bonjour, {} !", nom);
    }
    println!("La collection a toujours {} elements", noms.len());

    // .iter_mut() - emprunte chaque element de maniere mutable (&mut T)
    let mut scores = vec![10, 20, 30];
    for score in scores.iter_mut() {
        *score += 5;  // modifie chaque element
    }
    println!("Scores : {:?}", scores); // [15, 25, 35]

    // .into_iter() - consomme la collection (T)
    // La collection n'est plus utilisable apres
    let nombres = vec![1, 2, 3];
    for n in nombres.into_iter() {
        println!("Consomme : {}", n);
    }
    // nombres n'est plus accessible ici
}
```

### `enumerate()` pour avoir l'index

```rust
fn main() {
    let fruits = vec!["pomme", "banane", "cerise"];

    for (index, fruit) in fruits.iter().enumerate() {
        println!("{} : {}", index, fruit);
    }
}
```

## `match` - Le pattern matching

`match` est l'une des fonctionnalites les plus puissantes de Rust. Il doit etre **exhaustif** (couvrir tous les cas possibles).

### Utilisation de base

```rust
fn main() {
    let nombre = 3;

    match nombre {
        1 => println!("Un"),
        2 => println!("Deux"),
        3 => println!("Trois"),
        _ => println!("Autre"),  // _ = cas par defaut (wildcard)
    }
}
```

### Match sur des intervalles et conditions multiples

```rust
fn main() {
    let n = 15;

    match n {
        1 => println!("Un"),
        2 | 3 | 5 | 7 | 11 | 13 => println!("Nombre premier < 15"),
        14..=20 => println!("Entre 14 et 20"),
        _ => println!("Autre"),
    }
}
```

### Destructuration de tuples

```rust
fn main() {
    let point = (2, -3);

    match point {
        (0, 0) => println!("Origine"),
        (x, 0) => println!("Sur l'axe X en x={}", x),
        (0, y) => println!("Sur l'axe Y en y={}", y),
        (x, y) => println!("Point ({}, {})", x, y),
    }
}
```

### Destructuration d'enums

```rust
enum Forme {
    Cercle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

fn aire(forme: &Forme) -> f64 {
    match forme {
        Forme::Cercle(rayon) => std::f64::consts::PI * rayon * rayon,
        Forme::Rectangle(l, h) => l * h,
        Forme::Triangle(a, b, c) => {
            let s = (a + b + c) / 2.0;
            (s * (s - a) * (s - b) * (s - c)).sqrt()
        }
    }
}

fn main() {
    let c = Forme::Cercle(5.0);
    println!("Aire du cercle : {:.2}", aire(&c));
}
```

### Guards (conditions supplementaires)

```rust
fn main() {
    let nombre = 4;

    match nombre {
        n if n < 0 => println!("{} est negatif", n),
        0 => println!("Zero"),
        n if n % 2 == 0 => println!("{} est pair et positif", n),
        n => println!("{} est impair et positif", n),
    }
}
```

### Binding avec `@`

Le symbole `@` permet de capturer une valeur tout en testant un pattern :

```rust
fn main() {
    let age = 25;

    match age {
        0 => println!("Nouveau-ne"),
        n @ 1..=12 => println!("Enfant de {} ans", n),
        n @ 13..=17 => println!("Adolescent de {} ans", n),
        n @ 18..=64 => println!("Adulte de {} ans", n),
        n => println!("Senior de {} ans", n),
    }
}
```

## `if let` - Match simplifie

Quand on ne s'interesse qu'a **un seul pattern**, `if let` est plus concis que `match` :

```rust
fn main() {
    let valeur: Option<i32> = Some(42);

    // Avec match (verbeux)
    match valeur {
        Some(v) => println!("Trouve : {}", v),
        None => {},
    }

    // Avec if let (concis)
    if let Some(v) = valeur {
        println!("Trouve : {}", v);
    }

    // On peut ajouter un else
    if let Some(v) = valeur {
        println!("Valeur : {}", v);
    } else {
        println!("Rien !");
    }
}
```

## `let`-`else` - Unwrap ou return

`let`-`else` extrait une valeur ou execute un bloc divergent (`return`, `break`, `continue`, `panic!`) :

```rust
fn traiter_option(opt: Option<i32>) -> i32 {
    let Some(valeur) = opt else {
        println!("Pas de valeur, on retourne 0");
        return 0;
    };

    // Ici, valeur est directement disponible
    valeur * 2
}

fn main() {
    println!("{}", traiter_option(Some(21))); // 42
    println!("{}", traiter_option(None));     // 0
}
```

## `while let`

`while let` continue tant qu'un pattern correspond. Tres utile avec `Option` :

```rust
fn main() {
    let mut pile: Vec<i32> = vec![1, 2, 3, 4, 5];

    // pop() retourne Option<i32> : Some(valeur) ou None
    while let Some(sommet) = pile.pop() {
        println!("Depile : {}", sommet);
    }

    println!("La pile est vide !"); // [5, 4, 3, 2, 1] puis vide
}
```

## Resume

| Structure | Usage | Expression ? |
|-----------|-------|-------------|
| `if`/`else` | Condition | Oui |
| `loop` | Boucle infinie | Oui (avec `break valeur`) |
| `while` | Boucle conditionnelle | Non |
| `for` | Iteration | Non |
| `match` | Pattern matching exhaustif | Oui |
| `if let` | Pattern matching simple | Oui |
| `let`-`else` | Extraction ou divergence | Non |
| `while let` | Iteration sur pattern | Non |
