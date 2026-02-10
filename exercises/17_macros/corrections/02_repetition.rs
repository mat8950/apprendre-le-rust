// CORRIGE - Compile : rustc 02_repetition_corrige.rs && ./02_repetition_corrige
// Sujet : macros avec repetition

use std::collections::HashMap;

macro_rules! hashmap {
    ($($key:expr => $val:expr),* $(,)?) => {{
        let mut map = HashMap::new();
        $(map.insert($key, $val);)*
        map
    }};
}

fn main() {
    let scores = hashmap! {
        "Alice" => 95,
        "Bob" => 87,
        "Charlie" => 92,
    };

    for (nom, score) in &scores {
        println!("{} a obtenu {}", nom, score);
    }
    println!("HashMap cree avec la macro hashmap! ({} elements)", scores.len());
}
