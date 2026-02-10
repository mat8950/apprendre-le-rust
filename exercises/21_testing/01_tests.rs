// Tests : rustc --test 01_tests.rs && ./01_tests
// Sujet : écrire des tests unitaires

// TODO: Écris fn maximum(slice: &[i32]) -> Option<i32>
// Retourne None si le slice est vide, Some(max) sinon

// TODO: Écris fn est_palindrome(mot: &str) -> bool
// "kayak" -> true, "rust" -> false

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maximum_normal() {
        assert_eq!(maximum(&[3, 1, 4, 1, 5]), Some(5));
    }

    #[test]
    fn test_maximum_vide() {
        assert_eq!(maximum(&[]), None);
    }

    #[test]
    fn test_palindrome_vrai() {
        assert!(est_palindrome("kayak"));
    }

    #[test]
    fn test_palindrome_faux() {
        assert!(!est_palindrome("rust"));
    }
}

fn main() {
    println!("Lance les tests : rustc --test 01_tests.rs && ./01_tests");
}
