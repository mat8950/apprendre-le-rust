// CORRIGÉ - Compile : rustc 01_ownership_corrige.rs && ./01_ownership_corrige

fn prendre(s: String) -> String {
    println!("Pris : {}", s);
    s
}

fn main() {
    let s = String::from("hello");
    let s = prendre(s); // ownership rendu par retour
    println!("Toujours accessible : {}", s);
}
