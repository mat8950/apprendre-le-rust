// CORRIGE - Compile : rustc 01_println_corrige.rs && ./01_println_corrige

fn main() {
    println!("Je m'appelle {} et j'ai {} ans", "Alice", 30);
    println!("{0} {0} {0}", "Rust");
    println!("langage={lang}, version={ver}", lang = "Rust", ver = 2024);
}
