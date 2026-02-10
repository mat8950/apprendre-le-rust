# 17 - Macros

> Reference : [Rust by Example - Macros](https://doc.rust-lang.org/rust-by-example/macros.html)

## Introduction

Les **macros** en Rust permettent la metaprogrammation : ecrire du code qui genere du code. Contrairement aux fonctions, les macros sont developpees a la compilation et peuvent accepter un nombre variable d'arguments. On les identifie par le `!` : `println!()`, `vec![]`, etc.

## Syntaxe de base : `macro_rules!`

```rust
macro_rules! dis_bonjour {
    () => {
        println!("Bonjour !");
    };
}

fn main() {
    dis_bonjour!();  // "Bonjour !"
}
```

## Designateurs (types de fragments)

Les designateurs specifient quel type de fragment syntaxique la macro accepte :

| Designateur | Description | Exemple |
|-------------|-------------|---------|
| `expr` | Expression | `1 + 2`, `x`, `fonction()` |
| `ident` | Identifiant | `nom_variable`, `MaStruct` |
| `ty` | Type | `i32`, `String`, `Vec<u8>` |
| `pat` | Pattern | `_`, `Some(x)`, `1..=5` |
| `stmt` | Statement | `let x = 5;` |
| `block` | Bloc | `{ ... }` |
| `literal` | Literal | `42`, `"texte"`, `true` |
| `path` | Chemin | `std::fmt::Display` |
| `tt` | Token tree | N'importe quel token |

```rust
// $nom est un designateur de type `expr` (expression)
macro_rules! afficher_valeur {
    ($nom:expr) => {
        println!("Valeur = {}", $nom);
    };
}

// $nom est un ident, $val est une expr
macro_rules! creer_variable {
    ($nom:ident, $val:expr) => {
        let $nom = $val;
    };
}

fn main() {
    afficher_valeur!(42);
    afficher_valeur!(2 + 3);

    creer_variable!(x, 100);
    println!("x = {}", x);
}
```

## Surcharge de patterns (Overloading)

Une macro peut avoir **plusieurs bras** (arms) pour accepter differentes syntaxes :

```rust
macro_rules! saluer {
    // Sans argument
    () => {
        println!("Bonjour, inconnu !");
    };
    // Avec un nom
    ($nom:expr) => {
        println!("Bonjour, {} !", $nom);
    };
    // Avec un nom et un titre
    ($titre:expr, $nom:expr) => {
        println!("Bonjour, {} {} !", $titre, $nom);
    };
}

fn main() {
    saluer!();                    // "Bonjour, inconnu !"
    saluer!("Alice");             // "Bonjour, Alice !"
    saluer!("Docteur", "House");  // "Bonjour, Docteur House !"
}
```

## Repetition

Les macros peuvent repeter des patterns avec `$(...)*` (zero ou plus) et `$(...)+` (un ou plus) :

```rust
// Macro qui cree un Vec avec les elements fournis
macro_rules! mon_vec {
    // $( $element:expr ),* = zero ou plusieurs expressions separees par des virgules
    ( $( $element:expr ),* ) => {
        {
            let mut v = Vec::new();
            $( v.push($element); )*
            v
        }
    };
}

fn main() {
    let v = mon_vec![1, 2, 3, 4, 5];
    println!("{:?}", v);

    let vide: Vec<i32> = mon_vec![];
    println!("{:?}", vide);
}
```

### Repetition avec separateurs

```rust
// Macro pour creer un HashMap
macro_rules! hashmap {
    // $cle => $valeur, repete avec virgule
    ( $( $cle:expr => $valeur:expr ),* $(,)? ) => {
        {
            let mut map = std::collections::HashMap::new();
            $( map.insert($cle, $valeur); )*
            map
        }
    };
}

fn main() {
    let scores = hashmap! {
        "Alice" => 95,
        "Bob" => 87,
        "Charlie" => 92,
    };
    println!("{:?}", scores);
}
```

## DRY (Don't Repeat Yourself)

Les macros permettent d'eviter la repetition de code :

```rust
// Au lieu d'ecrire de nombreuses fonctions similaires :
macro_rules! impl_affichage {
    ($($t:ty),*) => {
        $(
            impl Affichable for $t {
                fn afficher(&self) {
                    println!("[{}] {}", stringify!($t), self);
                }
            }
        )*
    };
}

trait Affichable {
    fn afficher(&self);
}

impl_affichage!(i32, f64, String, &str);

fn main() {
    42_i32.afficher();       // "[i32] 42"
    3.14_f64.afficher();     // "[f64] 3.14"
    "hello".afficher();      // "[&str] hello"
}
```

> `stringify!()` convertit un identifiant ou expression en chaine de caracteres a la compilation.

## DSL (Domain Specific Language)

Les macros permettent de creer des mini-langages specifiques a un domaine :

```rust
macro_rules! calculer {
    (ajouter $a:expr et $b:expr) => {
        $a + $b
    };
    (multiplier $a:expr par $b:expr) => {
        $a * $b
    };
}

fn main() {
    let somme = calculer!(ajouter 5 et 3);
    let produit = calculer!(multiplier 4 par 7);
    println!("5 + 3 = {}", somme);
    println!("4 * 7 = {}", produit);
}
```

## Macros variadiques

Grace a la repetition, les macros Rust sont naturellement variadiques :

```rust
macro_rules! log_debug {
    // Un seul argument
    ($msg:expr) => {
        println!("[DEBUG] {}", $msg);
    };
    // Message avec arguments formattables
    ($fmt:expr, $($arg:expr),+) => {
        println!(concat!("[DEBUG] ", $fmt), $($arg),+);
    };
}

fn main() {
    log_debug!("Demarrage");
    log_debug!("Utilisateur {} connecte (id: {})", "Alice", 42);
}
```

## Bonnes pratiques

1. **Preferez les fonctions** quand c'est possible - les macros sont plus complexes a deboguer
2. **Documentez vos macros** avec des exemples d'utilisation
3. **Utilisez `stringify!()`** pour le debogage (affiche le code source)
4. **Testez chaque bras** de votre macro
5. **`$(,)?`** a la fin pour accepter une virgule finale optionnelle

## Resume

| Concept | Syntaxe | Usage |
|---------|---------|-------|
| Declaration | `macro_rules! nom { }` | Definir une macro |
| Designateur | `$x:expr`, `$x:ident`, etc. | Capturer des fragments |
| Surcharge | Plusieurs `() => { };` bras | Differentes syntaxes |
| Repetition | `$($x:expr),*` | Zero ou plus |
| Repetition+ | `$($x:expr),+` | Un ou plus |
| DRY | Generer du code repetitif | Eviter la duplication |
| DSL | Syntaxe personnalisee | Mini-langages |
| `stringify!()` | `stringify!(expr)` | Code en &str |
