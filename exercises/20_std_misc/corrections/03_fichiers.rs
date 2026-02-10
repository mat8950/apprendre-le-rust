// CORRIGE - Compile : rustc 03_fichiers_corrige.rs && ./03_fichiers_corrige
// Sujet : lecture/ecriture de fichiers

use std::fs;
use std::io::Write;

fn main() {
    let chemin = "test.txt";

    let mut fichier = fs::File::create(chemin).expect("Impossible de creer le fichier");
    fichier.write_all(b"Hello, fichier !").expect("Impossible d'ecrire");
    println!("Fichier ecrit avec succes.");

    let contenu = fs::read_to_string(chemin).expect("Impossible de lire le fichier");
    println!("Contenu lu : {}", contenu);

    fs::remove_file(chemin).expect("Impossible de supprimer le fichier");
    println!("Fichier supprime.");
}
