# 18 - Gestion des erreurs

> Reference : [Rust by Example - Error Handling](https://doc.rust-lang.org/rust-by-example/error.html)

## Introduction

Rust distingue deux categories d'erreurs :
- **Erreurs irrecuperables** : `panic!` - le programme s'arrete immediatement
- **Erreurs recuperables** : `Option<T>` et `Result<T, E>` - le programme peut reagir

## `panic!` - Erreurs irrecuperables

`panic!` arrete immediatement le programme avec un message d'erreur :

```rust
fn main() {
    // Provoque un crash immediat
    // panic!("Quelque chose de terrible s'est produit !");

    // Les acces hors limites provoquent aussi un panic
    let v = vec![1, 2, 3];
    // let _ = v[10];  // panic: index out of bounds
}
```

> En production, preferez toujours `Result` a `panic!`. Reservez `panic!` pour les bugs logiques impossibles.

## `Option<T>` - Valeur optionnelle

`Option` represente une valeur qui peut etre presente (`Some`) ou absente (`None`) :

```rust
fn trouver_premier_pair(nombres: &[i32]) -> Option<i32> {
    for &n in nombres {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    let nombres = vec![1, 3, 4, 7, 8];

    match trouver_premier_pair(&nombres) {
        Some(n) => println!("Premier pair : {}", n),
        None => println!("Aucun nombre pair"),
    }
}
```

### `unwrap()` et `expect()` - Extraction risquee

```rust
fn main() {
    let x: Option<i32> = Some(42);
    let y: Option<i32> = None;

    // unwrap() : panic si None
    println!("{}", x.unwrap());  // 42
    // println!("{}", y.unwrap());  // PANIC !

    // expect() : panic avec message personnalise
    println!("{}", x.expect("Valeur manquante"));
    // println!("{}", y.expect("Valeur manquante"));  // panic: "Valeur manquante"
}
```

### `map()` et `and_then()` - Transformation chainee

```rust
fn main() {
    let nombre = Some(5);

    // map : transforme la valeur si Some, garde None sinon
    let double = nombre.map(|n| n * 2);
    println!("{:?}", double);  // Some(10)

    let rien: Option<i32> = None;
    let double_rien = rien.map(|n| n * 2);
    println!("{:?}", double_rien);  // None

    // and_then : enchaine des operations qui retournent Option
    let resultat = nombre
        .and_then(|n| if n > 0 { Some(n * 10) } else { None })
        .and_then(|n| if n < 100 { Some(n + 1) } else { None });
    println!("{:?}", resultat);  // Some(51)
}
```

### Valeurs par defaut

```rust
fn main() {
    let x: Option<i32> = None;

    // unwrap_or : valeur par defaut
    println!("{}", x.unwrap_or(0));  // 0

    // unwrap_or_else : valeur calculee par defaut (lazy)
    println!("{}", x.unwrap_or_else(|| {
        println!("Calcul de la valeur par defaut...");
        42
    }));

    // unwrap_or_default : utilise Default::default()
    println!("{}", x.unwrap_or_default());  // 0
}
```

### L'operateur `?` avec Option

L'operateur `?` extrait la valeur de `Some` ou retourne `None` immediatement :

```rust
fn premier_caractere(texte: &str) -> Option<char> {
    // Equivalent a : match texte.chars().next() { Some(c) => c, None => return None }
    let c = texte.chars().next()?;
    Some(c.to_uppercase().next()?)
}

fn main() {
    println!("{:?}", premier_caractere("bonjour"));  // Some('B')
    println!("{:?}", premier_caractere(""));          // None
}
```

## `Result<T, E>` - Resultat ou erreur

`Result` represente soit un succes (`Ok(T)`) soit une erreur (`Err(E)`) :

```rust
use std::num::ParseIntError;

fn parser_nombre(s: &str) -> Result<i32, ParseIntError> {
    s.parse::<i32>()
}

fn main() {
    match parser_nombre("42") {
        Ok(n) => println!("Nombre : {}", n),
        Err(e) => println!("Erreur : {}", e),
    }

    match parser_nombre("abc") {
        Ok(n) => println!("Nombre : {}", n),
        Err(e) => println!("Erreur : {}", e),
    }
}
```

### `map` et `map_err` sur Result

```rust
fn main() {
    let ok_val: Result<i32, String> = Ok(5);
    let err_val: Result<i32, String> = Err(String::from("erreur"));

    // map : transforme la valeur Ok
    let doubled = ok_val.map(|n| n * 2);
    println!("{:?}", doubled);  // Ok(10)

    // map_err : transforme l'erreur
    let better_err = err_val.map_err(|e| format!("ERREUR: {}", e));
    println!("{:?}", better_err);  // Err("ERREUR: erreur")
}
```

### L'operateur `?` avec Result

L'operateur `?` extrait `Ok` ou retourne `Err` immediatement :

```rust
use std::num::ParseIntError;

fn doubler_texte(s: &str) -> Result<i32, ParseIntError> {
    let n = s.parse::<i32>()?;  // Retourne Err si echec
    Ok(n * 2)
}

fn main() {
    println!("{:?}", doubler_texte("21"));   // Ok(42)
    println!("{:?}", doubler_texte("abc"));  // Err(...)
}
```

## Types d'erreur personnalises

```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum MonErreur {
    ParseError(ParseIntError),
    TropGrand(i32),
    TropPetit(i32),
}

impl fmt::Display for MonErreur {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MonErreur::ParseError(e) => write!(f, "Erreur de parsing : {}", e),
            MonErreur::TropGrand(n) => write!(f, "{} est trop grand (max 100)", n),
            MonErreur::TropPetit(n) => write!(f, "{} est trop petit (min 1)", n),
        }
    }
}

// Conversion automatique de ParseIntError vers MonErreur
impl From<ParseIntError> for MonErreur {
    fn from(e: ParseIntError) -> Self {
        MonErreur::ParseError(e)
    }
}

fn valider_nombre(s: &str) -> Result<i32, MonErreur> {
    let n: i32 = s.parse()?;  // Utilise From<ParseIntError>
    if n > 100 {
        Err(MonErreur::TropGrand(n))
    } else if n < 1 {
        Err(MonErreur::TropPetit(n))
    } else {
        Ok(n)
    }
}

fn main() {
    for input in &["42", "0", "200", "abc"] {
        match valider_nombre(input) {
            Ok(n) => println!("{} -> OK : {}", input, n),
            Err(e) => println!("{} -> Erreur : {}", input, e),
        }
    }
}
```

## `Box<dyn Error>` - Erreurs generiques

Quand vous ne voulez pas definir un type d'erreur personnalise :

```rust
use std::error::Error;
use std::num::ParseIntError;

fn operation_complexe(s: &str) -> Result<i32, Box<dyn Error>> {
    let n = s.parse::<i32>()?;
    if n == 0 {
        return Err("Division par zero impossible".into());
    }
    Ok(100 / n)
}

fn main() {
    match operation_complexe("5") {
        Ok(r) => println!("Resultat : {}", r),
        Err(e) => println!("Erreur : {}", e),
    }

    match operation_complexe("0") {
        Ok(r) => println!("Resultat : {}", r),
        Err(e) => println!("Erreur : {}", e),
    }
}
```

## Iterer sur des Result

```rust
fn main() {
    let entrees = vec!["1", "2", "abc", "4", "xyz"];

    // collect() sur des Result : s'arrete a la premiere erreur
    let resultats: Result<Vec<i32>, _> = entrees.iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("collect Result : {:?}", resultats);  // Err(...)

    // filter_map : ignore les erreurs
    let valides: Vec<i32> = entrees.iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect();
    println!("filter_map : {:?}", valides);  // [1, 2, 4]

    // partition : separe Ok et Err
    let (oks, errs): (Vec<_>, Vec<_>) = entrees.iter()
        .map(|s| s.parse::<i32>())
        .partition(Result::is_ok);
    let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();
    let errs: Vec<_> = errs.into_iter().map(Result::unwrap_err).collect();
    println!("Succes : {:?}", oks);
    println!("Erreurs : {:?}", errs);
}
```

## Resume

| Concept | Type | Usage |
|---------|------|-------|
| `panic!` | - | Erreur irrecuperable, arret du programme |
| `Option<T>` | `Some(T)` / `None` | Valeur optionnelle |
| `Result<T, E>` | `Ok(T)` / `Err(E)` | Operation pouvant echouer |
| `?` | Operateur | Propagation d'erreur (early return) |
| `map` | Methode | Transformer la valeur interne |
| `and_then` | Methode | Chainer des operations qui retournent Option/Result |
| `unwrap_or` | Methode | Valeur par defaut si None/Err |
| `From` | Trait | Conversion automatique entre erreurs |
| `Box<dyn Error>` | Type | Type d'erreur generique |
