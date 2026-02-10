// CORRIGE - Compile : rustc 01_vec_string_corrige.rs && ./01_vec_string_corrige
// Sujet : Vec<T> et String

fn main() {
    let nombres = vec![1, 2, 3, 4, 5];
    let carres: Vec<i32> = nombres.iter().map(|x| x * x).collect();
    println!("Nombres : {:?}", nombres);
    println!("Carres  : {:?}", carres);

    let phrase = "Hello".to_string() + " " + "World";
    println!("Phrase : {}", phrase);
    println!("Longueur : {}", phrase.len());
    println!("Contient \"World\" : {}", phrase.contains("World"));
}
