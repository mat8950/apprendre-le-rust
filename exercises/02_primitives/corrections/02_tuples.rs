// CORRIGE - Compile : rustc 02_tuples_corrige.rs && ./02_tuples_corrige

fn main() {
    let coord = (48.8566_f64, 2.3522_f64, "Paris");
    let (lat, lon, ville) = coord;
    println!("{} est a ({}, {})", ville, lat, lon);
}
