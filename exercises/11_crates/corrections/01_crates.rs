// CORRIGÉ - Compile : rustc 01_crates_corrige.rs && ./01_crates_corrige

mod maths {
    pub fn addition(a: f64, b: f64) -> f64 {
        interne();
        a + b
    }

    pub fn multiplication(a: f64, b: f64) -> f64 {
        interne();
        a * b
    }

    fn interne() {
        println!("fonction interne");
    }
}

fn main() {
    println!("3 + 4 = {}", maths::addition(3.0, 4.0));
    println!("3 * 4 = {}", maths::multiplication(3.0, 4.0));
    // maths::interne(); // Erreur : fonction privée
}
