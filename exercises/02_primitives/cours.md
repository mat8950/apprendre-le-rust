# 02 - Primitives

> Ref: [Rust by Example - Primitives](https://doc.rust-lang.org/rust-by-example/primitives.html)

## Types scalaires

Rust possede des types primitifs precis et explicites :

### Entiers signes et non signes

| Signe | 8 bits | 16 bits | 32 bits | 64 bits | 128 bits | Taille pointeur |
|---|---|---|---|---|---|---|
| Signe | `i8` | `i16` | `i32` | `i64` | `i128` | `isize` |
| Non signe | `u8` | `u16` | `u32` | `u64` | `u128` | `usize` |

- `isize` et `usize` dependent de l'architecture (64 bits sur un systeme 64 bits).
- `i32` est le type entier par defaut si aucun suffixe n'est precise.

### Flottants

| Type | Precision |
|---|---|
| `f32` | Simple precision (32 bits) |
| `f64` | Double precision (64 bits, **par defaut**) |

### Autres types scalaires

```rust
fn main() {
    let actif: bool = true;            // Booleen : true ou false
    let lettre: char = 'R';           // Caractere Unicode sur 4 octets
    let emoji: char = '🦀';           // Les emojis sont des char valides !
    let vide: () = ();                 // Unit type : "rien", comme void
}
```

Le type `char` en Rust fait **4 octets** car il represente un point de code Unicode complet (U+0000 a U+10FFFF).

---

## Litteraux et suffixes de type

```rust
fn main() {
    // Suffixes de type
    let a = 42u8;        // u8
    let b = 1_000i64;    // i64 (les _ sont des separateurs visuels)
    let c = 3.14f32;     // f32
    let d = 1_000_000;   // i32 par defaut

    // Bases numeriques
    let hex = 0xff;       // 255 en hexadecimal
    let oct = 0o77;       // 63 en octal
    let bin = 0b1010;     // 10 en binaire
    let byte = b'A';      // 65 (u8), caractere ASCII comme octet

    // Separateurs visuels pour la lisibilite
    let million = 1_000_000;
    let mask = 0xff_ff_ff_ff;
}
```

---

## Operateurs

### Arithmetiques

```rust
fn main() {
    let a = 10;
    let b = 3;

    println!("{} + {} = {}", a, b, a + b);   // 13
    println!("{} - {} = {}", a, b, a - b);   // 7
    println!("{} * {} = {}", a, b, a * b);   // 30
    println!("{} / {} = {}", a, b, a / b);   // 3 (division entiere !)
    println!("{} % {} = {}", a, b, a % b);   // 1 (modulo)
}
```

**Attention** : la division entre entiers est une division **entiere** (pas de partie decimale). Pour obtenir un resultat decimal, il faut utiliser des flottants.

### Comparaison et logiques

```rust
fn main() {
    println!("{}", 5 > 3);           // true
    println!("{}", 5 == 5);          // true
    println!("{}", 5 != 3);          // true
    println!("{}", true && false);   // false (ET logique)
    println!("{}", true || false);   // true  (OU logique)
    println!("{}", !true);           // false (NON logique)
}
```

### Operateurs bit a bit

```rust
fn main() {
    let a: u8 = 0b1100;  // 12
    let b: u8 = 0b1010;  // 10

    println!("AND : {:08b}", a & b);   // 00001000
    println!("OR  : {:08b}", a | b);   // 00001110
    println!("XOR : {:08b}", a ^ b);   // 00000110
    println!("NOT : {:08b}", !a);      // 11110011

    // Decalages
    println!("a << 2 = {}", a << 2);   // 48 (multiplication par 4)
    println!("a >> 1 = {}", a >> 1);   // 6  (division par 2)
}
```

### Pas de conversion implicite

Rust est strict : aucune conversion implicite entre types. Cela provoque une erreur de compilation :

```rust
fn main() {
    let a: i32 = 5;
    // let b: i64 = a;  // ERREUR ! i32 != i64
    let b: i64 = a as i64;  // OK : conversion explicite avec `as`
}
```

---

## Tuples

Un tuple est un regroupement de valeurs de **types differents**, de **taille fixe** :

```rust
fn main() {
    // Creation
    let personne: (&str, i32, bool) = ("Alice", 30, true);

    // Acces par index (commence a 0)
    println!("Nom : {}", personne.0);
    println!("Age : {}", personne.1);
    println!("Actif : {}", personne.2);

    // Destructuration
    let (nom, age, actif) = personne;
    println!("{} a {} ans", nom, age);
}
```

### Tuple a un element vs parentheses

```rust
fn main() {
    let pas_un_tuple = (5);   // C'est juste un i32 entre parentheses
    let un_tuple = (5,);      // Tuple a un element : la virgule est obligatoire
    println!("{:?}", un_tuple); // (5,)
}
```

### Fonction retournant un tuple

```rust
fn divmod(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

fn main() {
    let (quotient, reste) = divmod(17, 5);
    println!("17 / 5 = {} reste {}", quotient, reste);
}
```

---

## Tableaux : `[T; N]`

Un tableau a une **taille fixe** connue a la compilation. Il est alloue sur la **pile** (stack) :

```rust
fn main() {
    // Declaration avec type explicite
    let nombres: [i32; 5] = [1, 2, 3, 4, 5];

    // Initialisation avec une meme valeur
    let zeros = [0i32; 10]; // [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

    // Acces par index
    println!("Premier : {}", nombres[0]);
    println!("Dernier : {}", nombres[4]);

    // Longueur
    println!("Taille : {}", nombres.len()); // 5

    // Taille en memoire (en octets)
    println!("Memoire : {} octets", std::mem::size_of_val(&nombres)); // 20 (5 * 4)
}
```

---

## Slices (tranches) : `&[T]`

Une slice est une **vue** (reference) sur une portion d'un tableau ou d'un `Vec`. Elle ne possede pas les donnees :

```rust
fn main() {
    let tableau = [10, 20, 30, 40, 50, 60, 70, 80];

    // Syntaxe de range
    let tout: &[i32] = &tableau;          // Tout le tableau
    let milieu = &tableau[2..5];          // [30, 40, 50] (index 2, 3, 4)
    let debut = &tableau[..3];            // [10, 20, 30] (index 0, 1, 2)
    let fin = &tableau[5..];              // [60, 70, 80] (index 5, 6, 7)

    println!("Milieu : {:?}", milieu);
    println!("Longueur du milieu : {}", milieu.len());
}
```

### Passer une slice a une fonction

Les slices sont le moyen idiomatique de passer des tableaux a des fonctions :

```rust
fn somme(valeurs: &[i32]) -> i32 {
    let mut total = 0;
    for v in valeurs {
        total += v;
    }
    total
}

fn main() {
    let tab = [1, 2, 3, 4, 5];
    println!("Somme : {}", somme(&tab));        // Tout le tableau
    println!("Somme partielle : {}", somme(&tab[1..4])); // [2, 3, 4]
}
```

---

## Resume

| Concept | Syntaxe | Exemple |
|---|---|---|
| Entier signe | `i8` a `i128`, `isize` | `let x: i32 = -42;` |
| Entier non signe | `u8` a `u128`, `usize` | `let x: u8 = 255;` |
| Flottant | `f32`, `f64` | `let pi: f64 = 3.14;` |
| Booleen | `bool` | `let ok = true;` |
| Caractere | `char` (4 octets) | `let c = '🦀';` |
| Tuple | `(T1, T2, ...)` | `let t = (1, "a", true);` |
| Tableau | `[T; N]` | `let a = [0i32; 5];` |
| Slice | `&[T]` | `let s = &a[1..3];` |
| Suffixe de type | `42u8`, `3.14f32` | litteraux types |
| Bases | `0xff`, `0o77`, `0b1010` | hex, octal, binaire |
