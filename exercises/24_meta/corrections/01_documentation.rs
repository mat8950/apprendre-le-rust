// CORRIGÉ - Compile : rustc 01_documentation_corrige.rs && ./01_documentation_corrige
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
    let rayons = [1.0, 5.0, 10.0];
    for r in rayons {
        println!("Cercle r={} → aire={:.2}", r, aire_cercle(r));
    }

    println!("\nBravo ! Tu as terminé Rust by Example !");
}
