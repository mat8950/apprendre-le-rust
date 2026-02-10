// Compile : rustc 02_result.rs && ./02_result
// Sujet : Result<T, E> et gestion d'erreurs

#[derive(Debug)]
enum ErreurMath {
    DivisionParZero,
    Negatif,
}

// TODO: Écris fn diviser(a: f64, b: f64) -> Result<f64, ErreurMath>
// Retourne Err(DivisionParZero) si b == 0.0
// TODO: Écris fn racine(x: f64) -> Result<f64, ErreurMath>
// Retourne Err(Negatif) si x < 0.0

fn main() {
    // TODO: Teste les deux fonctions, affiche Ok et Err avec match
    todo!("Result avec erreurs custom");
}
