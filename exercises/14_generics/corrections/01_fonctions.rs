// CORRIGÉ - Compile : rustc 01_fonctions_corrige.rs && ./01_fonctions_corrige

fn maximum<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}

fn main() {
    println!("max(3, 7) = {}", maximum(3, 7));
    println!("max(3.14, 2.71) = {}", maximum(3.14, 2.71));
    println!("max(\"abc\", \"xyz\") = {}", maximum("abc", "xyz"));
}
