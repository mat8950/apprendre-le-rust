// Compile : rustc 01_documentation.rs && ./01_documentation
// Sujet : commentaires de documentation

/// Calcule l'aire d'un cercle.
///
/// # Arguments
/// * `rayon` - Le rayon du cercle (doit être positif)
///
/// # Examples
/// ```
/// let aire = aire_cercle(5.0);
/// assert!((aire - 78.54).abs() < 0.01);
/// ```
///
/// # Panics
/// Panic si le rayon est négatif.
fn aire_cercle(rayon: f64) -> f64 {
    assert!(rayon >= 0.0, "Le rayon doit être positif");
    std::f64::consts::PI * rayon * rayon
}

fn main() {
    // TODO: Appelle aire_cercle avec quelques valeurs et affiche les résultats
    // Puis affiche un message de félicitations : tu as terminé Rust by Example !
    todo!("Utilise la fonction documentée");
}
