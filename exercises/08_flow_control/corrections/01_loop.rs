// CORRIGÉ - Compile : rustc 01_loop_corrige.rs && ./01_loop_corrige

fn main() {
    let mut n = 1;

    let resultat = loop {
        if n * n > 1000 {
            break n;
        }
        n += 1;
    };

    println!("Premier carré > 1000 : {} ({}² = {})", resultat, resultat, resultat * resultat);
}
