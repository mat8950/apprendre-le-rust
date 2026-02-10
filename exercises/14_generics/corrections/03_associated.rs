// CORRIGÉ - Compile : rustc 03_associated_corrige.rs && ./03_associated_corrige

trait Conteneur {
    type Item;
    fn premier(&self) -> Option<&Self::Item>;
    fn taille(&self) -> usize;
}

impl Conteneur for Vec<i32> {
    type Item = i32;

    fn premier(&self) -> Option<&i32> {
        self.first()
    }

    fn taille(&self) -> usize {
        self.len()
    }
}

fn main() {
    let v: Vec<i32> = vec![10, 20, 30];
    println!("Taille : {}", v.taille());
    match v.premier() {
        Some(val) => println!("Premier élément : {}", val),
        None => println!("Conteneur vide"),
    }

    let vide: Vec<i32> = vec![];
    println!("Taille vide : {}", vide.taille());
    match vide.premier() {
        Some(val) => println!("Premier : {}", val),
        None => println!("Conteneur vide"),
    }
}
