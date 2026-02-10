// Compile : rustc 02_hashmap.rs && ./02_hashmap
// Sujet : HashMap - compteur de mots

use std::collections::HashMap;

fn main() {
    let texte = "le chat mange le poisson le chat dort";

    // TODO: Crée un HashMap<&str, u32> pour compter les occurrences de chaque mot
    // Utilise .split_whitespace() et l'entry API :
    //   *compteur.entry(mot).or_insert(0) += 1;
    // Affiche chaque mot et son nombre d'occurrences
    todo!("Compteur de mots avec HashMap");
}
