// CORRIGÉ - Compile : rustc 02_derive_corrige.rs && ./02_derive_corrige

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[allow(dead_code)]
fn inutilisee() {
    println!("Cette fonction n'est jamais appelée");
}

fn main() {
    let p1 = Point { x: 1.0, y: 2.0 };
    let p2 = p1.clone();
    let p3 = Point { x: 3.0, y: 4.0 };

    println!("p1 = {:?}", p1);
    println!("p2 = {:?}", p2);
    println!("p1 == p2 : {}", p1 == p2);
    println!("p1 == p3 : {}", p1 == p3);
}
