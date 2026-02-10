// CORRIGÉ - Compile : rustc 01_blocs_corrige.rs && ./01_blocs_corrige

fn main() {
    let hyp = {
        let a = 3.0_f64;
        let b = 4.0_f64;
        (a * a + b * b).sqrt()
    };

    println!("Hypoténuse = {}", hyp);
}
