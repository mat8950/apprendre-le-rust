// CORRIGE - Compile : rustc 01_structs_corrige.rs && ./01_structs_corrige

struct Voiture {
    marque: String,
    annee: u16,
    km: u64,
}

struct Rgb(u8, u8, u8);

fn main() {
    let v = Voiture {
        marque: String::from("Peugeot"),
        annee: 2020,
        km: 45_000,
    };
    println!("{} ({}) - {} km", v.marque, v.annee, v.km);

    let couleur = Rgb(255, 128, 0);
    println!("Couleur : rgb({}, {}, {})", couleur.0, couleur.1, couleur.2);
}
