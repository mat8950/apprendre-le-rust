// CORRIGÉ - Compile : rustc 04_if_let_corrige.rs && ./04_if_let_corrige

fn main() {
    let nombre: Option<i32> = Some(42);

    if let Some(n) = nombre {
        println!("Trouvé : {}", n);
    }

    // while let pour vider une pile
    let mut pile = vec![1, 2, 3];
    while let Some(val) = pile.pop() {
        println!("Dépilé : {}", val);
    }
    println!("Pile vidée !");
}
