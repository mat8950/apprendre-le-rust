// CORRIGÉ - Compile : rustc 01_cargo_corrige.rs && ./01_cargo_corrige
//           Tests  : rustc --test 01_cargo_corrige.rs && ./01_cargo_corrige

fn addition(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(addition(2, 3), 5);
    }

    #[test]
    fn test_addition_negatif() {
        assert_eq!(addition(-1, 1), 0);
    }
}

fn main() {
    println!("addition(2, 3) = {}", addition(2, 3));
    println!("addition(-1, 1) = {}", addition(-1, 1));
    println!("Lancez les tests : rustc --test 01_cargo_corrige.rs && ./01_cargo_corrige");
}
