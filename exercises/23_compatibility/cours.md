# 23 - Compatibilité

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/compatibility.html](https://doc.rust-lang.org/rust-by-example/compatibility.html)

Ce chapitre traite de la compatibilité en Rust, notamment les identifiants bruts (`raw identifiers`) qui permettent d'utiliser des mots réservés comme noms d'identifiants.

---

## Raw Identifiers (Identifiants bruts)

En Rust, certains mots sont **réservés** par le langage (comme `fn`, `let`, `loop`, `type`, `match`, etc.). Normalement, on ne peut pas les utiliser comme noms de variables, fonctions ou types.

Les **identifiants bruts** (`r#nom`) permettent de contourner cette restriction en préfixant le mot réservé avec `r#`.

### Syntaxe

```rust
fn main() {
    // "type" est un mot réservé, on ne peut pas l'utiliser directement
    // let type = "entier"; // ERREUR de compilation !

    // Avec r#, c'est possible
    let r#type = "entier";
    println!("Le type est : {}", r#type);
}
```

### Fonctions avec des noms réservés

```rust
// Impossible : fn loop() { }
// Possible avec r# :
fn r#loop() -> &'static str {
    "Cette fonction s'appelle 'loop' !"
}

fn r#match(valeur: i32) -> &'static str {
    if valeur > 0 {
        "positif"
    } else {
        "négatif ou zéro"
    }
}

fn main() {
    // Appel avec r# aussi
    println!("{}", r#loop());
    println!("{}", r#match(42));
}
```

---

## Pourquoi les identifiants bruts existent-ils ?

### 1. Interopérabilité FFI avec C

Les bibliothèques C peuvent avoir des fonctions dont le nom est un mot réservé en Rust :

```rust
extern "C" {
    // En C, "match" n'est pas un mot réservé
    // On peut avoir une fonction C nommée "match"
    fn r#match(input: *const u8) -> i32;
}
```

Sans `r#`, il serait impossible d'appeler une telle fonction C depuis Rust.

### 2. Compatibilité entre éditions Rust

Rust évolue par **éditions** (2015, 2018, 2021, 2024). Chaque nouvelle édition peut ajouter de nouveaux mots-clés :

| Mot-clé | Ajouté en | Avant c'était... |
|---------|-----------|-------------------|
| `async` | 2018 | Un identifiant valide |
| `await` | 2018 | Un identifiant valide |
| `dyn` | 2018 (obligatoire en 2021) | Optionnel |
| `gen` | 2024 (réservé) | Un identifiant valide |

Du code écrit en édition 2015 qui utilisait `async` comme nom de variable peut continuer à compiler grâce à `r#async` :

```rust
// Code ancien (édition 2015) utilisant "async" comme variable
// En édition 2018+, on doit écrire :
fn r#async() {
    println!("Cette fonction existait avant que async soit un mot-clé");
}

fn main() {
    r#async();
}
```

### 3. Génération de code

Les outils qui génèrent du code Rust (macros procédurales, bindgen, etc.) peuvent produire des identifiants qui entrent en conflit avec des mots réservés. `r#` résout ce problème automatiquement.

---

## Les éditions Rust

Rust utilise un système d'**éditions** pour introduire des changements incompatibles sans casser le code existant.

### Principe

- Le compilateur supporte TOUTES les éditions simultanément
- Les crates de différentes éditions peuvent interopérer
- L'édition est spécifiée par crate (dans `Cargo.toml` ou via `--edition` avec `rustc`)

### Compiler avec une édition spécifique

```bash
# Édition par défaut (2015 si non spécifié)
rustc mon_fichier.rs

# Spécifier l'édition
rustc --edition 2021 mon_fichier.rs
rustc --edition 2024 mon_fichier.rs
```

### Différences principales entre éditions

**Édition 2018** :
- `async`/`await` deviennent des mots-clés
- Module system simplifié (pas besoin de `extern crate`)
- `dyn Trait` préféré à `Trait` seul (pour les trait objects)

**Édition 2021** :
- `dyn Trait` obligatoire
- Closures capturent les champs individuellement (pas la struct entière)
- Patterns "or" dans les macros

**Édition 2024** :
- `gen` réservé pour les générateurs
- Nouvelles règles de lifetime dans certains contextes

---

## Liste des mots réservés en Rust

Pour référence, voici les mots réservés principaux qu'on ne peut pas utiliser comme identifiants sans `r#` :

```
as      async   await   break   const   continue
crate   dyn     else    enum    extern  false
fn      for     if      impl    in      let
loop    match   mod     move    mut     pub
ref     return  self    Self    static  struct
super   trait   true    type    union   unsafe
use     where   while   yield
```

Mots réservés pour un usage futur :
```
abstract  become  box   do    final   macro
override  priv    try   typeof  unsized  virtual
```

---

## Résumé

| Concept | Description |
|---------|-------------|
| `r#keyword` | Utilise un mot réservé comme identifiant |
| Cas d'usage FFI | Appeler des fonctions C nommées avec des mots-clés Rust |
| Cas d'usage éditions | Code compatible entre anciennes et nouvelles éditions |
| `--edition 2021` | Spécifier l'édition Rust avec rustc |
| Éditions | 2015, 2018, 2021, 2024 - interopérables entre elles |
