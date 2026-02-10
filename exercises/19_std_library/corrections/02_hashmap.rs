// CORRIGE - Compile : rustc 02_hashmap_corrige.rs && ./02_hashmap_corrige
// Sujet : HashMap - compteur de mots

use std::collections::HashMap;

fn main() {
    let texte = "le chat mange le poisson le chat dort";

    let mut compteur: HashMap<&str, u32> = HashMap::new();
    for mot in texte.split_whitespace() {
        *compteur.entry(mot).or_insert(0) += 1;
    }

    println!("Texte : \"{}\"", texte);
    println!("Occurrences :");
    for (mot, n) in &compteur {
        println!("  {} : {}", mot, n);
    }
}
