// CORRIGE - Compile : rustc 03_constants_corrige.rs && ./03_constants_corrige

const PI: f64 = 3.141592653589793;
const MAX_JOUEURS: u32 = 4;
static NOM_JEU: &str = "Rust Arena";

fn main() {
    println!("PI = {}", PI);
    println!("Max joueurs = {}", MAX_JOUEURS);
    println!("Nom du jeu = {}", NOM_JEU);

    let rayon: f64 = 5.0;
    let aire = PI * rayon * rayon;
    println!("Aire d'un cercle de rayon {} : {:.2}", rayon, aire);
}
