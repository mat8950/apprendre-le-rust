// Compile : rustc 03_debug.rs && ./03_debug
// Sujet : trait Debug et {:?}

// TODO: Ajoute le bon attribut derive pour activer Debug
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    let p = Point { x: 3.0, y: -1.5 };
    // TODO: Affiche p avec {:?} puis avec {:#?} (pretty-print)
    todo!("Derive Debug et affichage");
}
