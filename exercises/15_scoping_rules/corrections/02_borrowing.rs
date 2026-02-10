// CORRIGÉ - Compile : rustc 02_borrowing_corrige.rs && ./02_borrowing_corrige

fn afficher(v: &Vec<i32>) {
    println!("Contenu : {:?}", v);
}

fn ajouter(v: &mut Vec<i32>, val: i32) {
    v.push(val);
    println!("Ajouté {}", val);
}

fn main() {
    let mut nombres = vec![1, 2, 3];
    afficher(&nombres);
    ajouter(&mut nombres, 4);
    ajouter(&mut nombres, 5);
    afficher(&nombres);
    println!("Vec toujours accessible : {:?}", nombres);
}
