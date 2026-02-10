// CORRIGÉ - Compile : rustc 02_bounds_corrige.rs && ./02_bounds_corrige

use std::fmt::Display;

fn afficher_si_grand<T: Display + PartialOrd>(val: T, seuil: T) {
    if val > seuil {
        println!("{} est supérieur au seuil", val);
    } else {
        println!("{} ne dépasse pas le seuil", val);
    }
}

fn main() {
    afficher_si_grand(42, 10);
    afficher_si_grand(3, 100);
    afficher_si_grand(3.14, 2.71);
    afficher_si_grand(1.0, 9.99);
}
