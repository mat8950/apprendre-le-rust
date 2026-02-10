// Tests : rustc --test 02_should_panic.rs && ./02_should_panic
// Sujet : #[should_panic] et #[ignore]

// TODO: Écris fn diviser(a: i32, b: i32) -> i32
// qui panic! si b == 0

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_division_ok() {
        assert_eq!(diviser(10, 2), 5);
    }

    #[test]
    #[should_panic(expected = "division par zéro")]
    fn test_division_par_zero() {
        diviser(10, 0);
    }

    #[test]
    #[ignore]
    fn test_lent() {
        // Ce test est ignoré par défaut, lancé avec --include-ignored
        assert_eq!(diviser(1000000, 1), 1000000);
    }
}

fn main() {
    println!("Lance les tests : rustc --test 02_should_panic.rs && ./02_should_panic");
}
