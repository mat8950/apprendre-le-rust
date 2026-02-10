// CORRIGÉ - Compile : rustc 01_traits_corrige.rs && ./01_traits_corrige

trait Animal {
    fn nom(&self) -> &str;
    fn cri(&self) -> &str;
    fn presentation(&self) -> String {
        format!("Je suis {} et je fais {}", self.nom(), self.cri())
    }
}

struct Chien { nom: String }
struct Chat { nom: String }

impl Animal for Chien {
    fn nom(&self) -> &str { &self.nom }
    fn cri(&self) -> &str { "Woof!" }
}

impl Animal for Chat {
    fn nom(&self) -> &str { &self.nom }
    fn cri(&self) -> &str { "Miaou!" }
}

fn main() {
    let chien = Chien { nom: String::from("Rex") };
    let chat = Chat { nom: String::from("Moustache") };
    println!("{}", chien.presentation());
    println!("{}", chat.presentation());
}
