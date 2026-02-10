// Compile : rustc 02_operateurs.rs && ./02_operateurs
// Sujet : surcharge d'opérateurs

use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

// TODO: Implémente Add pour Point
// impl Add for Point {
//     type Output = Self;
//     fn add(self, other: Self) -> Self { ... }
// }

fn main() {
    let a = Point { x: 1.0, y: 2.0 };
    let b = Point { x: 3.0, y: 4.0 };
    // TODO: let c = a + b; et affiche c
    todo!("Surcharge de l'opérateur +");
}
