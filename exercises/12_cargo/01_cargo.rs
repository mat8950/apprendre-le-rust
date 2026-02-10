// Compile : rustc --test 01_cargo.rs && ./01_cargo (pour les tests)
//     ou : rustc 01_cargo.rs && ./01_cargo (pour main)
// Sujet : tests unitaires (ce que cargo test fait)

// TODO: Écris une fonction addition(a: i32, b: i32) -> i32
// Puis écris un module de tests :
// #[cfg(test)]
// mod tests {
//     use super::*;
//     #[test]
//     fn test_addition() { assert_eq!(addition(2, 3), 5); }
//     #[test]
//     fn test_addition_negatif() { assert_eq!(addition(-1, 1), 0); }
// }

fn main() {
    println!("Compile les tests : rustc --test 01_cargo.rs && ./01_cargo");
    todo!("Écris addition() et ses tests");
}
