// CORRIGE - Compile : rustc 03_rc_corrige.rs && ./03_rc_corrige
// Sujet : Rc<T> pour ownership partage

use std::rc::Rc;

fn main() {
    let donnee = Rc::new(String::from("donnee partagee"));
    println!("Apres creation    : compteur = {}", Rc::strong_count(&donnee));

    let ref2 = Rc::clone(&donnee);
    println!("Apres 1er clone   : compteur = {}", Rc::strong_count(&donnee));

    let ref3 = Rc::clone(&donnee);
    println!("Apres 2eme clone  : compteur = {}", Rc::strong_count(&donnee));

    println!("ref1 = {}", donnee);
    println!("ref2 = {}", ref2);
    println!("ref3 = {}", ref3);
    println!("Toutes les references pointent vers la meme donnee !");
}
