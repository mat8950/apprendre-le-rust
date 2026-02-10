// Compile : rustc 03_arrays.rs && ./03_arrays
// Sujet : arrays et slices

fn main() {
    let notes: [f64; 6] = [12.5, 15.0, 8.0, 17.5, 14.0, 9.5];

    // TODO: Affiche le nombre d'éléments avec .len()
    // Crée un slice des 3 premières notes avec &notes[..3]
    // Appelle la fonction moyenne() sur le slice et affiche le résultat
    todo!("Travaille avec les arrays et slices");
}

// TODO: Écris cette fonction qui calcule la moyenne d'un slice
fn moyenne(slice: &[f64]) -> f64 {
    todo!("Calcule la moyenne");
}
