// Compile : rustc 01_visibilite.rs && ./01_visibilite
// Sujet : modules et visibilité pub/privé

mod garage {
    pub struct Voiture {
        pub marque: String,
        km: u64,
    }

    impl Voiture {
        pub fn new(marque: &str) -> Self {
            todo!("Constructeur");
        }
        pub fn rouler(&mut self, distance: u64) {
            todo!("Ajoute distance à km");
        }
        pub fn afficher(&self) {
            todo!("Affiche marque et km");
        }
    }
}

fn main() {
    // TODO: Crée une Voiture, fais-la rouler, affiche-la
    // Note : tu ne peux PAS accéder à .km directement (privé)
    todo!("Utilise le module garage");
}
