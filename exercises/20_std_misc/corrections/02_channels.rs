// CORRIGE - Compile : rustc 02_channels_corrige.rs && ./02_channels_corrige
// Sujet : channels pour communication inter-threads

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for i in 1..=5 {
            tx.send(format!("message {}", i)).expect("Erreur d'envoi");
        }
    });

    for msg in rx {
        println!("Recu : {}", msg);
    }
    println!("Tous les messages ont ete recus.");
}
