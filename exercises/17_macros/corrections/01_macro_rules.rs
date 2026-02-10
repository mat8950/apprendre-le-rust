// CORRIGE - Compile : rustc 01_macro_rules_corrige.rs && ./01_macro_rules_corrige
// Sujet : creer des macros avec macro_rules!

macro_rules! debug_var {
    ($var:expr) => {
        println!("{} = {:?}", stringify!($var), $var);
    };
}

fn main() {
    let x = 42;
    let nom = "Alice";
    debug_var!(x);
    debug_var!(nom);
    println!("Les deux variables ont ete affichees avec la macro debug_var!");
}
