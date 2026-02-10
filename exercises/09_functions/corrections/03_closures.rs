// CORRIGÉ - Compile : rustc 03_closures_corrige.rs && ./03_closures_corrige

fn main() {
    let nombres = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let somme: i32 = nombres
        .iter()
        .filter(|&x| x % 2 == 0)
        .map(|x| x * x)
        .sum();

    println!("Somme des carrés pairs = {}", somme);
}
