// Compile : rustc 02_channels.rs && ./02_channels
// Sujet : channels pour communication inter-threads

use std::sync::mpsc;
use std::thread;

fn main() {
    // TODO: Crée un channel avec mpsc::channel()
    // Spawn un thread qui envoie 5 messages : "message 1", "message 2", etc.
    // Dans main, reçois et affiche chaque message avec rx.recv()
    todo!("Channel mpsc entre threads");
}
