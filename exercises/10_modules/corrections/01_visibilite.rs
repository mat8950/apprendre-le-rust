// CORRIGÉ - Compile : rustc 01_visibilite_corrige.rs && ./01_visibilite_corrige

mod garage {
    pub struct Voiture {
        pub marque: String,
        km: u64,
    }

    impl Voiture {
        pub fn new(marque: &str) -> Self {
            Voiture {
                marque: String::from(marque),
                km: 0,
            }
        }

        pub fn rouler(&mut self, distance: u64) {
            self.km += distance;
        }

        pub fn afficher(&self) {
            println!("{} — {} km", self.marque, self.km);
        }
    }
}

fn main() {
    let mut voiture = garage::Voiture::new("Peugeot");
    println!("Marque : {}", voiture.marque);
    voiture.rouler(150);
    voiture.rouler(80);
    voiture.afficher();
}
