// CORRIGE - Compile : rustc 01_mutabilite_corrige.rs && ./01_mutabilite_corrige

fn main() {
    let mut compteur = 0;
    compteur += 1;
    compteur += 1;
    compteur += 1;
    println!("Compteur : {}", compteur);

    let mut salut = String::from("Bonjour");
    salut.push_str(" monde");
    println!("{}", salut);
}
