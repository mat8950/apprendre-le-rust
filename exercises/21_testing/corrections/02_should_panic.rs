// CORRIGE - Compile : rustc --test 02_should_panic_corrige.rs && ./02_should_panic_corrige
// Sujet : #[should_panic] et #[ignore]

fn diviser(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division par zéro");
    }
    a / b
}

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
        assert_eq!(diviser(1000000, 1), 1000000);
    }
}

fn main() {
    println!("Lance les tests : rustc --test 02_should_panic_corrige.rs && ./02_should_panic_corrige");
}
