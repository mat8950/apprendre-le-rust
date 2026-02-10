# 03 - Types personnalises (Custom Types)

> Ref: [Rust by Example - Custom Types](https://doc.rust-lang.org/rust-by-example/custom_types.html)

## Structures (`struct`)

Rust propose trois formes de structures :

### Struct classique (avec champs nommes)

```rust
#[derive(Debug)]
struct Voiture {
    marque: String,
    modele: String,
    annee: u16,
    km: u32,
}

fn main() {
    let v = Voiture {
        marque: String::from("Renault"),
        modele: String::from("Clio"),
        annee: 2020,
        km: 45_000,
    };

    println!("Marque : {}", v.marque);
    println!("Annee : {}", v.annee);
    println!("Debug : {:?}", v);
}
```

### Syntaxe de mise a jour (`..`)

On peut creer une nouvelle instance en reutilisant les champs d'une autre :

```rust
fn main() {
    let v1 = Voiture {
        marque: String::from("Peugeot"),
        modele: String::from("208"),
        annee: 2019,
        km: 60_000,
    };

    // On ne change que le kilometrage, le reste vient de v1
    let v2 = Voiture {
        km: 65_000,
        ..v1
    };
    // Attention : v1 n'est plus utilisable ici car `marque` et `modele`
    // (de type String) ont ete deplaces dans v2
}
```

### Destructuration

```rust
fn main() {
    let v = Voiture {
        marque: String::from("Citroen"),
        modele: String::from("C3"),
        annee: 2021,
        km: 30_000,
    };

    let Voiture { marque, annee, .. } = v;
    // On extrait seulement marque et annee, le reste est ignore avec `..`
    println!("{} ({})", marque, annee);
}
```

### Tuple struct

Une struct dont les champs n'ont pas de nom, accessible par index :

```rust
#[derive(Debug)]
struct Rgb(u8, u8, u8);

#[derive(Debug)]
struct Point(f64, f64);

fn main() {
    let rouge = Rgb(255, 0, 0);
    println!("Rouge : ({}, {}, {})", rouge.0, rouge.1, rouge.2);

    let p = Point(3.0, 4.0);
    println!("Point : {:?}", p);
}
```

C'est utile pour creer un **newtype** : un type distinct meme s'il contient le meme type sous-jacent :

```rust
struct Metres(f64);
struct Kilometres(f64);
// Metres et Kilometres sont des types differents,
// on ne peut pas les melanger par erreur.
```

### Unit struct

Une struct sans champs, utile comme marqueur :

```rust
struct Vide;

fn main() {
    let _v = Vide;
}
```

---

## Enumerations (`enum`)

Un `enum` definit un type qui peut avoir **plusieurs variantes**. Chaque variante peut contenir des donnees differentes :

```rust
#[derive(Debug)]
enum Message {
    Quitter,                       // Variante sans donnee (unit)
    Texte(String),                 // Variante avec une donnee
    Position { x: i32, y: i32 },   // Variante avec champs nommes
    Couleur(u8, u8, u8),           // Variante de type tuple
}

fn main() {
    let m1 = Message::Quitter;
    let m2 = Message::Texte(String::from("Bonjour"));
    let m3 = Message::Position { x: 10, y: 20 };
    let m4 = Message::Couleur(255, 128, 0);

    println!("{:?}", m2);
}
```

### `match` sur un enum

Le `match` est le moyen standard de traiter un enum. Il doit etre **exhaustif** (couvrir toutes les variantes) :

```rust
fn traiter(msg: Message) {
    match msg {
        Message::Quitter => println!("On quitte !"),
        Message::Texte(t) => println!("Texte : {}", t),
        Message::Position { x, y } => println!("Position : ({}, {})", x, y),
        Message::Couleur(r, g, b) => println!("Couleur : rgb({}, {}, {})", r, g, b),
    }
}
```

### `use` pour raccourcir les noms

```rust
#[derive(Debug)]
enum Saison {
    Printemps,
    Ete,
    Automne,
    Hiver,
}

fn main() {
    use Saison::*; // Importe toutes les variantes

    let s = Automne; // Plus besoin de Saison::Automne
    match s {
        Printemps => println!("Les fleurs !"),
        Ete => println!("La chaleur !"),
        Automne => println!("Les feuilles !"),
        Hiver => println!("La neige !"),
    }
}
```

### Enums C-like (avec valeurs entieres)

```rust
#[derive(Debug)]
enum Direction {
    Nord = 0,
    Est = 1,
    Sud = 2,
    Ouest = 3,
}

fn main() {
    println!("Nord = {}", Direction::Nord as i32);   // 0
    println!("Sud  = {}", Direction::Sud as i32);    // 2
}
```

Si on ne precise pas les valeurs, Rust numerate a partir de 0 :

```rust
enum Couleur {
    Rouge,   // 0
    Vert,    // 1
    Bleu,    // 2
}
```

### Exemple avance : liste chainee avec `Box`

Un `enum` peut se referer a lui-meme avec `Box` (allocation sur le tas) :

```rust
#[derive(Debug)]
enum Liste {
    Element(i32, Box<Liste>),
    Vide,
}

fn main() {
    use Liste::*;

    // Construction : 1 -> 2 -> 3 -> Vide
    let liste = Element(1, Box::new(
        Element(2, Box::new(
            Element(3, Box::new(Vide))
        ))
    ));

    println!("{:?}", liste);
}
```

`Box<T>` est necessaire car sinon la taille de l'enum serait infinie (une liste contient une liste qui contient une liste...). `Box` fournit un pointeur de taille fixe vers des donnees allouees sur le tas.

---

## Constantes : `const` et `static`

### `const` : constante de compilation

```rust
const MAX_JOUEURS: u32 = 100;
const PI: f64 = 3.141_592_653_589_793;

fn main() {
    println!("Maximum : {} joueurs", MAX_JOUEURS);
    println!("Pi = {}", PI);
}
```

- Toujours en `UPPER_SNAKE_CASE`
- Le type **doit** etre annote explicitement
- Evaluee a la compilation
- Peut etre definie dans n'importe quel scope (y compris a l'interieur d'une fonction)

### `static` : variable globale

```rust
static LANGUE: &str = "Francais";
static mut COMPTEUR: u32 = 0; // Mutable, mais dangereux !

fn main() {
    println!("Langue : {}", LANGUE);

    // L'acces a un static mut est unsafe
    unsafe {
        COMPTEUR += 1;
        println!("Compteur : {}", COMPTEUR);
    }
}
```

- Possede une **adresse memoire fixe** pendant toute l'execution
- A une duree de vie `'static` (toute la duree du programme)
- `static mut` est possible mais necessite `unsafe`

### `const` vs `static`

| | `const` | `static` |
|---|---|---|
| Adresse memoire | Non (inline partout) | Oui (fixe) |
| Duree de vie | Compile-time | `'static` (tout le programme) |
| Mutable | Jamais | Possible avec `unsafe` |
| Usage typique | Constantes pures | Donnees globales partagees |

---

## Resume

| Concept | Syntaxe | Exemple |
|---|---|---|
| Struct classique | `struct Nom { champ: Type }` | `struct Point { x: f64, y: f64 }` |
| Tuple struct | `struct Nom(Type1, Type2)` | `struct Rgb(u8, u8, u8)` |
| Unit struct | `struct Nom;` | `struct Marqueur;` |
| Enum | `enum Nom { Var1, Var2(T) }` | `enum Option { Some(T), None }` |
| C-like enum | `enum Nom { A = 0, B = 1 }` | `enum Dir { Nord = 0, Sud = 1 }` |
| Constante | `const NOM: Type = val;` | `const PI: f64 = 3.14;` |
| Variable globale | `static NOM: Type = val;` | `static LANG: &str = "FR";` |
| Mise a jour struct | `Nom { champ, ..autre }` | reutilise les autres champs |
| Match | `match val { Var => ... }` | exhaustif obligatoire |
