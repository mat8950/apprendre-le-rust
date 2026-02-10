# 09 - Fonctions

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/fn.html](https://doc.rust-lang.org/rust-by-example/fn.html)

## Introduction

Les fonctions sont declarees avec le mot-cle `fn`. Les types des parametres et du retour doivent etre annotes explicitement. La derniere expression (sans `;`) est la valeur de retour.

## Syntaxe de base

```rust
// Fonction sans retour (retourne implicitement ())
fn saluer(nom: &str) {
    println!("Bonjour, {} !", nom);
}

// Fonction avec retour
fn addition(a: i32, b: i32) -> i32 {
    a + b  // pas de ; = valeur retournee
}

// Fonction avec return explicite (pour un retour anticipe)
fn valeur_absolue(x: i32) -> i32 {
    if x < 0 {
        return -x;  // retour anticipe
    }
    x  // retour implicite
}

fn main() {
    saluer("Rust");
    let somme = addition(3, 4);
    println!("3 + 4 = {}", somme);
    println!("|(-5)| = {}", valeur_absolue(-5));
}
```

## Methodes avec `impl`

Les methodes sont des fonctions attachees a un type via un bloc `impl`. Le premier parametre est `self` sous differentes formes :

- `&self` : emprunte la valeur (lecture seule)
- `&mut self` : emprunte la valeur de maniere mutable
- `self` : prend possession de la valeur (la consomme)

```rust
struct Rectangle {
    largeur: f64,
    hauteur: f64,
}

impl Rectangle {
    // Fonction associee (pas de self) - comme un constructeur
    fn nouveau(largeur: f64, hauteur: f64) -> Self {
        Rectangle { largeur, hauteur }
    }

    // Methode avec &self (lecture seule)
    fn aire(&self) -> f64 {
        self.largeur * self.hauteur
    }

    // Methode avec &self
    fn perimetre(&self) -> f64 {
        2.0 * (self.largeur + self.hauteur)
    }

    // Methode avec &self
    fn est_carre(&self) -> bool {
        (self.largeur - self.hauteur).abs() < f64::EPSILON
    }

    // Methode avec &mut self (modifie l'objet)
    fn agrandir(&mut self, facteur: f64) {
        self.largeur *= facteur;
        self.hauteur *= facteur;
    }
}

fn main() {
    let mut rect = Rectangle::nouveau(10.0, 5.0);

    println!("Aire : {}", rect.aire());           // 50.0
    println!("Perimetre : {}", rect.perimetre());  // 30.0
    println!("Est carre ? {}", rect.est_carre());  // false

    rect.agrandir(2.0);
    println!("Nouvelle aire : {}", rect.aire());   // 200.0
}
```

## Closures (fermetures)

Les closures sont des fonctions anonymes qui peuvent **capturer** des variables de leur environnement.

### Syntaxe

```rust
fn main() {
    // Closure simple
    let ajouter_un = |x: i32| -> i32 { x + 1 };
    println!("{}", ajouter_un(5)); // 6

    // Les types peuvent etre inferes
    let doubler = |x| x * 2;
    println!("{}", doubler(5)); // 10

    // Closure multi-lignes
    let calculer = |a: i32, b: i32| {
        let somme = a + b;
        let produit = a * b;
        somme + produit
    };
    println!("{}", calculer(3, 4)); // 19
}
```

### Capture de variables

Les closures capturent les variables de leur environnement de trois facons :

```rust
fn main() {
    // 1. Capture par reference (&T) - Fn
    let texte = String::from("Bonjour");
    let afficher = || println!("{}", texte);  // emprunte texte
    afficher();
    println!("texte est toujours la : {}", texte);

    // 2. Capture par reference mutable (&mut T) - FnMut
    let mut compteur = 0;
    let mut incrementer = || {
        compteur += 1;  // emprunte compteur de maniere mutable
    };
    incrementer();
    incrementer();
    println!("Compteur : {}", compteur); // 2

    // 3. Capture par valeur (T) - FnOnce
    let nom = String::from("Rust");
    let consommer = move || {
        println!("Consomme : {}", nom);  // prend possession de nom
    };
    consommer();
    // nom n'est plus accessible ici (moved)
}
```

### Les traits `Fn`, `FnMut`, `FnOnce`

Chaque closure implemente un ou plusieurs de ces traits :

- **`Fn`** : peut etre appelee plusieurs fois, ne modifie rien (capture par `&T`)
- **`FnMut`** : peut etre appelee plusieurs fois, peut modifier les captures (capture par `&mut T`)
- **`FnOnce`** : ne peut etre appelee qu'une fois (capture par valeur `T`)

Hierarchie : `FnOnce` <- `FnMut` <- `Fn` (tout `Fn` est aussi `FnMut` et `FnOnce`)

### Closures comme parametres de fonction

```rust
// Accepte n'importe quelle closure Fn(i32) -> i32
fn appliquer_deux_fois<F: Fn(i32) -> i32>(f: F, valeur: i32) -> i32 {
    f(f(valeur))
}

fn main() {
    let doubler = |x| x * 2;
    let resultat = appliquer_deux_fois(doubler, 3);
    println!("Resultat : {}", resultat); // 12 (3 -> 6 -> 12)

    let ajouter_dix = |x| x + 10;
    let resultat2 = appliquer_deux_fois(ajouter_dix, 5);
    println!("Resultat : {}", resultat2); // 25 (5 -> 15 -> 25)
}
```

### Retourner une closure

Pour retourner une closure, on utilise `impl Fn(...)` ou `Box<dyn Fn(...)>` :

```rust
fn creer_multiplicateur(facteur: i32) -> impl Fn(i32) -> i32 {
    move |x| x * facteur
}

fn main() {
    let fois_trois = creer_multiplicateur(3);
    let fois_cinq = creer_multiplicateur(5);

    println!("4 * 3 = {}", fois_trois(4));  // 12
    println!("4 * 5 = {}", fois_cinq(4));   // 20
}
```

## Fonctions d'ordre superieur (Higher Order Functions)

Les fonctions d'ordre superieur prennent ou retournent des fonctions. L'ecosysteme d'iterateurs de Rust en fait un usage intensif.

### `map`, `filter`, `fold`

```rust
fn main() {
    let nombres = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // map : transformer chaque element
    let carres: Vec<i32> = nombres.iter()
        .map(|&x| x * x)
        .collect();
    println!("Carres : {:?}", carres);

    // filter : garder les elements qui satisfont une condition
    let pairs: Vec<&i32> = nombres.iter()
        .filter(|&&x| x % 2 == 0)
        .collect();
    println!("Pairs : {:?}", pairs);

    // fold : reduire a une seule valeur (comme reduce)
    let somme: i32 = nombres.iter()
        .fold(0, |acc, &x| acc + x);
    println!("Somme : {}", somme); // 55

    // Chainer les operations
    let resultat: i32 = nombres.iter()
        .filter(|&&x| x % 2 == 0)  // garder les pairs
        .map(|&x| x * x)            // les mettre au carre
        .sum();                      // les additionner
    println!("Somme des carres pairs : {}", resultat); // 4+16+36+64+100 = 220
}
```

### `any`, `all`, `find`, `position`

```rust
fn main() {
    let nombres = vec![1, 3, 5, 7, 8, 9];

    // any : au moins un element satisfait la condition ?
    let a_pair = nombres.iter().any(|&x| x % 2 == 0);
    println!("Contient un pair ? {}", a_pair); // true

    // all : tous les elements satisfont la condition ?
    let tous_positifs = nombres.iter().all(|&x| x > 0);
    println!("Tous positifs ? {}", tous_positifs); // true

    // find : trouver le premier element qui satisfait
    let premier_pair = nombres.iter().find(|&&x| x % 2 == 0);
    println!("Premier pair : {:?}", premier_pair); // Some(8)

    // position : trouver l'index du premier element
    let pos = nombres.iter().position(|&x| x == 7);
    println!("Position de 7 : {:?}", pos); // Some(3)
}
```

## Fonctions divergentes (`-> !`)

Une fonction divergente ne retourne **jamais**. Son type de retour est `!` (le type "never").

```rust
// panic! ne retourne jamais
fn echouer(message: &str) -> ! {
    panic!("Erreur fatale : {}", message);
}

// loop infinie sans break ne retourne jamais
fn boucle_infinie() -> ! {
    loop {
        // faire quelque chose indefiniment
    }
}

fn main() {
    let x: i32 = if true {
        42
    } else {
        echouer("impossible")  // ! peut etre converti en n'importe quel type
    };

    println!("x = {}", x);
}
```

## Resume

| Concept | Syntaxe | Exemple |
|---------|---------|---------|
| Fonction | `fn nom(p: T) -> R` | `fn carre(x: i32) -> i32 { x * x }` |
| Methode | `fn nom(&self)` dans `impl` | `fn aire(&self) -> f64` |
| Fonction associee | `fn nom()` dans `impl` | `fn nouveau() -> Self` |
| Closure | `\|args\| expr` | `\|x\| x + 1` |
| Capture `move` | `move \|\| ...` | `move \|\| println!("{}", var)` |
| HOF | `.map()`, `.filter()`, etc. | `v.iter().map(\|x\| x*2).collect()` |
| Divergente | `-> !` | `fn f() -> ! { panic!() }` |
