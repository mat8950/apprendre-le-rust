// CORRIGE - Compile : rustc 01_threads_corrige.rs && ./01_threads_corrige
// Sujet : threads

use std::thread;

fn main() {
    let handles: Vec<_> = (0..5)
        .map(|i| {
            thread::spawn(move || {
                println!("Thread {} dit bonjour !", i);
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("Erreur lors du join du thread");
    }
    println!("Tous les threads sont termines.");
}
