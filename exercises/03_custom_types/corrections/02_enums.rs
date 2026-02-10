// CORRIGE - Compile : rustc 02_enums_corrige.rs && ./02_enums_corrige

enum Animal {
    Chien { nom: String },
    Chat { nom: String, interieur: bool },
    Poisson,
}

fn decrire(a: &Animal) {
    match a {
        Animal::Chien { nom } => println!("{} est un chien fidele", nom),
        Animal::Chat { nom, interieur } => {
            if *interieur {
                println!("{} est un chat d'interieur", nom);
            } else {
                println!("{} est un chat d'exterieur", nom);
            }
        }
        Animal::Poisson => println!("Un poisson, silencieux comme toujours"),
    }
}

fn main() {
    let chien = Animal::Chien { nom: String::from("Rex") };
    let chat = Animal::Chat { nom: String::from("Minou"), interieur: true };
    let poisson = Animal::Poisson;

    decrire(&chien);
    decrire(&chat);
    decrire(&poisson);
}
