# 16 - Traits

> Reference : [Rust by Example - Traits](https://doc.rust-lang.org/rust-by-example/trait.html)

## Introduction

Les **traits** definissent un comportement partage entre differents types. Ils sont similaires aux interfaces dans d'autres langages, mais plus puissants grace aux implementations par defaut et a la resolution statique.

## Definition et implementation

```rust
trait Animal {
    // Methode requise (pas d'implementation par defaut)
    fn nom(&self) -> &str;

    // Methode avec implementation par defaut
    fn crier(&self) -> String {
        format!("{} fait un bruit", self.nom())
    }
}

struct Chat {
    nom: String,
}

impl Animal for Chat {
    fn nom(&self) -> &str {
        &self.nom
    }

    // On surcharge l'implementation par defaut
    fn crier(&self) -> String {
        format!("{} fait Miaou !", self.nom)
    }
}

struct Poisson {
    nom: String,
}

impl Animal for Poisson {
    fn nom(&self) -> &str {
        &self.nom
    }
    // crier() utilise l'implementation par defaut
}

fn main() {
    let chat = Chat { nom: String::from("Felix") };
    let poisson = Poisson { nom: String::from("Nemo") };

    println!("{}", chat.crier());    // "Felix fait Miaou !"
    println!("{}", poisson.crier()); // "Nemo fait un bruit"
}
```

## Derive - Implementation automatique

L'attribut `#[derive]` genere automatiquement l'implementation de certains traits :

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1;           // Copy (pas de move)
    let p3 = p1.clone();   // Clone explicite
    println!("{:?}", p1);  // Debug
    assert_eq!(p1, p2);    // PartialEq + Eq

    let defaut = Point::default();  // Default : {x: 0, y: 0}
    println!("Defaut : {:?}", defaut);
}
```

## Dispatch dynamique avec `dyn Trait`

Le dispatch dynamique permet le polymorphisme a l'execution avec `Box<dyn Trait>` :

```rust
trait Forme {
    fn aire(&self) -> f64;
    fn description(&self) -> String;
}

struct Cercle { rayon: f64 }
struct Rectangle { largeur: f64, hauteur: f64 }

impl Forme for Cercle {
    fn aire(&self) -> f64 {
        std::f64::consts::PI * self.rayon * self.rayon
    }
    fn description(&self) -> String {
        format!("Cercle de rayon {}", self.rayon)
    }
}

impl Forme for Rectangle {
    fn aire(&self) -> f64 {
        self.largeur * self.hauteur
    }
    fn description(&self) -> String {
        format!("Rectangle {}x{}", self.largeur, self.hauteur)
    }
}

fn main() {
    // Vec de trait objects : types heterogenes
    let formes: Vec<Box<dyn Forme>> = vec![
        Box::new(Cercle { rayon: 5.0 }),
        Box::new(Rectangle { largeur: 3.0, hauteur: 4.0 }),
        Box::new(Cercle { rayon: 1.0 }),
    ];

    for forme in &formes {
        println!("{} - Aire : {:.2}", forme.description(), forme.aire());
    }
}
```

## Surcharge d'operateurs (Operator Overloading)

On peut surcharger les operateurs en implementant les traits de `std::ops` :

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vecteur {
    x: f64,
    y: f64,
}

impl Add for Vecteur {
    type Output = Vecteur;

    fn add(self, other: Vecteur) -> Vecteur {
        Vecteur {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    let v1 = Vecteur { x: 1.0, y: 2.0 };
    let v2 = Vecteur { x: 3.0, y: 4.0 };
    let v3 = v1 + v2;  // Utilise notre impl Add
    println!("{:?} + {:?} = {:?}", v1, v2, v3);
}
```

## Le trait Drop (destructeur)

Le trait `Drop` permet de definir un comportement personnalise quand une valeur est liberee :

```rust
struct Connexion {
    nom: String,
}

impl Drop for Connexion {
    fn drop(&mut self) {
        println!("Fermeture de la connexion : {}", self.nom);
    }
}

fn main() {
    let _c1 = Connexion { nom: String::from("base_de_donnees") };
    let _c2 = Connexion { nom: String::from("cache") };
    println!("Connexions ouvertes");
    // Les connexions sont fermees automatiquement en sortie de portee
    // dans l'ordre inverse : cache d'abord, puis base_de_donnees
}
```

