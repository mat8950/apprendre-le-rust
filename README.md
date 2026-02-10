# Apprendre le Rust - Rust by Example

Projet d'apprentissage du langage Rust basé sur [Rust by Example](https://doc.rust-lang.org/rust-by-example/).

## Installation

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Structure

Chaque chapitre est un dossier dans `exercises/` contenant :
- `cours.md` — Cours complet en Markdown avec exemples de code
- `01_xxx.rs`, `02_xxx.rs`, ... — Un exercice par fichier (cherche les `TODO`)

## Commandes

```bash
# Se placer dans un dossier d'exercice
cd exercises/01_hello_world

# Compiler et exécuter un exercice
rustc 01_println.rs && ./01_println

# Pour les tests (chapitre 21)
rustc --test 01_tests.rs && ./01_tests
```

## Progression

| # | Dossier | Chapitre | Exercices |
|---|---------|----------|-----------|
| 01 | `01_hello_world/` | [Hello World](https://doc.rust-lang.org/rust-by-example/hello.html) | `01_println` `02_formatage` `03_debug` `04_display` |
| 02 | `02_primitives/` | [Primitives](https://doc.rust-lang.org/rust-by-example/primitives.html) | `01_types` `02_tuples` `03_arrays` |
| 03 | `03_custom_types/` | [Custom Types](https://doc.rust-lang.org/rust-by-example/custom_types.html) | `01_structs` `02_enums` `03_constants` |
| 04 | `04_variable_bindings/` | [Variable Bindings](https://doc.rust-lang.org/rust-by-example/variable_bindings.html) | `01_mutabilite` `02_shadowing` `03_scope` |
| 05 | `05_types/` | [Types](https://doc.rust-lang.org/rust-by-example/types.html) | `01_casting` `02_inference` |
| 06 | `06_conversion/` | [Conversion](https://doc.rust-lang.org/rust-by-example/conversion.html) | `01_from_into` `02_tryfrom` `03_strings` |
| 07 | `07_expressions/` | [Expressions](https://doc.rust-lang.org/rust-by-example/expression.html) | `01_blocs` `02_if_expression` |
| 08 | `08_flow_control/` | [Flow of Control](https://doc.rust-lang.org/rust-by-example/flow_control.html) | `01_loop` `02_for` `03_match` `04_if_let` |
| 09 | `09_functions/` | [Functions](https://doc.rust-lang.org/rust-by-example/fn.html) | `01_fonctions` `02_methodes` `03_closures` |
| 10 | `10_modules/` | [Modules](https://doc.rust-lang.org/rust-by-example/mod.html) | `01_visibilite` `02_use` |
| 11 | `11_crates/` | [Crates](https://doc.rust-lang.org/rust-by-example/crates.html) | `01_crates` |
| 12 | `12_cargo/` | [Cargo](https://doc.rust-lang.org/rust-by-example/cargo.html) | `01_cargo` |
| 13 | `13_attributes/` | [Attributes](https://doc.rust-lang.org/rust-by-example/attribute.html) | `01_cfg` `02_derive` |
| 14 | `14_generics/` | [Generics](https://doc.rust-lang.org/rust-by-example/generics.html) | `01_fonctions` `02_bounds` `03_associated` |
| 15 | `15_scoping_rules/` | [Scoping Rules](https://doc.rust-lang.org/rust-by-example/scope.html) | `01_ownership` `02_borrowing` `03_lifetimes` |
| 16 | `16_traits/` | [Traits](https://doc.rust-lang.org/rust-by-example/trait.html) | `01_traits` `02_operateurs` `03_iterators` |
| 17 | `17_macros/` | [macro_rules!](https://doc.rust-lang.org/rust-by-example/macros.html) | `01_macro_rules` `02_repetition` |
| 18 | `18_error_handling/` | [Error Handling](https://doc.rust-lang.org/rust-by-example/error.html) | `01_option` `02_result` `03_propagation` |
| 19 | `19_std_library/` | [Std Library Types](https://doc.rust-lang.org/rust-by-example/std.html) | `01_vec_string` `02_hashmap` `03_rc` |
| 20 | `20_std_misc/` | [Std Misc](https://doc.rust-lang.org/rust-by-example/std_misc.html) | `01_threads` `02_channels` `03_fichiers` |
| 21 | `21_testing/` | [Testing](https://doc.rust-lang.org/rust-by-example/testing.html) | `01_tests` `02_should_panic` |
| 22 | `22_unsafe/` | [Unsafe Operations](https://doc.rust-lang.org/rust-by-example/unsafe.html) | `01_raw_pointers` `02_ffi` |
| 23 | `23_compatibility/` | [Compatibility](https://doc.rust-lang.org/rust-by-example/compatibility.html) | `01_raw_identifiers` |
| 24 | `24_meta/` | [Meta](https://doc.rust-lang.org/rust-by-example/meta.html) | `01_documentation` |
