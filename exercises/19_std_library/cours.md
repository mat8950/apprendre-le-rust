# 19 - Types de la Bibliothèque Standard

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/std.html](https://doc.rust-lang.org/rust-by-example/std.html)

La bibliothèque standard de Rust (`std`) fournit un grand nombre de types et de fonctionnalités essentiels. Ce chapitre couvre les types les plus importants : `Box`, `Vec`, `String`, `Option`, `Result`, `HashMap`, `Rc` et `Arc`.

---

## Box, Stack et Heap

`Box<T>` permet d'allouer des données sur le **heap** (tas) plutôt que sur la **stack** (pile). C'est utile pour :
- Les types de taille inconnue à la compilation (types récursifs)
- Le transfert de propriété de grandes données sans copie

```rust
fn main() {
    // Valeur allouée sur le heap
    let val_heap = Box::new(42);
    println!("Valeur sur le heap : {}", val_heap);

    // Type récursif : impossible sans Box
    enum Liste {
        Elem(i32, Box<Liste>),
        Vide,
    }

    let liste = Liste::Elem(1, Box::new(Liste::Elem(2, Box::new(Liste::Vide))));
}
```

Quand un `Box` sort du scope, la mémoire heap est automatiquement libérée (grâce au trait `Drop`).

---

## Vecteurs - Vec<T>

Un `Vec<T>` est un tableau dynamique redimensionnable. Les éléments sont stockés de manière contiguë en mémoire sur le heap.

```rust
fn main() {
    // Création
    let mut nombres = Vec::new();
    nombres.push(1);
    nombres.push(2);
    nombres.push(3);

    // Macro vec!
    let nombres2 = vec![10, 20, 30];

    // Accès par index (panique si hors bornes)
    println!("Premier : {}", nombres[0]);

    // Accès sûr avec get() -> Option<&T>
    match nombres.get(10) {
        Some(val) => println!("Valeur : {}", val),
        None => println!("Index hors bornes !"),
    }

    // Itération
    for n in &nombres {
        println!("{}", n);
    }

    // pop() retire le dernier élément -> Option<T>
    let dernier = nombres.pop(); // Some(3)

    // map, filter, collect (via itérateurs)
    let doubles: Vec<i32> = nombres2.iter().map(|x| x * 2).collect();
    let grands: Vec<&i32> = nombres2.iter().filter(|&&x| x > 15).collect();

    println!("Doubles : {:?}", doubles);   // [20, 40, 60]
    println!("Grands : {:?}", grands);      // [20, 30]
}
```

---

## String vs &str

Rust a deux types principaux de chaînes :

| Type | Description | Propriétaire ? | Mutable ? |
|------|------------|----------------|-----------|
| `String` | Chaîne allouée sur le heap | Oui | Oui |
| `&str` | Référence (slice) vers une chaîne | Non | Non |

```rust
fn main() {
    // &str : littéral de chaîne (stocké dans le binaire)
    let salut: &str = "Bonjour";

    // String : chaîne possédée, sur le heap
    let mut message = String::from("Bonjour");
    message.push_str(" le monde");
    message.push('!');

    // Conversion &str -> String
    let s: String = "texte".to_string();
    let s2: String = String::from("texte");

    // Conversion String -> &str (déréférencement automatique)
    let slice: &str = &message;

    // Concaténation
    let a = String::from("Bon");
    let b = String::from("jour");
    let c = a + &b; // a est consommé (moved), b est emprunté

    // format! ne consomme rien
    let d = String::from("Bon");
    let e = String::from("jour");
    let f = format!("{}{}", d, e); // d et e restent valides

    // Méthodes utiles
    println!("Longueur : {}", message.len());
    println!("Contient 'monde' : {}", message.contains("monde"));
    println!("Remplacé : {}", message.replace("monde", "Rust"));
    println!("Majuscules : {}", message.to_uppercase());

    // Itération sur les caractères (UTF-8)
    for c in "Héllo".chars() {
        println!("{}", c);
    }
}
```

---

## Option<T>

`Option<T>` représente une valeur qui peut être présente (`Some(T)`) ou absente (`None`). C'est l'alternative de Rust aux valeurs null.

```rust
fn division(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    // Pattern matching
    match division(10.0, 3.0) {
        Some(resultat) => println!("Résultat : {:.2}", resultat),
        None => println!("Division par zéro !"),
    }

    // Combinateurs
    let x: Option<i32> = Some(5);
    let y: Option<i32> = None;

    // map : transforme la valeur si Some
    let double = x.map(|v| v * 2); // Some(10)

    // unwrap_or : valeur par défaut si None
    let val = y.unwrap_or(0); // 0

    // and_then (flatmap) : chaîne les Option
    let resultat = x.and_then(|v| if v > 3 { Some(v) } else { None });

    // is_some() / is_none()
    println!("x est Some ? {}", x.is_some()); // true

    // if let : extraction concise
    if let Some(v) = x {
        println!("Valeur : {}", v);
    }
}
```

---

## Result<T, E>

`Result<T, E>` est utilisé pour les opérations qui peuvent échouer. C'est le mécanisme principal de gestion d'erreurs en Rust.

```rust
use std::num::ParseIntError;

fn parser_nombre(s: &str) -> Result<i32, ParseIntError> {
    s.parse::<i32>()
}

fn main() {
    // Pattern matching
    match parser_nombre("42") {
        Ok(n) => println!("Nombre : {}", n),
        Err(e) => println!("Erreur : {}", e),
    }

    // unwrap : panique si Err
    let n = parser_nombre("42").unwrap();

    // expect : comme unwrap avec un message personnalisé
    let n = parser_nombre("42").expect("Nombre invalide");

    // unwrap_or
    let n = parser_nombre("abc").unwrap_or(0); // 0

    // map / map_err
    let double = parser_nombre("21").map(|n| n * 2); // Ok(42)

    // L'opérateur ? propage l'erreur (dans une fonction qui retourne Result)
    // fn exemple() -> Result<i32, ParseIntError> {
    //     let n = parser_nombre("42")?; // propage Err si échec
    //     Ok(n * 2)
    // }
}
```

---

## panic!

`panic!` arrête immédiatement le programme avec un message d'erreur. À utiliser pour les erreurs irrécupérables.

```rust
fn main() {
    // panic! simple
    // panic!("Quelque chose a terriblement mal tourné !");

    // Les accès hors bornes causent un panic
    let v = vec![1, 2, 3];
    // let x = v[10]; // panic: index out of bounds

    // Préférer Result/Option pour les erreurs récupérables
    // Utiliser panic! uniquement pour les bugs/états impossibles
}
```

---

## HashMap<K, V>

`HashMap` stocke des paires clé-valeur avec un accès O(1) en moyenne.

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    // Insertion
    scores.insert("Alice", 95);
    scores.insert("Bob", 87);
    scores.insert("Charlie", 92);

    // Accès (retourne Option<&V>)
    if let Some(score) = scores.get("Alice") {
        println!("Score d'Alice : {}", score);
    }

    // Entry API : insérer seulement si la clé n'existe pas
    scores.entry("Alice").or_insert(100);  // Ne change rien (Alice existe)
    scores.entry("Diana").or_insert(88);   // Insère Diana

    // Entry API : modifier la valeur existante
    let compteur = scores.entry("Bob").or_insert(0);
    *compteur += 10; // Bob passe à 97

    // Itération
    for (nom, score) in &scores {
        println!("{} : {}", nom, score);
    }

    // Vérifier l'existence
    println!("Alice existe ? {}", scores.contains_key("Alice"));

    // Supprimer
    scores.remove("Charlie");

    // Longueur
    println!("Nombre d'entrées : {}", scores.len());
}
```

### Clés personnalisées

Pour utiliser un type comme clé de `HashMap`, il doit implémenter `Eq` et `Hash` :

```rust
use std::collections::HashMap;

