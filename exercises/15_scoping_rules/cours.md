# 15 - Regles de portee (Scoping Rules)

> Reference : [Rust by Example - Scoping Rules](https://doc.rust-lang.org/rust-by-example/scope.html)

## Introduction

Les regles de portee en Rust sont au coeur du systeme de gestion memoire. Elles permettent de garantir la securite memoire **sans ramasse-miettes** (garbage collector). Les concepts cles sont : la propriete (ownership), l'emprunt (borrowing) et les durees de vie (lifetimes).

## RAII (Resource Acquisition Is Initialization)

En Rust, quand une variable sort de sa portee, ses ressources sont automatiquement liberees. Le trait `Drop` est appele automatiquement :

```rust
struct Fichier {
    nom: String,
}

impl Drop for Fichier {
    fn drop(&mut self) {
        println!("Fermeture du fichier : {}", self.nom);
    }
}

fn main() {
    let _f = Fichier { nom: String::from("donnees.txt") };
    println!("Fichier ouvert");
    // "Fermeture du fichier : donnees.txt" sera affiche ici automatiquement
}
```

## Propriete (Ownership) et deplacement (Move)

Chaque valeur en Rust a un **proprietaire unique**. Quand on assigne une valeur a une autre variable, il y a **deplacement** (move) pour les types non-Copy :

```rust
fn main() {
    // Les String sont deplaces (move)
    let s1 = String::from("bonjour");
    let s2 = s1;  // s1 est DEPLACE dans s2
    // println!("{}", s1);  // ERREUR : s1 n'est plus valide

    println!("{}", s2);  // OK

    // Les types primitifs sont copies (Copy)
    let n1 = 42;
    let n2 = n1;  // n1 est COPIE
    println!("{} {}", n1, n2);  // OK, les deux sont valides
}
```

### Move dans les fonctions

```rust
fn prendre_propriete(s: String) {
    println!("J'ai pris : {}", s);
} // s est libere ici

fn donner_propriete() -> String {
    String::from("cadeau")
} // La propriete est transferee a l'appelant

fn main() {
    let s = String::from("hello");
    prendre_propriete(s);
    // println!("{}", s);  // ERREUR : s a ete deplace

    let s2 = donner_propriete();
    println!("{}", s2);  // OK
}
```

## Emprunt (Borrowing)

Au lieu de transferer la propriete, on peut **emprunter** une valeur avec des references :

### Reference immutable (`&T`)

```rust
fn calculer_longueur(s: &String) -> usize {
    s.len()
} // s sort de portee, mais comme c'est une reference, rien n'est libere

fn main() {
    let s = String::from("bonjour");
    let longueur = calculer_longueur(&s);  // Emprunt immutable
    println!("{} fait {} caracteres", s, longueur);  // s est toujours valide
}
```

### Reference mutable (`&mut T`)

```rust
fn ajouter_texte(s: &mut String) {
    s.push_str(" le monde");
}

fn main() {
    let mut s = String::from("bonjour");
    ajouter_texte(&mut s);
    println!("{}", s);  // "bonjour le monde"
}
```

### Regles d'emprunt

Les regles fondamentales :
1. On peut avoir **plusieurs references immutables** `&T` en meme temps
2. Ou **une seule reference mutable** `&mut T`
3. **Jamais les deux en meme temps**

```rust
fn main() {
    let mut s = String::from("hello");

    // Plusieurs emprunts immutables : OK
    let r1 = &s;
    let r2 = &s;
    println!("{} {}", r1, r2);

    // Emprunt mutable apres que les immutables ne sont plus utilises : OK
    let r3 = &mut s;
    r3.push_str(" world");
    println!("{}", r3);
}
```

## Durees de vie (Lifetimes)

Les lifetimes indiquent au compilateur combien de temps une reference reste valide. La plupart du temps, elles sont inferees automatiquement (elision).

### Annotations explicites

```rust
// 'a indique que la reference retournee vit aussi longtemps que les deux parametres
fn le_plus_long<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}

fn main() {
    let s1 = String::from("longue chaine");
    let resultat;
    {
        let s2 = String::from("court");
        resultat = le_plus_long(&s1, &s2);
        println!("Le plus long : {}", resultat);
    }
    // On ne peut pas utiliser `resultat` ici si s2 est detruite
}
```

### Lifetimes dans les structs

Si une struct contient une reference, elle doit avoir un parametre de lifetime :

```rust
#[derive(Debug)]
struct Extrait<'a> {
    texte: &'a str,
}

impl<'a> Extrait<'a> {
    fn nouveau(texte: &'a str) -> Self {
        Extrait { texte }
    }

    fn contenu(&self) -> &str {
        self.texte
    }
}

fn main() {
    let roman = String::from("Il etait une fois dans un pays lointain...");
    let ext = Extrait::nouveau(&roman[0..24]);
    println!("Extrait : {:?}", ext);
}
```

### Lifetime `'static`

La lifetime `'static` dure pendant toute l'execution du programme :

```rust
// Les chaines litterales ont une lifetime 'static
let s: &'static str = "Je vis pour toujours";

// Les constantes aussi
static COMPTEUR: i32 = 0;
```

### Elision des lifetimes

Le compilateur infere automatiquement les lifetimes dans les cas simples :

```rust
// Ce que vous ecrivez :
fn premier_mot(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

// Ce que le compilateur comprend :
// fn premier_mot<'a>(s: &'a str) -> &'a str { ... }
```

Regles d'elision :
1. Chaque reference en parametre recoit sa propre lifetime
2. S'il y a un seul parametre de reference, sa lifetime est assignee a toutes les sorties
3. S'il y a `&self` ou `&mut self`, la lifetime de self est assignee aux sorties

## Resume

| Concept | Description |
|---------|-------------|
| Ownership | Chaque valeur a un proprietaire unique |
| Move | Transfert de propriete (types non-Copy) |
| Copy | Duplication implicite (i32, f64, bool, etc.) |
| `&T` | Reference immutable (emprunt en lecture) |
| `&mut T` | Reference mutable (emprunt en ecriture) |
| Drop | Nettoyage automatique en fin de portee |
| `'a` | Annotation de lifetime |
| `'static` | Lifetime du programme entier |
| Elision | Inference automatique des lifetimes |
