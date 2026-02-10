# 21 - Tests

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/testing.html](https://doc.rust-lang.org/rust-by-example/testing.html)

Rust intègre un framework de test directement dans le langage. Les tests sont des fonctions annotées avec `#[test]` qui vérifient que le code fonctionne comme prévu.

---

## Compiler et exécuter les tests avec rustc

Avec `rustc` (sans Cargo), on compile les tests avec le flag `--test` :

```bash
# Compiler en mode test et exécuter
rustc --test exercice.rs && ./exercice

# Exécuter un test spécifique par nom
rustc --test exercice.rs && ./exercice test_addition

# Exécuter les tests ignorés aussi
rustc --test exercice.rs && ./exercice --include-ignored

# Afficher la sortie (println!) des tests qui passent
rustc --test exercice.rs && ./exercice --show-output
```

Avec Cargo, on utiliserait `cargo test`, mais ici nous travaillons directement avec `rustc`.

---

## Tests unitaires de base

### #[test]

L'attribut `#[test]` marque une fonction comme test. Elle sera exécutée automatiquement par le framework de test.

```rust
fn addition(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_addition() {
    assert_eq!(addition(2, 3), 5);
}

#[test]
fn test_addition_negative() {
    assert_eq!(addition(-1, 1), 0);
}
```

### Macros d'assertion

Rust fournit trois macros principales pour les assertions dans les tests :

```rust
#[test]
fn test_assertions() {
    // assert! : vérifie qu'une condition est vraie
    assert!(2 + 2 == 4);
    assert!(true);

    // assert_eq! : vérifie l'égalité (affiche les deux valeurs si échec)
    assert_eq!(4, 2 + 2);
    assert_eq!("bonjour", "bonjour");

    // assert_ne! : vérifie la non-égalité
    assert_ne!(3, 2 + 2);
    assert_ne!("bonjour", "au revoir");
}
```

### Messages personnalisés

On peut ajouter un message personnalisé aux assertions :

```rust
#[test]
fn test_avec_message() {
    let valeur = 42;
    assert!(valeur > 0, "La valeur devrait être positive, mais vaut {}", valeur);
    assert_eq!(valeur, 42, "Attendu 42, obtenu {}", valeur);
}
```

---

## #[should_panic]

L'attribut `#[should_panic]` vérifie qu'une fonction panique. Le test passe si un panic se produit, et échoue sinon.

```rust
fn diviser(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Division par zéro !");
    }
    a / b
}

#[test]
#[should_panic]
fn test_division_par_zero() {
    diviser(10, 0); // Doit paniquer
}

// On peut aussi vérifier le message du panic
#[test]
#[should_panic(expected = "Division par zéro")]
fn test_message_panic() {
    diviser(10, 0);
}
```

---

## #[ignore]

L'attribut `#[ignore]` permet de sauter un test par défaut. Utile pour les tests lents, les tests d'intégration coûteux, ou les tests en cours de développement.

```rust
#[test]
#[ignore]
fn test_lent() {
    // Ce test ne s'exécute pas par défaut
    // Lancer avec : ./exercice --include-ignored
    std::thread::sleep(std::time::Duration::from_secs(10));
    assert!(true);
}

#[test]
#[ignore = "En cours de développement"]
fn test_en_cours() {
    // Le message explique pourquoi le test est ignoré
    todo!("Implémenter plus tard");
}
```

---

## Module #[cfg(test)]

Par convention, les tests unitaires sont regroupés dans un module annoté `#[cfg(test)]`. Ce module n'est compilé qu'en mode test.

```rust
fn factorielle(n: u64) -> u64 {
    match n {
        0 | 1 => 1,
        _ => n * factorielle(n - 1),
    }
}

// Ce module n'est compilé qu'avec --test
#[cfg(test)]
mod tests {
    // Importe tout du module parent
    use super::*;

    #[test]
    fn test_factorielle_zero() {
        assert_eq!(factorielle(0), 1);
    }

    #[test]
    fn test_factorielle_cinq() {
        assert_eq!(factorielle(5), 120);
    }

    #[test]
    fn test_factorielle_dix() {
        assert_eq!(factorielle(10), 3_628_800);
    }
}
```

L'avantage de `#[cfg(test)]` : le code de test n'est pas inclus dans le binaire de production.

---

## Tests de documentation (Doc tests)

Les blocs de code dans les commentaires `///` sont automatiquement exécutés comme tests :

```rust
/// Calcule le carré d'un nombre.
///
/// # Exemples
///
/// ```
/// let resultat = carre(4);
/// assert_eq!(resultat, 16);
/// ```
fn carre(x: i32) -> i32 {
    x * x
}
```

**Note** : Les doc tests fonctionnent principalement avec Cargo (`cargo test --doc`). Avec `rustc --test`, seuls les tests annotés `#[test]` sont exécutés.

---

## Tests d'intégration (avec Cargo)

Avec Cargo, les tests d'intégration sont placés dans un répertoire `tests/` à la racine du projet :

```
mon_projet/
  src/
    lib.rs
  tests/
    test_integration.rs
```

```rust
// tests/test_integration.rs
// Utilise la bibliothèque comme un utilisateur externe
use mon_projet::ma_fonction;

#[test]
fn test_integration() {
    assert_eq!(ma_fonction(5), 25);
}
```

**Note** : Avec `rustc` directement, on ne peut pas facilement faire de tests d'intégration séparés. C'est un avantage de Cargo.

---

## Dev-dependencies (avec Cargo)

Dans `Cargo.toml`, on peut spécifier des dépendances uniquement pour les tests :

```toml
[dev-dependencies]
pretty_assertions = "1.4"
```

Ces dépendances ne sont pas incluses dans le binaire final. C'est une fonctionnalité spécifique à Cargo.

---

## Bonnes pratiques

1. **Un test = une assertion logique** : chaque test vérifie un comportement spécifique
2. **Nommer les tests clairement** : `test_addition_nombres_positifs` plutôt que `test1`
3. **Tester les cas limites** : zéro, valeurs négatives, chaînes vides, etc.
4. **Utiliser `#[should_panic]`** pour les erreurs attendues
5. **Grouper les tests** dans `#[cfg(test)] mod tests { ... }`
6. **Ne pas tester les détails d'implémentation** : tester le comportement, pas le comment

---

## Résumé

| Attribut | Usage |
|----------|-------|
| `#[test]` | Marque une fonction comme test |
| `#[should_panic]` | Le test passe si un panic se produit |
| `#[should_panic(expected = "...")]` | Vérifie aussi le message du panic |
| `#[ignore]` | Saute le test par défaut |
| `#[cfg(test)]` | Module compilé uniquement en mode test |
| `assert!(expr)` | Vérifie que l'expression est vraie |
| `assert_eq!(a, b)` | Vérifie que a == b |
| `assert_ne!(a, b)` | Vérifie que a != b |
