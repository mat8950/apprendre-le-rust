// Compile : rustc 03_propagation.rs && ./03_propagation
// Sujet : propagation d'erreurs avec ?

use std::num::ParseIntError;

// TODO: Écris fn doubler_str(s: &str) -> Result<i32, ParseIntError>
// qui parse s en i32 puis retourne le double
// Utilise le ? : let n: i32 = s.parse()?;

fn main() {
    // TODO: Teste avec "21" (Ok(42)) et "abc" (Err)
    // Affiche le résultat avec match
    todo!("Propagation avec ?");
}
