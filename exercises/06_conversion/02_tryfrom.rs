// Compile : rustc 02_tryfrom.rs && ./02_tryfrom
// Sujet : TryFrom pour conversion faillible

use std::convert::TryFrom;

#[derive(Debug)]
struct NombrePositif(i32);

// TODO: Implémente TryFrom<i32> pour NombrePositif
// Retourne Err("négatif !") si la valeur est < 0
// impl TryFrom<i32> for NombrePositif {
//     type Error = &'static str;
//     fn try_from(value: i32) -> Result<Self, Self::Error> { ... }
// }

fn main() {
    // TODO: Teste avec 42 (Ok) et -5 (Err), affiche les résultats
    todo!("TryFrom avec validation");
}
