// Compile : rustc 01_from_into.rs && ./01_from_into
// Sujet : traits From et Into

#[derive(Debug)]
struct Celsius(f64);

#[derive(Debug)]
struct Fahrenheit(f64);

// TODO: Implémente From<Celsius> pour Fahrenheit
// Formule : F = C * 9/5 + 32
// impl From<Celsius> for Fahrenheit {
//     fn from(c: Celsius) -> Self {
//         ...
//     }
// }

fn main() {
    let eau_bouillante = Celsius(100.0);
    // TODO: Convertis avec Fahrenheit::from(...) et affiche
    // Puis convertis avec .into() et affiche
    todo!("From et Into");
}
