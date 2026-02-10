// Compile : rustc 03_rc.rs && ./03_rc
// Sujet : Rc<T> pour ownership partagé

use std::rc::Rc;

fn main() {
    // TODO: Crée un Rc<String> contenant "donnée partagée"
    // Clone-le 2 fois (Rc::clone, pas .clone())
    // Affiche Rc::strong_count à chaque étape
    // Montre que toutes les références pointent vers la même donnée
    todo!("Rc et compteur de références");
}
