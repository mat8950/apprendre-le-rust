// CORRIGE - Compile : rustc 03_arrays_corrige.rs && ./03_arrays_corrige

fn main() {
    let notes: [f64; 6] = [12.5, 15.0, 8.0, 17.5, 14.0, 9.5];
    println!("Nombre d'elements : {}", notes.len());
    let trois_premieres = &notes[..3];
    println!("3 premieres : {:?}", trois_premieres);
    println!("Moyenne des 3 premieres : {:.2}", moyenne(trois_premieres));
    println!("Moyenne totale : {:.2}", moyenne(&notes));
}

fn moyenne(slice: &[f64]) -> f64 {
    let somme: f64 = slice.iter().sum();
    somme / slice.len() as f64
}
