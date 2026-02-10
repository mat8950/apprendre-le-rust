# 20 - Divers de la Bibliothèque Standard (Std Misc)

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/std_misc.html](https://doc.rust-lang.org/rust-by-example/std_misc.html)

Ce chapitre couvre des fonctionnalités diverses mais essentielles de la bibliothèque standard : threads, canaux de communication, gestion de fichiers, chemins, processus fils et arguments de programme.

---

## Threads

Rust permet de créer des threads avec `std::thread::spawn`. Le modèle de propriété garantit la sécurité mémoire même en contexte concurrent.

```rust
use std::thread;
use std::time::Duration;

fn main() {
    // Créer un thread
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("Thread fils : {}", i);
            thread::sleep(Duration::from_millis(100));
        }
        42 // valeur de retour
    });

    // Le thread principal continue
    println!("Thread principal continue...");

    // join() attend la fin du thread et récupère le résultat
    let resultat = handle.join().unwrap();
    println!("Le thread a retourné : {}", resultat);
}
```

### move closures

Pour transférer la propriété de variables au thread, on utilise `move` :

```rust
use std::thread;

fn main() {
    let donnees = vec![1, 2, 3];

    // move transfère la propriété de 'donnees' au thread
    let handle = thread::spawn(move || {
        println!("Données dans le thread : {:?}", donnees);
    });

    // donnees n'est plus accessible ici (moved)
    // println!("{:?}", donnees); // ERREUR !

    handle.join().unwrap();
}
```

---

## Channels (Canaux)

Les canaux `mpsc` (Multiple Producer, Single Consumer) permettent la communication entre threads de manière sûre.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    // Créer un canal : tx (transmitter/envoyeur), rx (receiver/receveur)
    let (tx, rx) = mpsc::channel();

    // Cloner tx pour avoir plusieurs producteurs
    let tx2 = tx.clone();

    thread::spawn(move || {
        tx.send("Message du thread 1").unwrap();
    });

    thread::spawn(move || {
        tx2.send("Message du thread 2").unwrap();
    });

    // Recevoir les messages
    for _ in 0..2 {
        let msg = rx.recv().unwrap(); // bloquant
        println!("Reçu : {}", msg);
    }
}
```

### Méthodes de réception

```rust
use std::sync::mpsc;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    // recv() : bloque jusqu'à réception
    // try_recv() : non-bloquant, retourne Err si vide
    // recv_timeout() : bloque avec un délai maximum

    tx.send(42).unwrap();
    drop(tx); // Ferme le canal côté envoi

    // Itérer sur les messages jusqu'à fermeture
    for val in rx {
        println!("Reçu : {}", val);
    }
}
```

---

## Path et PathBuf

`Path` (équivalent de `&str`) et `PathBuf` (équivalent de `String`) gèrent les chemins de fichiers de manière portable entre OS.

```rust
use std::path::{Path, PathBuf};

fn main() {
    // Créer un Path
    let chemin = Path::new("/home/utilisateur/documents/fichier.txt");

    // Composants
    println!("Nom du fichier : {:?}", chemin.file_name());     // Some("fichier.txt")
    println!("Extension : {:?}", chemin.extension());           // Some("txt")
    println!("Parent : {:?}", chemin.parent());                 // Some("/home/utilisateur/documents")
    println!("Existe ? {}", chemin.exists());                   // false (probablement)
    println!("Est absolu ? {}", chemin.is_absolute());          // true

    // PathBuf : chemin mutable possédé
    let mut chemin_mut = PathBuf::from("/home/utilisateur");
    chemin_mut.push("documents");
    chemin_mut.push("notes.txt");
    println!("Chemin complet : {}", chemin_mut.display());

    // Joindre des chemins
    let base = Path::new("/home");
    let complet = base.join("utilisateur").join("fichier.txt");
    println!("Joint : {}", complet.display());
}
```

---

## File I/O (Entrées/Sorties fichiers)

La gestion de fichiers passe principalement par `std::fs::File` et le module `std::fs`.

### Écrire dans un fichier

```rust
use std::fs::File;
use std::io::Write;

fn main() {
    // Créer et écrire dans un fichier
    let mut fichier = File::create("sortie.txt").expect("Impossible de créer le fichier");
    fichier.write_all(b"Bonjour depuis Rust !\n").expect("Erreur d'écriture");
    fichier.write_all(b"Deuxième ligne.\n").expect("Erreur d'écriture");

    println!("Fichier écrit avec succès !");
}
```

### Lire un fichier

```rust
use std::fs;

