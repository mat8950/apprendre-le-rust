// Compile : rustc 02_repetition.rs && ./02_repetition
// Sujet : macros avec répétition

use std::collections::HashMap;

// TODO: Crée une macro hashmap! qui permet d'écrire :
//   let m = hashmap!{ "clé1" => 1, "clé2" => 2 };
// Indice : macro_rules! hashmap {
//     ($($key:expr => $val:expr),* $(,)?) => {{
//         let mut map = HashMap::new();
//         $(map.insert($key, $val);)*
//         map
//     }}
// }

fn main() {
    // TODO: Crée un HashMap avec la macro et affiche-le
    todo!("Macro hashmap! avec répétition");
}
