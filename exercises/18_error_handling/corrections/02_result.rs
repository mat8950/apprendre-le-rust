// CORRIGE - Compile : rustc 02_result_corrige.rs && ./02_result_corrige
// Sujet : Result<T, E> et gestion d'erreurs

#[derive(Debug)]
enum ErreurMath {
    DivisionParZero,
    Negatif,
}

fn diviser(a: f64, b: f64) -> Result<f64, ErreurMath> {
    if b == 0.0 {
        Err(ErreurMath::DivisionParZero)
    } else {
        Ok(a / b)
    }
}

fn racine(x: f64) -> Result<f64, ErreurMath> {
    if x < 0.0 {
        Err(ErreurMath::Negatif)
    } else {
        Ok(x.sqrt())
    }
}

fn main() {
    match diviser(10.0, 3.0) {
        Ok(r) => println!("10 / 3 = {:.2}", r),
        Err(e) => println!("Erreur : {:?}", e),
    }

    match diviser(10.0, 0.0) {
        Ok(r) => println!("10 / 0 = {:.2}", r),
        Err(e) => println!("Erreur : {:?}", e),
    }

    match racine(25.0) {
        Ok(r) => println!("racine(25) = {}", r),
        Err(e) => println!("Erreur : {:?}", e),
    }

    match racine(-4.0) {
        Ok(r) => println!("racine(-4) = {}", r),
        Err(e) => println!("Erreur : {:?}", e),
    }
}
