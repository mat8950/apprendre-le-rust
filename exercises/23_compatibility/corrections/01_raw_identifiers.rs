// CORRIGÉ - Compile : rustc 01_raw_identifiers_corrige.rs && ./01_raw_identifiers_corrige
// Sujet : identifiants bruts r#

fn r#loop() -> &'static str {
    "boucle"
}

fn main() {
    let resultat = r#loop();
    println!("r#loop() retourne : {}", resultat);

    let r#type = "entier";
    println!("r#type = {}", r#type);
}
