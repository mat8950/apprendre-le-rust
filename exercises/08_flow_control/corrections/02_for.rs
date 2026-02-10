// CORRIGÉ - Compile : rustc 02_for_corrige.rs && ./02_for_corrige

fn main() {
    println!("Table de multiplication de 7 :");
    for i in 1..=10 {
        println!("7 x {} = {}", i, 7 * i);
    }
}
