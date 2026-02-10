// CORRIGÉ - Compile : rustc 02_inference_corrige.rs && ./02_inference_corrige

type Entier = i64;

fn main() {
    // Inférence : le compilateur déduit Vec<u32>
    let mut vec = Vec::new();
    vec.push(1_u32);
    vec.push(2);
    vec.push(3);
    println!("Vec inféré : {:?}", vec);

    // Turbofish : parse avec type explicite
    let nombre = "42".parse::<i64>().unwrap();
    println!("Parsé avec turbofish : {}", nombre);

    // Alias de type
    let x: Entier = 100;
    println!("Alias Entier (i64) : {}", x);
}
