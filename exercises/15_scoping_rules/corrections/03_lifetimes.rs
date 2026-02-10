// CORRIGÉ - Compile : rustc 03_lifetimes_corrige.rs && ./03_lifetimes_corrige

fn le_plus_long<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let s1 = String::from("longue chaîne");
    let s2 = String::from("courte");
    let resultat = le_plus_long(s1.as_str(), s2.as_str());
    println!("Le plus long : {}", resultat);
}
