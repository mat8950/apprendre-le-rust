// CORRIGÉ - Compile : rustc 02_use_corrige.rs && ./02_use_corrige

mod animaux {
    pub mod chiens {
        pub fn aboyer() -> &'static str { "Woof!" }
    }
    pub mod chats {
        pub fn miauler() -> &'static str { "Miaou!" }
        pub fn ronronner() -> &'static str {
            let _bruit = super::chiens::aboyer();
            "Rrrrr..."
        }
    }
}

use animaux::chiens::aboyer;
use animaux::chats::{miauler, ronronner};

fn main() {
    println!("Chien : {}", aboyer());
    println!("Chat : {}", miauler());
    println!("Ronron : {}", ronronner());
}
