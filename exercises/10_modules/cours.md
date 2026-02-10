# 10 - Modules

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/mod.html](https://doc.rust-lang.org/rust-by-example/mod.html)

## Introduction

Les modules permettent d'organiser le code en groupes logiques et de controler la **visibilite** (public/prive) des elements. En Rust, tout est **prive par defaut**.

## Declarer un module

On utilise le mot-cle `mod` pour creer un module :

```rust
mod mathematiques {
    // Tout ici est prive par defaut

    // Fonction publique
    pub fn addition(a: i32, b: i32) -> i32 {
        a + b
    }

    // Fonction privee (non accessible depuis l'exterieur)
    fn aide_interne() {
        println!("Fonction interne");
    }

    // Fonction publique qui utilise la fonction privee
    pub fn calculer() {
        aide_interne();
        println!("Calcul termine");
    }
}

fn main() {
    // Acces via le chemin complet
    let resultat = mathematiques::addition(3, 4);
    println!("3 + 4 = {}", resultat);

    mathematiques::calculer();

    // ERREUR : aide_interne est privee
    // mathematiques::aide_interne();
}
```

## Visibilite avec `pub`

Par defaut, tout est prive. On utilise `pub` pour rendre un element accessible :

```rust
mod mon_module {
    // Fonction publique
    pub fn publique() {
        println!("Accessible depuis l'exterieur");
        privee(); // OK : dans le meme module
    }

    // Fonction privee
    fn privee() {
        println!("Seulement accessible dans ce module");
    }

    // Constante publique
    pub const VERSION: &str = "1.0.0";

    // Module imbrique
    pub mod sous_module {
        pub fn saluer() {
            println!("Bonjour depuis le sous-module !");
        }
    }
}

fn main() {
    mon_module::publique();
    println!("Version : {}", mon_module::VERSION);
    mon_module::sous_module::saluer();
}
```

## Visibilite des champs de struct

Les champs d'une struct dans un module sont **prives par defaut**, meme si la struct est publique :

```rust
mod employes {
    // La struct est publique, mais ses champs...
    pub struct Employe {
        pub nom: String,        // champ public
        pub poste: String,      // champ public
        salaire: f64,           // champ PRIVE
    }

    impl Employe {
        // Constructeur necessaire car salaire est prive
        pub fn nouveau(nom: &str, poste: &str, salaire: f64) -> Employe {
            Employe {
                nom: String::from(nom),
                poste: String::from(poste),
                salaire,
            }
        }

        // Getter pour le champ prive
        pub fn salaire(&self) -> f64 {
            self.salaire
        }

        // Methode publique qui accede au champ prive
        pub fn afficher(&self) {
            println!("{} - {} ({}E)", self.nom, self.poste, self.salaire);
        }
    }
}

fn main() {
    let emp = employes::Employe::nouveau("Alice", "Developpeur", 45000.0);

    // OK : champs publics
    println!("Nom : {}", emp.nom);
    println!("Poste : {}", emp.poste);

    // OK : via le getter
    println!("Salaire : {}", emp.salaire());

    // ERREUR : salaire est prive
    // println!("{}", emp.salaire);

    emp.afficher();
}
```

## `use` pour importer dans le scope

Le mot-cle `use` permet d'amener un element dans le scope courant sans utiliser le chemin complet :

```rust
mod geometrie {
    pub mod formes {
        pub fn cercle_aire(rayon: f64) -> f64 {
            std::f64::consts::PI * rayon * rayon
        }

        pub fn rectangle_aire(l: f64, h: f64) -> f64 {
            l * h
        }
    }

    pub mod couleurs {
        pub const ROUGE: &str = "#FF0000";
        pub const BLEU: &str = "#0000FF";
    }
}

// Importer des elements specifiques
use geometrie::formes::cercle_aire;
use geometrie::couleurs::{ROUGE, BLEU};  // import multiple

fn main() {
    // Pas besoin du chemin complet grace a `use`
    let aire = cercle_aire(5.0);
    println!("Aire : {:.2}", aire);
    println!("Rouge : {}, Bleu : {}", ROUGE, BLEU);
}
```

### Renommer avec `as`

```rust
mod a {
    pub fn afficher() {
        println!("Module A");
    }
}

mod b {
    pub fn afficher() {
        println!("Module B");
    }
}

use a::afficher as afficher_a;
use b::afficher as afficher_b;

fn main() {
    afficher_a();
    afficher_b();
}
```

## `super` et `self`

- `super` : fait reference au module **parent**
- `self` : fait reference au module **courant**

```rust
mod parent {
    pub fn saluer() {
        println!("Bonjour depuis le parent !");
    }

    pub mod enfant {
        pub fn appeler_parent() {
            // super:: remonte d'un niveau
            super::saluer();
        }

        pub fn appeler_frere() {
            // self:: fait reference au module courant
            self::travailler();
        }

        pub fn travailler() {
            println!("L'enfant travaille");
        }
    }
}

fn main() {
    parent::enfant::appeler_parent();  // "Bonjour depuis le parent !"
    parent::enfant::appeler_frere();   // "L'enfant travaille"
}
```

### Exemple plus complet avec `super`

```rust
fn fonction_racine() -> &'static str {
    "fonction a la racine"
}

mod niveau_1 {
    pub fn appeler_racine() {
        // super:: remonte au scope parent (ici, la racine du fichier)
        let msg = super::fonction_racine();
        println!("Depuis niveau_1 : {}", msg);
    }

    pub mod niveau_2 {
        pub fn appeler_niveau_1() {
            // super:: remonte a niveau_1
            super::appeler_racine();
        }

        pub fn appeler_racine() {
            // super::super:: remonte deux niveaux
            let msg = super::super::fonction_racine();
            println!("Depuis niveau_2 : {}", msg);
        }
    }
}

fn main() {
    niveau_1::appeler_racine();
    niveau_1::niveau_2::appeler_niveau_1();
    niveau_1::niveau_2::appeler_racine();
}
```

## Modules imbriques

Les modules peuvent etre imbriques a volonte :

```rust
mod application {
    pub mod config {
        pub const PORT: u16 = 8080;
        pub const HOST: &str = "localhost";

        pub fn url() -> String {
            format!("http://{}:{}", HOST, PORT)
        }
    }

    pub mod services {
        pub mod utilisateurs {
            pub fn lister() {
                println!("Liste des utilisateurs");
            }
        }

        pub mod produits {
            pub fn lister() {
                println!("Liste des produits");
            }
        }
    }
}

use application::config;
use application::services::utilisateurs;

fn main() {
    println!("URL : {}", config::url());
    utilisateurs::lister();
    application::services::produits::lister();
}
```

## Hierarchie de fichiers (theorie)

En pratique, les modules peuvent correspondre a des fichiers et dossiers. Avec `rustc` seul, tout est dans un fichier, mais voici la convention :

```
src/
  main.rs           // crate racine
  config.rs          // mod config;
  services/
    mod.rs           // mod services;
    utilisateurs.rs  // mod utilisateurs;
    produits.rs      // mod produits;
```

Ou avec l'edition 2021 (alternative) :

```
src/
  main.rs
  config.rs
  services.rs        // mod services; (au lieu de services/mod.rs)
  services/
    utilisateurs.rs
    produits.rs
```

Dans `main.rs` :
```rust
mod config;     // cherche config.rs
mod services;   // cherche services.rs ou services/mod.rs
```

**Note** : Avec `rustc` seul (sans Cargo), on declare generalement tout dans un seul fichier.

## Resume

| Concept | Syntaxe | Description |
|---------|---------|-------------|
| Declarer un module | `mod nom { ... }` | Cree un espace de noms |
| Rendre public | `pub fn`, `pub struct` | Accessible depuis l'exterieur |
| Champ public | `pub nom: Type` | Champ de struct accessible |
| Importer | `use chemin::element` | Amene dans le scope courant |
| Renommer | `use chemin as alias` | Import avec un autre nom |
| Module parent | `super::` | Remonte d'un niveau |
| Module courant | `self::` | Reference le module actuel |
