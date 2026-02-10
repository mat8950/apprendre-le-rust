// CORRIGÉ - Compile : rustc 02_tryfrom_corrige.rs && ./02_tryfrom_corrige

use std::convert::TryFrom;

#[derive(Debug)]
struct NombrePositif(i32);

impl TryFrom<i32> for NombrePositif {
    type Error = &'static str;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value < 0 {
            Err("négatif !")
        } else {
            Ok(NombrePositif(value))
        }
    }
}

fn main() {
    let ok = NombrePositif::try_from(42);
    println!("42 → {:?}", ok);

    let err = NombrePositif::try_from(-5);
    println!("-5 → {:?}", err);
}
