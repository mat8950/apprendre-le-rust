// Compile : rustc 03_lifetimes.rs && ./03_lifetimes
// Sujet : annotations de lifetime

// TODO: Complète cette fonction pour qu'elle retourne la plus longue des deux chaînes
fn le_plus_long<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!("Retourne la chaîne la plus longue");
}

fn main() {
    let s1 = String::from("longue chaîne");
    let s2 = String::from("courte");
    let resultat = le_plus_long(s1.as_str(), s2.as_str());
    println!("Le plus long : {}", resultat);
}
