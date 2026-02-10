// CORRIGÉ - Compile : rustc 03_strings_corrige.rs && ./03_strings_corrige

use std::fmt;

struct Couleur { r: u8, g: u8, b: u8 }

impl fmt::Display for Couleur {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

fn main() {
    let rouge = Couleur { r: 255, g: 0, b: 0 };
    println!("Couleur : {}", rouge);
    println!("to_string : {}", rouge.to_string());

    let nombre: i32 = "42".parse().unwrap();
    println!("Parsé depuis String : {}", nombre);
}
