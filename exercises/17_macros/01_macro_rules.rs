// Compile : rustc 01_macro_rules.rs && ./01_macro_rules
// Sujet : créer des macros avec macro_rules!

// TODO: Crée une macro debug_var! qui prend un nom de variable et affiche :
//   "nom_variable = valeur"
// Indice : macro_rules! debug_var {
//     ($var:expr) => { println!("{} = {:?}", stringify!($var), $var); }
// }

fn main() {
    let x = 42;
    let nom = "Alice";
    // TODO: Appelle debug_var!(x); et debug_var!(nom);
    todo!("Macro debug_var!");
}
