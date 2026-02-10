// CORRIGÉ - Compile : rustc 02_if_expression_corrige.rs && ./02_if_expression_corrige

fn main() {
    let age = 17;

    let categorie = if age < 12 {
        "enfant"
    } else if age < 18 {
        "ado"
    } else {
        "adulte"
    };

    println!("{} ans → {}", age, categorie);
}
