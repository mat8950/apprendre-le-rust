// CORRIGÉ - Compile : rustc 01_from_into_corrige.rs && ./01_from_into_corrige

#[derive(Debug)]
struct Celsius(f64);

#[derive(Debug)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let eau_bouillante = Celsius(100.0);
    let f = Fahrenheit::from(eau_bouillante);
    println!("100°C avec From → {:?}", f);

    let corps = Celsius(37.0);
    let f2: Fahrenheit = corps.into();
    println!("37°C avec Into → {:?}", f2);
}
