# 07 - Expressions

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/expression.html](https://doc.rust-lang.org/rust-by-example/expression.html)

## Introduction

Rust est un langage **base sur les expressions** (*expression-based*). Cela signifie que la plupart des constructions du langage produisent une valeur. Comprendre la difference entre **instructions** (*statements*) et **expressions** est fondamental en Rust.

## Instructions vs Expressions

### Instructions (*Statements*)

Une **instruction** effectue une action mais **ne retourne pas de valeur**. En Rust, les instructions se terminent par un point-virgule `;`.

```rust
// `let` est une instruction - on ne peut pas ecrire : let x = (let y = 5);
let x = 5;

// Un appel de fonction avec ; est une instruction
println!("Hello");
```

### Expressions

Une **expression** evalue et **produit une valeur**. Les expressions n'ont **pas** de point-virgule a la fin.

```rust
// 5 est une expression qui vaut 5
// x + 1 est une expression
// Un appel de fonction est une expression (il retourne une valeur)

let x = 5;       // 5 est l'expression, `let x = 5;` est l'instruction
let y = x + 1;   // x + 1 est l'expression
```

## Les blocs `{}` sont des expressions

C'est une des particularites les plus puissantes de Rust : un bloc `{}` est une expression. **La derniere expression du bloc (sans `;`) devient la valeur du bloc**.

```rust
fn main() {
    let x = 5;

    let y = {
        let x_carre = x * x;
        let x_cube = x_carre * x;
        x_cube + x_carre + x  // <-- pas de ; => c'est la valeur retournee
    };

    println!("y = {}", y); // y = 155 (125 + 25 + 5)
}
```

Si on ajoute un `;` a la derniere ligne du bloc, il retourne `()` (le type unite, equivalent de "rien") :

```rust
fn main() {
    let y: () = {
        let x = 5;
        x + 1;  // <-- le ; transforme l'expression en instruction
    };
    // y vaut () (unite)
}
```

## Le point-virgule `;`

Le `;` transforme une expression en instruction. L'instruction retourne alors `()`.

```rust
fn main() {
    // Expression : retourne une valeur
    let a = {
        42  // retourne 42
    };

    // Instruction : retourne ()
    let b: () = {
        42;  // le ; fait que le bloc retourne ()
    };

    println!("a = {}", a); // a = 42
}
```

## `if`/`else` comme expression

Puisque `if`/`else` est une expression en Rust, on peut l'utiliser pour assigner une valeur :

```rust
fn main() {
    let age = 25;

    // if/else comme expression (pas besoin de l'operateur ternaire !)
    let categorie = if age < 18 {
        "mineur"
    } else if age < 65 {
        "adulte"
    } else {
        "senior"
    };

    println!("Categorie : {}", categorie);
}
```

**Attention** : les deux branches doivent retourner le **meme type**.

```rust
fn main() {
    let condition = true;

    // ERREUR : les types ne correspondent pas
    // let x = if condition { 5 } else { "six" };

    // OK : les deux branches retournent un i32
    let x = if condition { 5 } else { 6 };
    println!("x = {}", x);
}
```

## Blocs imbriques

Les blocs peuvent etre imbriques, chacun retournant sa propre valeur :

```rust
fn main() {
    let resultat = {
        let a = {
            let x = 10;
            x * 2  // 20
        };
        let b = {
            let y = 5;
            y + 3  // 8
        };
        a + b  // 28
    };

    println!("Resultat : {}", resultat); // 28
}
```

## Les fonctions retournent des expressions

Le corps d'une fonction est un bloc. La derniere expression (sans `;`) est la valeur de retour :

```rust
fn addition(a: i32, b: i32) -> i32 {
    a + b  // pas de ; ni de return, c'est l'expression retournee
}

fn main() {
    let somme = addition(3, 4);
    println!("Somme : {}", somme); // 7
}
```

On peut aussi utiliser `return` explicitement, mais c'est idiomatique en Rust d'omettre le `return` pour la derniere expression :

```rust
fn valeur_absolue(x: i32) -> i32 {
    if x < 0 {
        -x
    } else {
        x
    }
    // Pas besoin de return !
}
```

## Resume

| Concept | Exemple | Retourne |
|---------|---------|----------|
| Expression | `5 + 3` | `8` |
| Instruction (`let`) | `let x = 5;` | `()` |
| Bloc sans `;` final | `{ let x = 5; x + 1 }` | `6` |
| Bloc avec `;` final | `{ let x = 5; x + 1; }` | `()` |
| `if`/`else` expression | `if cond { a } else { b }` | `a` ou `b` |
| Fonction (derniere expr) | `fn f() -> i32 { 42 }` | `42` |
