// Compile : rustc 03_iterators.rs && ./03_iterators
// Sujet : implémenter Iterator

struct Compteur {
    valeur: u32,
    max: u32,
}

// TODO: Implémente Iterator pour Compteur
// impl Iterator for Compteur {
//     type Item = u32;
//     fn next(&mut self) -> Option<u32> {
//         if self.valeur < self.max { self.valeur += 1; Some(self.valeur) }
//         else { None }
//     }
// }

fn main() {
    let compteur = Compteur { valeur: 0, max: 5 };
    // TODO: Utilise for val in compteur { ... } pour afficher les valeurs
    todo!("Implémente Iterator pour Compteur");
}
