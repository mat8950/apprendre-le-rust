// CORRIGÉ - Compile : rustc 03_iterators_corrige.rs && ./03_iterators_corrige

struct Compteur {
    valeur: u32,
    max: u32,
}

impl Iterator for Compteur {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.valeur < self.max {
            self.valeur += 1;
            Some(self.valeur)
        } else {
            None
        }
    }
}

fn main() {
    let compteur = Compteur { valeur: 0, max: 5 };
    for val in compteur {
        println!("Compteur : {}", val);
    }

    let somme: u32 = (Compteur { valeur: 0, max: 5 }).sum();
    println!("Somme 1..5 = {}", somme);
}
