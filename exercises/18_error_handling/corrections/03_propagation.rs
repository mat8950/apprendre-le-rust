// CORRIGE - Compile : rustc 03_propagation_corrige.rs && ./03_propagation_corrige
// Sujet : propagation d'erreurs avec ?

use std::num::ParseIntError;

fn doubler_str(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.parse()?;
    Ok(n * 2)
}

fn main() {
    match doubler_str("21") {
        Ok(v) => println!("doubler_str(\"21\") = {}", v),
        Err(e) => println!("Erreur : {}", e),
    }

    match doubler_str("abc") {
        Ok(v) => println!("doubler_str(\"abc\") = {}", v),
        Err(e) => println!("Erreur avec \"abc\" : {}", e),
    }
}
