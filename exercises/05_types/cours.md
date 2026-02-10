# 05 - Types

> Ref: [Rust by Example - Types](https://doc.rust-lang.org/rust-by-example/types.html)

## Casting avec `as`

Rust n'effectue **aucune conversion implicite** entre types. Toute conversion doit etre explicite avec le mot-cle `as` :

```rust
fn main() {
    let decimal = 65.4321_f64;

    // f64 -> i32 : tronque la partie decimale
    let entier = decimal as i32;
    println!("{} -> {}", decimal, entier); // 65.4321 -> 65

    // i32 -> char : interprete comme point de code Unicode
    let caractere = entier as u8 as char;
    println!("{} -> '{}'", entier, caractere); // 65 -> 'A'

    // i32 -> f64
    let flottant = entier as f64;
    println!("{} -> {}", entier, flottant); // 65 -> 65.0
}
```

### Comportement en cas de depassement (overflow)

Quand on convertit vers un type plus petit, la valeur est **tronquee** (wrapping) :

```rust
fn main() {
    // u16 -> u8 : seuls les 8 bits de poids faible sont conserves
    let grand: u16 = 300;
    let petit = grand as u8;
    println!("{} as u8 = {}", grand, petit); // 300 as u8 = 44
    // 300 = 256 + 44, donc en u8 on obtient 44

    // Autre exemple
    let val: u16 = 1000;
    let tronque = val as u8;
    println!("{} as u8 = {}", val, tronque); // 1000 as u8 = 232
    // 1000 % 256 = 232

    // i32 -> u8
    let negatif: i32 = -1;
    let non_signe = negatif as u8;
    println!("{} as u8 = {}", negatif, non_signe); // -1 as u8 = 255
}
```

### Conversions flottant -> entier

```rust
fn main() {
    // f64 -> i32 : tronque vers zero
    println!("{}", 3.9_f64 as i32);    // 3  (pas d'arrondi)
    println!("{}", -3.9_f64 as i32);   // -3

    // Valeurs hors bornes : saturation
    println!("{}", 300.0_f64 as u8);   // 255 (sature au max de u8)
    println!("{}", -100.0_f64 as u8);  // 0   (sature au min de u8)

    // NaN -> 0
    println!("{}", f64::NAN as u8);    // 0
}
```

---

## Litteraux et inference de type

### Suffixes de type

Les litteraux numeriques peuvent porter un suffixe de type :

```rust
fn main() {
    let x = 1u8;        // u8
    let y = 2u32;       // u32
    let z = 3.0f32;     // f32

    // Sans suffixe, le compilateur infere le type :
    let a = 1;          // i32 par defaut
    let b = 1.0;        // f64 par defaut
}
```

### Inference par le contexte d'utilisation

Le compilateur Rust peut inferer le type d'une variable en regardant **comment elle est utilisee** plus tard :

```rust
fn main() {
    // Le compilateur sait que `elem` est u8 grace au contexte
    let elem = 5u8;

    // Le compilateur infere que `vec` est de type Vec<u8>
    // car on y insere un u8
    let mut vec = Vec::new();
    vec.push(elem);
    println!("{:?}", vec); // [5]
}
```

Autre exemple avec les collections :

```rust
fn main() {
    // Le type de la HashMap est infere par les insertions
    let mut scores = std::collections::HashMap::new();
    scores.insert("Alice", 95);   // HashMap<&str, i32>
    scores.insert("Bob", 87);

    println!("{:?}", scores);
}
```

---

## Turbofish `::<>`

Quand le compilateur ne peut pas inferer le type automatiquement, on utilise la syntaxe **turbofish** `::<>` :

```rust
fn main() {
    // Le compilateur ne sait pas quel type parser
    // let n = "42".parse().unwrap();  // ERREUR : type ambigues

    // Solution 1 : annotation de type
    let n: i32 = "42".parse().unwrap();

    // Solution 2 : turbofish
    let m = "42".parse::<i32>().unwrap();

    // Solution 3 : turbofish avec f64
    let pi = "3.14".parse::<f64>().unwrap();

    println!("n = {}, m = {}, pi = {}", n, m, pi);
}
```

Le turbofish est souvent utilise avec :
- `.parse::<T>()` pour convertir des chaines
- `.collect::<Vec<T>>()` pour les iterateurs
- `Vec::<T>::new()` pour creer des collections typees

---

## Alias de type

Le mot-cle `type` permet de creer un **alias** (synonyme) pour un type existant. Cela ameliore la lisibilite :

```rust
// Alias pour des types courants
type Metres = f64;
type Secondes = f64;
type Vitesse = f64;

fn calculer_vitesse(distance: Metres, temps: Secondes) -> Vitesse {
    distance / temps
}

fn main() {
    let d: Metres = 100.0;
    let t: Secondes = 9.58;
    let v = calculer_vitesse(d, t);
    println!("Vitesse : {:.2} m/s", v);
}
```

**Attention** : un alias n'est **pas** un type distinct. `Metres` et `f64` sont exactement le meme type pour le compilateur. On peut les melanger sans erreur (contrairement a un newtype `struct Metres(f64)`).

### Alias pour types complexes

L'alias est surtout utile pour simplifier des types longs :

```rust
type Resultat<T> = Result<T, String>;

fn diviser(a: f64, b: f64) -> Resultat<f64> {
    if b == 0.0 {
        Err(String::from("Division par zero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    match diviser(10.0, 3.0) {
        Ok(v) => println!("Resultat : {:.4}", v),
        Err(e) => println!("Erreur : {}", e),
    }
}
```

---

## Resume

| Concept | Syntaxe | Exemple |
|---|---|---|
| Cast explicite | `as` | `let x = 65i32 as u8;` |
| Troncature | wrapping sur types plus petits | `300u16 as u8 == 44` |
| Saturation | f64 -> u8 hors bornes | `300.0 as u8 == 255` |
| Suffixe de type | `42u8`, `3.14f32` | type explicite du litteral |
| Inference | par contexte d'utilisation | `Vec::new()` + `push(5u8)` |
| Turbofish | `::<T>` | `"42".parse::<i32>()` |
| Alias | `type Nom = Type;` | `type Km = f64;` |
| Pas de conversion implicite | jamais ! | toujours `as` ou `From/Into` |
