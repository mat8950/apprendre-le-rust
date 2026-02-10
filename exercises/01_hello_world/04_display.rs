// Compile : rustc 04_display.rs && ./04_display
// Sujet : implémenter fmt::Display

use std::fmt;

struct Temperature {
    celsius: f64,
}

// TODO: Implémente fmt::Display pour Temperature
// Affichage attendu : "36.6°C"
// impl fmt::Display for Temperature {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         write!(f, ...)
//     }
// }

fn main() {
    let t = Temperature { celsius: 36.6 };
    // TODO: Décommente après avoir implémenté Display
    // println!("Température : {}", t);
    todo!("Implémente Display pour Temperature");
}
