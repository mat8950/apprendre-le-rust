# 24 - Meta

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/meta.html](https://doc.rust-lang.org/rust-by-example/meta.html)

Ce dernier chapitre couvre les aspects "meta" de Rust : la documentation du code, les tests de documentation et le Rust Playground.

---

## Documentation avec /// et //!

Rust dispose d'un système de documentation intégré qui génère automatiquement des pages HTML à partir des commentaires.

### Commentaires de documentation ///

`///` documente l'élément qui suit (fonction, struct, enum, trait, etc.) :

```rust
/// Calcule la factorielle d'un nombre.
///
/// # Arguments
///
/// * `n` - Le nombre dont on veut la factorielle (doit être >= 0)
///
/// # Returns
///
/// La factorielle de `n` sous forme de u64.
///
/// # Examples
///
/// ```
/// let resultat = factorielle(5);
/// assert_eq!(resultat, 120);
/// ```
///
/// # Panics
///
/// Cette fonction ne panique pas pour des valeurs raisonnables de n.
/// Pour n > 20, il y aura un dépassement d'entier (overflow).
fn factorielle(n: u64) -> u64 {
    match n {
        0 | 1 => 1,
        _ => n * factorielle(n - 1),
    }
}
```

### Commentaires de module //!

`//!` documente l'élément **englobant** (le module ou le crate dans lequel il se trouve) :

```rust
//! # Ma Bibliothèque de Mathématiques
//!
//! Cette bibliothèque fournit des fonctions mathématiques
//! courantes implémentées en Rust.
//!
//! ## Fonctionnalités
//!
//! - Calcul de factorielle
//! - Vérification de nombres premiers
//! - Opérations sur les vecteurs

/// Calcule le carré d'un nombre.
fn carre(x: i32) -> i32 {
    x * x
}
```

---

## Sections standard de documentation

Les conventions de documentation Rust utilisent des sections Markdown standardisées :

### # Examples

La section la plus importante. Les exemples de code dans `///` sont exécutés comme tests (avec Cargo).

```rust
/// Ajoute deux nombres ensemble.
///
/// # Examples
///
/// ```
/// let somme = additionner(2, 3);
/// assert_eq!(somme, 5);
/// ```
///
/// Fonctionne aussi avec des nombres négatifs :
///
/// ```
/// let somme = additionner(-1, 1);
/// assert_eq!(somme, 0);
/// ```
fn additionner(a: i32, b: i32) -> i32 {
    a + b
}
```

### # Panics

Documente les cas où la fonction peut paniquer :

```rust
/// Divise deux nombres.
///
/// # Panics
///
/// Panique si `b` vaut 0 :
///
/// ```should_panic
/// diviser(10, 0); // panic!
/// ```
fn diviser(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Division par zéro !");
    }
    a / b
}
```

### # Errors

Documente les cas d'erreur pour les fonctions retournant `Result` :

```rust
use std::num::ParseIntError;

/// Parse une chaîne en nombre entier.
///
/// # Errors
///
/// Retourne `ParseIntError` si la chaîne ne contient pas un nombre valide :
///
/// ```
/// let resultat = parser("abc");
/// assert!(resultat.is_err());
/// ```
fn parser(s: &str) -> Result<i32, ParseIntError> {
    s.parse::<i32>()
}
```

### # Safety

Pour les fonctions `unsafe`, documente les invariants que l'appelant doit respecter :

```rust
/// Accède à un élément du slice sans vérification de bornes.
///
/// # Safety
///
/// L'appelant doit garantir que `index < slice.len()`.
/// Un index hors bornes provoque un comportement indéfini.
unsafe fn acces_brut(slice: &[i32], index: usize) -> i32 {
    *slice.get_unchecked(index)
}
```

---

## Documentation de structs et enums

```rust
/// Représente un point dans un espace 2D.
///
/// # Examples
///
/// ```
/// let p = Point::nouveau(3.0, 4.0);
/// assert_eq!(p.distance_origine(), 5.0);
/// ```
struct Point {
    /// Coordonnée horizontale
    x: f64,
    /// Coordonnée verticale
    y: f64,
}

