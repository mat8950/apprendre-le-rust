// Compile : rustc 03_strings.rs && ./03_strings
// Sujet : conversion vers/depuis String

use std::fmt;

struct Couleur { r: u8, g: u8, b: u8 }

// TODO: Implémente fmt::Display pour Couleur → "#RRGGBB"
// Cela donne automatiquement .to_string()

fn main() {
    // TODO: Crée une Couleur, utilise .to_string()
    // Puis parse "42" en i32 avec .parse::<i32>().unwrap()
    todo!("Display → to_string, parse → FromStr");
}
