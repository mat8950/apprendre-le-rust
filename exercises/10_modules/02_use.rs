// Compile : rustc 02_use.rs && ./02_use
// Sujet : use, super, self, modules imbriqués

mod animaux {
    pub mod chiens {
        pub fn aboyer() -> &'static str { "Woof!" }
    }
    pub mod chats {
        pub fn miauler() -> &'static str { "Miaou!" }
        pub fn ronronner() -> &'static str {
            // TODO: Utilise super::chiens::aboyer() ici juste pour montrer super
            // Retourne "Rrrrr..."
            todo!("Utilise super::");
        }
    }
}

fn main() {
    // TODO: Utilise `use animaux::chiens::aboyer;` pour raccourcir l'appel
    // Affiche les résultats de aboyer(), miauler(), ronronner()
    todo!("use pour raccourcir les chemins");
}