fn main() {
    // Lire tout le contenu en une fois
    let contenu = fs::read_to_string("sortie.txt").expect("Impossible de lire le fichier");
    println!("Contenu :\n{}", contenu);
}
```

### Lire ligne par ligne avec BufReader

```rust
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let fichier = File::open("sortie.txt").expect("Impossible d'ouvrir le fichier");
    let lecteur = BufReader::new(fichier);

    for (i, ligne) in lecteur.lines().enumerate() {
        let ligne = ligne.expect("Erreur de lecture");
        println!("Ligne {} : {}", i + 1, ligne);
    }
}
```

---

## Child Processes (Processus fils)

`std::process::Command` permet de lancer des processus externes.

```rust
use std::process::Command;

fn main() {
    // Exécuter une commande simple
    let sortie = Command::new("echo")
        .arg("Bonjour depuis un processus fils")
        .output()
        .expect("Échec de la commande");

    println!("Statut : {}", sortie.status);
    println!("Stdout : {}", String::from_utf8_lossy(&sortie.stdout));

    // Vérifier si la commande a réussi
    if sortie.status.success() {
        println!("Commande réussie !");
    }

    // Exécuter avec status() (ne capture pas la sortie)
    let status = Command::new("ls")
        .arg("-la")
        .status()
        .expect("Échec de la commande");

    println!("Code de sortie : {}", status);
}
```

---

## Filesystem (Système de fichiers)

Le module `std::fs` offre des fonctions pour manipuler le système de fichiers.

```rust
use std::fs;

fn main() {
    // Créer un répertoire
    fs::create_dir("mon_dossier").unwrap_or_else(|e| {
        println!("Le dossier existe peut-être déjà : {}", e);
    });

    // Créer des répertoires imbriqués
    fs::create_dir_all("dossier/sous_dossier/profond").unwrap();

    // Lister le contenu d'un répertoire
    if let Ok(entries) = fs::read_dir(".") {
        for entry in entries {
            let entry = entry.unwrap();
            println!("{:?} - est un dossier ? {}", entry.file_name(), entry.path().is_dir());
        }
    }

    // Copier un fichier
    // fs::copy("source.txt", "destination.txt").unwrap();

    // Renommer / déplacer
    // fs::rename("ancien.txt", "nouveau.txt").unwrap();

    // Supprimer un fichier
    // fs::remove_file("fichier.txt").unwrap();

    // Supprimer un répertoire (doit être vide)
    // fs::remove_dir("mon_dossier").unwrap();

    // Supprimer un répertoire et tout son contenu
    // fs::remove_dir_all("dossier").unwrap();
}
```

---

## Program Arguments (Arguments de programme)

`std::env::args()` retourne un itérateur sur les arguments de la ligne de commande.

```rust
use std::env;

fn main() {
    // args() retourne un itérateur de String
    let args: Vec<String> = env::args().collect();

    println!("Nombre d'arguments : {}", args.len());
    println!("Nom du programme : {}", args[0]);

    // Parcourir les arguments (en sautant le nom du programme)
    for (i, arg) in args.iter().enumerate().skip(1) {
        println!("Argument {} : {}", i, arg);
    }

    // Exemple d'utilisation
    if args.len() > 1 {
        println!("Premier argument : {}", args[1]);
    } else {
        println!("Aucun argument fourni. Usage : ./exercice arg1 arg2");
    }
}
```

---

## FFI (Foreign Function Interface)

FFI permet d'appeler des fonctions écrites dans d'autres langages (principalement C).

```rust
// Déclarer des fonctions C externes
extern "C" {
    fn abs(input: i32) -> i32;
    fn sqrt(input: f64) -> f64;
}

fn main() {
    // L'appel de fonctions FFI est toujours unsafe
    unsafe {
        println!("Valeur absolue de -5 (via libc) : {}", abs(-5));
        println!("Racine carrée de 16.0 (via libc) : {}", sqrt(16.0));
    }
}
```

**Attention** : Les appels FFI sont toujours `unsafe` car le compilateur Rust ne peut pas vérifier les garanties de sécurité du code externe.

---

## Résumé

| Fonctionnalité | Module | Usage principal |
|----------------|--------|-----------------|
| Threads | `std::thread` | Calcul parallèle |
| Channels | `std::sync::mpsc` | Communication inter-threads |
| Path/PathBuf | `std::path` | Chemins cross-platform |
| File I/O | `std::fs::File` | Lecture/écriture fichiers |
| BufReader | `std::io::BufReader` | Lecture ligne par ligne |
| Command | `std::process::Command` | Processus externes |
| Filesystem | `std::fs` | Manipulation fichiers/dossiers |
| Arguments | `std::env::args` | Arguments CLI |
| FFI | `extern "C"` | Interop avec C |