#[derive(Hash, Eq, PartialEq, Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let mut noms_points = HashMap::new();
    noms_points.insert(Point { x: 0, y: 0 }, "Origine");
    noms_points.insert(Point { x: 1, y: 0 }, "Droite");

    println!("{:?}", noms_points.get(&Point { x: 0, y: 0 })); // Some("Origine")
}
```

### HashSet

`HashSet<T>` est un ensemble sans doublons (comme un `HashMap<T, ()>`).

```rust
use std::collections::HashSet;

fn main() {
    let mut ensemble = HashSet::new();
    ensemble.insert(1);
    ensemble.insert(2);
    ensemble.insert(2); // Doublon ignoré

    println!("Contient 1 ? {}", ensemble.contains(&1));
    println!("Taille : {}", ensemble.len()); // 2

    // Opérations ensemblistes
    let a: HashSet<i32> = [1, 2, 3].iter().cloned().collect();
    let b: HashSet<i32> = [2, 3, 4].iter().cloned().collect();

    println!("Union : {:?}", a.union(&b).collect::<Vec<_>>());
    println!("Intersection : {:?}", a.intersection(&b).collect::<Vec<_>>());
    println!("Différence : {:?}", a.difference(&b).collect::<Vec<_>>());
}
```

---

## Rc<T> - Comptage de références (mono-thread)

`Rc<T>` (Reference Counted) permet à plusieurs propriétaires de partager la même donnée. Le compteur de références est incrémenté à chaque `clone()` et décrémenté quand un `Rc` est détruit. La donnée est libérée quand le compteur atteint 0.

```rust
use std::rc::Rc;

fn main() {
    let donnee = Rc::new(vec![1, 2, 3]);

    // Cloner incrémente le compteur (pas de copie des données)
    let ref1 = Rc::clone(&donnee);
    let ref2 = Rc::clone(&donnee);

    println!("Compteur : {}", Rc::strong_count(&donnee)); // 3
    println!("Données via ref1 : {:?}", ref1);
    println!("Données via ref2 : {:?}", ref2);

    drop(ref1);
    println!("Compteur après drop : {}", Rc::strong_count(&donnee)); // 2
}
```

**Attention** : `Rc<T>` n'est PAS thread-safe. Pour le multi-thread, utiliser `Arc<T>`.

---

## Arc<T> - Comptage de références atomique (multi-thread)

`Arc<T>` (Atomic Reference Counted) est la version thread-safe de `Rc<T>`. Il utilise des opérations atomiques pour le compteur de références.

```rust
use std::sync::Arc;
use std::thread;

fn main() {
    let donnee = Arc::new(vec![1, 2, 3, 4, 5]);
    let mut handles = vec![];

    for i in 0..3 {
        let donnee_clone = Arc::clone(&donnee);
        let handle = thread::spawn(move || {
            println!("Thread {} voit : {:?}", i, donnee_clone);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Compteur final : {}", Arc::strong_count(&donnee)); // 1
}
```

---

## Résumé

| Type | Usage | Thread-safe ? |
|------|-------|---------------|
| `Box<T>` | Allocation heap, propriétaire unique | Oui |
| `Vec<T>` | Tableau dynamique | Oui |
| `String` | Chaîne UTF-8 possédée | Oui |
| `Option<T>` | Valeur optionnelle | Oui |
| `Result<T,E>` | Résultat ou erreur | Oui |
| `HashMap<K,V>` | Table de hachage | Oui |
| `HashSet<T>` | Ensemble sans doublons | Oui |
| `Rc<T>` | Propriété partagée (mono-thread) | Non |
| `Arc<T>` | Propriété partagée (multi-thread) | Oui |
