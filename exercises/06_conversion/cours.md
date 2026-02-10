# 06 - Conversion

> Ref: [Rust by Example - Conversion](https://doc.rust-lang.org/rust-by-example/conversion.html)

## Le trait `From`

Le trait `From` permet de definir comment creer un type **a partir d'un autre**. C'est la maniere idiomatique de faire des conversions en Rust :

```rust
fn main() {
    // From est deja implemente pour beaucoup de types standard
    let s = String::from("Bonjour");           // &str -> String
    let n = i64::from(42i32);                   // i32 -> i64
    let f = f64::from(5u8);                     // u8 -> f64

    println!("{}, {}, {}", s, n, f);
}
```

### Implementer `From` pour ses propres types

```rust
#[derive(Debug)]
struct Celsius(f64);

#[derive(Debug)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let eau_bouillante = Celsius(100.0);
    let en_fahrenheit = Fahrenheit::from(eau_bouillante);
    println!("{:?}", en_fahrenheit); // Fahrenheit(212.0)
}
```

---

## Le trait `Into`

`Into` est le reciproque de `From`. **On n'a jamais besoin de l'implementer manuellement** : quand on implemente `From<A> for B`, on obtient automatiquement `Into<B> for A`.

```rust
#[derive(Debug)]
struct Celsius(f64);

#[derive(Debug)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let c = Celsius(37.0);

    // Grace a From<Celsius> for Fahrenheit,
    // on peut utiliser .into() automatiquement
    let f: Fahrenheit = c.into();
    println!("{:?}", f); // Fahrenheit(98.6)
}
```

`.into()` est souvent utilise quand le type de destination est infere par le contexte :

```rust
fn afficher_temp(f: Fahrenheit) {
    println!("Temperature : {:.1} F", f.0);
}

fn main() {
    let c = Celsius(0.0);
    afficher_temp(c.into()); // Conversion automatique en Fahrenheit
}
```

---

## `TryFrom` et `TryInto` : conversions faillibles

Quand une conversion peut echouer, on utilise `TryFrom` et `TryInto` qui retournent un `Result` :

```rust
use std::convert::TryFrom;

#[derive(Debug)]
struct Age(u8);

impl TryFrom<i32> for Age {
    type Error = String;

    fn try_from(valeur: i32) -> Result<Self, Self::Error> {
        if valeur < 0 {
            Err(format!("{} est negatif, un age doit etre positif", valeur))
        } else if valeur > 150 {
            Err(format!("{} est trop grand pour un age humain", valeur))
        } else {
            Ok(Age(valeur as u8))
        }
    }
}

fn main() {
    // Conversion reussie
    let age = Age::try_from(25);
    println!("{:?}", age); // Ok(Age(25))

    // Conversion echouee
    let invalide = Age::try_from(-5);
    println!("{:?}", invalide); // Err("-5 est negatif...")

    let trop_vieux = Age::try_from(200);
    println!("{:?}", trop_vieux); // Err("200 est trop grand...")
}
```

### `TryInto`

Comme pour `From`/`Into`, `TryInto` est automatiquement disponible quand `TryFrom` est implemente :

```rust
use std::convert::TryInto;

fn main() {
    let valeur: i32 = 25;
    let age: Result<Age, String> = valeur.try_into();
    println!("{:?}", age); // Ok(Age(25))
}
```

---

## Conversion vers String : `Display` et `ToString`

### Via `Display`

Le trait `Display` donne automatiquement acces a `.to_string()`. C'est la methode recommandee :

```rust
use std::fmt;

struct Temperature {
    degres: f64,
    unite: char,
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}{}{}", self.degres, '°', self.unite)
    }
}

fn main() {
    let t = Temperature { degres: 36.6, unite: 'C' };

    // Display permet d'utiliser {} dans println!
    println!("{}", t); // 36.6°C

    // Et donne aussi .to_string() gratuitement
    let s: String = t.to_string();
    println!("En String : {}", s); // 36.6°C
}
```

### Le trait `ToString` directement

On **peut** implementer `ToString` directement, mais c'est deconseille. Implementer `Display` est toujours preferable car il donne a la fois `{}` et `.to_string()`.

---

## Conversion depuis String : `FromStr` et `.parse()`

Le trait `FromStr` permet de convertir une chaine en un type. Il est utilise par la methode `.parse()` :

```rust
fn main() {
    // Les types standard implementent deja FromStr
    let n: i32 = "42".parse().unwrap();
    let pi: f64 = "3.14".parse().unwrap();
    let b: bool = "true".parse().unwrap();

    // Syntaxe turbofish (alternative)
    let n2 = "100".parse::<u32>().unwrap();

    println!("n={}, pi={}, b={}, n2={}", n, pi, b, n2);
}
```

### Implementer `FromStr` pour ses propres types

```rust
use std::str::FromStr;
use std::fmt;

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Format attendu : "x,y" par exemple "3.5,4.2"
        let parts: Vec<&str> = s.split(',').collect();

        if parts.len() != 2 {
            return Err(format!("Format invalide : '{}', attendu 'x,y'", s));
        }

        let x = parts[0].trim().parse::<f64>()
            .map_err(|e| format!("x invalide : {}", e))?;
        let y = parts[1].trim().parse::<f64>()
            .map_err(|e| format!("y invalide : {}", e))?;

        Ok(Point { x, y })
    }
}

fn main() {
    let p: Point = "3.5, 4.2".parse().unwrap();
    println!("{:?}", p); // Point { x: 3.5, y: 4.2 }

    let erreur = "abc".parse::<Point>();
    println!("{:?}", erreur); // Err("Format invalide...")
}
```

---

## Resume

| Trait | Direction | Faillible ? | Methode |
|---|---|---|---|
| `From<T>` | T -> Self | Non | `Type::from(val)` |
| `Into<T>` | Self -> T | Non | `val.into()` |
| `TryFrom<T>` | T -> Self | Oui (Result) | `Type::try_from(val)` |
| `TryInto<T>` | Self -> T | Oui (Result) | `val.try_into()` |
| `Display` | Self -> String | Non | `format!("{}", val)` / `.to_string()` |
| `FromStr` | &str -> Self | Oui (Result) | `"...".parse::<Type>()` |

### Regles d'or

1. **Implementez `From`**, pas `Into` (vous obtenez `Into` gratuitement)
2. **Implementez `Display`**, pas `ToString` (vous obtenez `.to_string()` gratuitement)
3. Utilisez `TryFrom`/`TryInto` quand la conversion peut echouer
4. Utilisez `.parse()` avec turbofish ou annotation de type pour convertir des chaines
