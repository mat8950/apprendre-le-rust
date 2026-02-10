# 14 - Generiques

> Reference : [Rust by Example - Generics](https://doc.rust-lang.org/rust-by-example/generics.html)

## Introduction

Les **generiques** permettent d'ecrire du code qui fonctionne avec plusieurs types differents sans duplication. En Rust, les generiques sont resolus a la compilation (monomorphisation), donc il n'y a aucun cout a l'execution.

## Fonctions generiques

On declare un parametre de type entre chevrons `<T>` :

```rust
fn afficher<T: std::fmt::Display>(valeur: T) {
    println!("Valeur : {}", valeur);
}

fn main() {
    afficher(42);          // T = i32
    afficher("bonjour");   // T = &str
    afficher(3.14);        // T = f64
}
```

## Structs generiques

```rust
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// Point avec deux types differents
#[derive(Debug)]
struct PointMixte<T, U> {
    x: T,
    y: U,
}

fn main() {
    let entier = Point { x: 5, y: 10 };
    let flottant = Point { x: 1.0, y: 4.0 };
    let mixte = PointMixte { x: 5, y: 3.14 };

    println!("{:?}, {:?}, {:?}", entier, flottant, mixte);
}
```

## Impl avec generiques

On peut implementer des methodes sur des types generiques :

```rust
#[derive(Debug)]
struct Boite<T> {
    contenu: T,
}

impl<T> Boite<T> {
    fn new(contenu: T) -> Self {
        Boite { contenu }
    }

    fn contenu(&self) -> &T {
        &self.contenu
    }
}

// Implementation specifique pour un type precis
impl Boite<f64> {
    fn arrondir(&self) -> f64 {
        self.contenu.round()
    }
}

fn main() {
    let b = Boite::new(3.7);
    println!("Contenu : {}", b.contenu());
    println!("Arrondi : {}", b.arrondir()); // Seulement pour Boite<f64>
}
```

## Trait bounds (contraintes de traits)

On peut restreindre les types generiques a ceux qui implementent certains traits :

```rust
use std::fmt::Display;

// T doit implementer Display
fn afficher_info<T: Display>(valeur: T) {
    println!("Info : {}", valeur);
}

// T doit implementer Display ET PartialOrd
fn afficher_max<T: Display + PartialOrd>(a: T, b: T) {
    if a >= b {
        println!("Le plus grand : {}", a);
    } else {
        println!("Le plus grand : {}", b);
    }
}
```

## Clauses `where`

Pour les signatures complexes, la clause `where` ameliore la lisibilite :

```rust
use std::fmt::{Display, Debug};

// Sans where (difficile a lire)
fn fonction_complexe<T: Display + Clone, U: Debug + PartialEq>(t: T, u: U) {
    println!("{} {:?}", t, u);
}

// Avec where (plus lisible)
fn fonction_claire<T, U>(t: T, u: U)
where
    T: Display + Clone,
    U: Debug + PartialEq,
{
    println!("{} {:?}", t, u);
}
```

## Pattern Newtype

Le pattern Newtype consiste a envelopper un type dans un tuple struct pour lui donner une identite distincte :

```rust
struct Metres(f64);
struct Kilometres(f64);

impl Metres {
    fn en_kilometres(&self) -> Kilometres {
        Kilometres(self.0 / 1000.0)
    }
}

fn main() {
    let distance = Metres(1500.0);
    let km = distance.en_kilometres();
    println!("{} metres = {} kilometres", distance.0, km.0);
}
```

## Types associes dans les traits

Au lieu d'un parametre generique sur le trait, on peut utiliser un **type associe** :

```rust
trait Convertisseur {
    type Sortie;

    fn convertir(&self) -> Self::Sortie;
}

struct Celsius(f64);

impl Convertisseur for Celsius {
    type Sortie = f64; // Fahrenheit comme f64

    fn convertir(&self) -> Self::Sortie {
        self.0 * 9.0 / 5.0 + 32.0
    }
}

fn main() {
    let temp = Celsius(100.0);
    println!("{}C = {}F", temp.0, temp.convertir());
}
```

## PhantomData

`PhantomData<T>` permet d'utiliser un parametre de type generique sans stocker de valeur de ce type. Utile pour le systeme de types :

```rust
use std::marker::PhantomData;

struct Metres;
struct Kilometres;

struct Distance<Unite> {
    valeur: f64,
    _unite: PhantomData<Unite>,
}

impl<U> Distance<U> {
    fn new(valeur: f64) -> Self {
        Distance {
            valeur,
            _unite: PhantomData,
        }
    }
}

impl Distance<Metres> {
    fn en_kilometres(self) -> Distance<Kilometres> {
        Distance::new(self.valeur / 1000.0)
    }
}

fn main() {
    let d: Distance<Metres> = Distance::new(5000.0);
    let d_km = d.en_kilometres();
    println!("Distance : {} km", d_km.valeur);
}
```

## Resume

| Concept | Syntaxe | Utilisation |
|---------|---------|-------------|
| Fonction generique | `fn f<T>(x: T)` | Code reutilisable |
| Struct generique | `struct S<T> { ... }` | Conteneurs flexibles |
| Trait bound | `<T: Trait>` | Contraindre les types |
| Multiple bounds | `<T: A + B>` | Plusieurs contraintes |
| Where clause | `where T: Trait` | Lisibilite |
| Type associe | `type Output;` | Un seul type par impl |
| PhantomData | `PhantomData<T>` | Type sans valeur |