impl Point {
    /// Crée un nouveau point aux coordonnées spécifiées.
    ///
    /// # Arguments
    ///
    /// * `x` - La coordonnée horizontale
    /// * `y` - La coordonnée verticale
    fn nouveau(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    /// Calcule la distance entre ce point et l'origine (0, 0).
    ///
    /// Utilise le théorème de Pythagore : sqrt(x² + y²)
    fn distance_origine(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

/// Les différentes formes géométriques supportées.
enum Forme {
    /// Un cercle défini par son rayon
    Cercle(f64),
    /// Un rectangle défini par sa largeur et sa hauteur
    Rectangle(f64, f64),
    /// Un triangle défini par sa base et sa hauteur
    Triangle(f64, f64),
}
```

---

## Générer la documentation avec rustdoc

`rustdoc` est l'outil de génération de documentation de Rust :

```bash
# Générer la documentation pour un fichier
rustdoc mon_fichier.rs

# La documentation est générée dans ./doc/
# Ouvrir dans le navigateur
open doc/mon_fichier/index.html    # macOS
xdg-open doc/mon_fichier/index.html  # Linux

# Avec Cargo (plus courant)
# cargo doc --open
```

### Options de rustdoc

```bash
# Spécifier le répertoire de sortie
rustdoc --output ./ma_doc mon_fichier.rs

# Inclure les éléments privés
rustdoc --document-private-items mon_fichier.rs
```

---

## Doc tests

Les blocs de code dans les commentaires `///` sont automatiquement compilés et exécutés comme tests par `cargo test --doc` (ou `rustdoc --test`).

```rust
/// Vérifie si un nombre est pair.
///
/// # Examples
///
/// ```
/// assert!(est_pair(4));
/// assert!(!est_pair(3));
/// ```
fn est_pair(n: i32) -> bool {
    n % 2 == 0
}
```

Pour exécuter les doc tests avec rustdoc directement :

```bash
rustdoc --test mon_fichier.rs
```

### Cacher du code dans les doc tests

On peut cacher des lignes avec `#` pour garder l'exemple lisible :

```rust
/// # Examples
///
/// ```
/// # // Ces lignes sont cachées dans la doc mais exécutées
/// # fn main() {
/// let x = 42;
/// assert_eq!(x, 42);
/// # }
/// ```
```

### Marquer un exemple comme ne devant pas compiler

```rust
/// # Examples
///
/// Ceci ne compile pas (et c'est voulu) :
///
/// ```compile_fail
/// let x: i32 = "pas un nombre";
/// ```
```

---

## Rust Playground

Le **Rust Playground** ([play.rust-lang.org](https://play.rust-lang.org)) est un environnement en ligne pour :

- Tester rapidement du code Rust sans installation
- Partager des exemples de code via un lien
- Choisir l'édition Rust (2015, 2018, 2021, 2024)
- Compiler en mode debug ou release
- Voir le code assembleur généré (ASM), le MIR, ou le LLVM IR
- Utiliser Clippy (linter) et rustfmt (formateur)

### Fonctionnalités

| Fonctionnalité | Description |
|----------------|-------------|
| Run | Compile et exécute le code |
| Build | Compile sans exécuter |
| Test | Exécute les tests |
| ASM | Affiche le code assembleur |
| Clippy | Analyse statique (suggestions) |
| Format | Formate le code avec rustfmt |
| Share | Génère un lien partageable |

### Raccourci depuis la documentation

Dans la documentation générée par rustdoc, chaque exemple de code a un bouton "Run" qui ouvre le code dans le Playground.

---

## Attributs de documentation

Quelques attributs utiles pour la documentation :

```rust
// Masquer un élément de la documentation
#[doc(hidden)]
fn fonction_interne() {}

// Ajouter un alias pour la recherche dans la documentation
#[doc(alias = "somme")]
fn additionner(a: i32, b: i32) -> i32 { a + b }

// Lien vers un autre élément dans la documentation
/// Voir aussi [`additionner`] pour l'addition.
fn soustraire(a: i32, b: i32) -> i32 { a - b }
```

---

## Félicitations !

Si vous êtes arrivé jusqu'ici, vous avez parcouru l'ensemble de **Rust by Example** ! Vous maîtrisez maintenant :

1. **Les bases** : types primitifs, variables, expressions, flux de contrôle
2. **Les types personnalisés** : structs, enums, constantes
3. **Le système de types** : conversion, casting, inférence
4. **La propriété** : ownership, borrowing, lifetimes
5. **Les traits et génériques** : polymorphisme, contraintes de types
6. **La gestion d'erreurs** : Option, Result, panic
7. **Les macros** : déclaratives et procédurales
8. **La bibliothèque standard** : collections, I/O, threads, canaux
9. **Les tests** : unitaires, d'intégration, de documentation
10. **L'unsafe** : pointeurs bruts, FFI
11. **La documentation** : rustdoc, doc tests, sections standard

Le voyage ne fait que commencer ! Voici quelques ressources pour aller plus loin :

- [The Rust Programming Language](https://doc.rust-lang.org/book/) ("The Book")
- [Rust Reference](https://doc.rust-lang.org/reference/)
- [Rustlings](https://github.com/rust-lang/rustlings) (exercices interactifs)
- [Exercism Rust Track](https://exercism.org/tracks/rust)
- [Rust Design Patterns](https://rust-unofficial.github.io/patterns/)

---

## Résumé

| Élément | Syntaxe | Usage |
|---------|---------|-------|
| `///` | Doc d'un élément | Fonctions, structs, enums |
| `//!` | Doc du module/crate | En haut du fichier |
| `# Examples` | Section d'exemples | Code exécutable comme test |
| `# Panics` | Section panics | Documenter les panics possibles |
| `# Errors` | Section erreurs | Pour les fonctions -> Result |
| `# Safety` | Section sécurité | Pour les fonctions unsafe |
| `rustdoc` | Générateur de doc | Produit du HTML |
| Playground | play.rust-lang.org | Tester du code en ligne |