## Le trait Iterator

Le trait `Iterator` necessite l'implementation de la methode `next()` :

```rust
struct Compteur {
    debut: u32,
    fin: u32,
    actuel: u32,
}

impl Compteur {
    fn new(debut: u32, fin: u32) -> Self {
        Compteur { debut, fin, actuel: debut }
    }
}

impl Iterator for Compteur {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.actuel < self.fin {
            let valeur = self.actuel;
            self.actuel += 1;
            Some(valeur)
        } else {
            None
        }
    }
}

fn main() {
    let compteur = Compteur::new(1, 6);
    for n in compteur {
        print!("{} ", n);
    }
    println!();
    // Affiche : 1 2 3 4 5

    // On peut utiliser les methodes d'Iterator
    let somme: u32 = Compteur::new(1, 11).sum();
    println!("Somme 1..10 = {}", somme);
}
```

## `impl Trait` dans les parametres et retours

```rust
use std::fmt::Display;

// En parametre : accepte tout type impl Display
fn afficher(item: &impl Display) {
    println!("Valeur : {}", item);
}

// En retour : retourne un type concret qui impl Iterator
fn nombres_pairs(max: i32) -> impl Iterator<Item = i32> {
    (0..max).filter(|n| n % 2 == 0)
}

fn main() {
    afficher(&42);
    afficher(&"bonjour");

    for n in nombres_pairs(10) {
        print!("{} ", n);
    }
    println!();
}
```

## Clone vs Copy

```rust
// Copy : duplication bit a bit, implicite (types simples uniquement)
#[derive(Copy, Clone)]
struct Position { x: i32, y: i32 }

// Clone : duplication explicite (peut etre couteux)
#[derive(Clone)]
struct Donnees { contenu: Vec<u8> }

fn main() {
    let p1 = Position { x: 1, y: 2 };
    let p2 = p1;  // Copy implicite, p1 toujours valide
    println!("{}, {}", p1.x, p2.x);

    let d1 = Donnees { contenu: vec![1, 2, 3] };
    let d2 = d1.clone();  // Clone explicite necessaire
    // let d3 = d1;        // Move ! d1 ne serait plus valide
    println!("{:?}", d2.contenu);
}
```

## Supertraits

Un trait peut exiger qu'un autre trait soit implemente :

```rust
use std::fmt;

// Affichable requiert que Display soit implemente
trait Affichable: fmt::Display {
    fn afficher_en_boite(&self) {
        let s = format!("{}", self);
        let ligne = "=".repeat(s.len() + 4);
        println!("{}", ligne);
        println!("| {} |", s);
        println!("{}", ligne);
    }
}

struct Titre(String);

impl fmt::Display for Titre {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Affichable for Titre {}

fn main() {
    let t = Titre(String::from("Rust"));
    t.afficher_en_boite();
}
```

## Desambiguation (Fully Qualified Syntax)

Quand plusieurs traits ont des methodes du meme nom :

```rust
trait Pilote {
    fn nom(&self) -> String;
}

trait Sorcier {
    fn nom(&self) -> String;
}

struct Personne;

impl Pilote for Personne {
    fn nom(&self) -> String { String::from("Capitaine") }
}

impl Sorcier for Personne {
    fn nom(&self) -> String { String::from("Gandalf") }
}

impl Personne {
    fn nom(&self) -> String { String::from("Jean") }
}

fn main() {
    let p = Personne;
    println!("{}", p.nom());                      // "Jean" (methode directe)
    println!("{}", Pilote::nom(&p));               // "Capitaine"
    println!("{}", Sorcier::nom(&p));              // "Gandalf"
    println!("{}", <Personne as Pilote>::nom(&p)); // "Capitaine" (fully qualified)
}
```

## Resume

| Concept | Description |
|---------|-------------|
| `trait T { }` | Definir un comportement partage |
| `impl T for S` | Implementer un trait pour un type |
| `#[derive(...)]` | Implementation automatique |
| `dyn Trait` | Dispatch dynamique (polymorphisme) |
| `impl Trait` | Dispatch statique (parametre/retour) |
| `std::ops::Add` | Surcharge d'operateurs |
| `Drop` | Destructeur personnalise |
| `Iterator` | Iteration personnalisee |
| `Clone` / `Copy` | Duplication explicite / implicite |
| Supertraits | Trait qui en requiert un autre |
