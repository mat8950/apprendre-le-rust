// CORRIGÉ - Compile : rustc 02_methodes_corrige.rs && ./02_methodes_corrige

struct Rectangle {
    largeur: f64,
    hauteur: f64,
}

impl Rectangle {
    fn new(l: f64, h: f64) -> Self {
        Rectangle { largeur: l, hauteur: h }
    }

    fn aire(&self) -> f64 {
        self.largeur * self.hauteur
    }

    fn perimetre(&self) -> f64 {
        2.0 * (self.largeur + self.hauteur)
    }

    fn est_carre(&self) -> bool {
        (self.largeur - self.hauteur).abs() < f64::EPSILON
    }
}

fn main() {
    let rect = Rectangle::new(5.0, 3.0);
    println!("Rectangle {}x{}", rect.largeur, rect.hauteur);
    println!("Aire : {}", rect.aire());
    println!("Périmètre : {}", rect.perimetre());
    println!("Est un carré : {}", rect.est_carre());

    let carre = Rectangle::new(4.0, 4.0);
    println!("\nCarré {}x{}", carre.largeur, carre.hauteur);
    println!("Aire : {}", carre.aire());
    println!("Est un carré : {}", carre.est_carre());
}
