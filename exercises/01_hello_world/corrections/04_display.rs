// CORRIGE - Compile : rustc 04_display_corrige.rs && ./04_display_corrige

use std::fmt;

struct Temperature {
    celsius: f64,
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}°C", self.celsius)
    }
}

fn main() {
    let t = Temperature { celsius: 36.6 };
    println!("Temperature : {}", t);
    println!("to_string : {}", t.to_string());
}
