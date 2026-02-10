// CORRIGE - Compile : rustc --test 01_tests_corrige.rs && ./01_tests_corrige
// Sujet : ecrire des tests unitaires

fn maximum(slice: &[i32]) -> Option<i32> {
    if slice.is_empty() {
        None
    } else {
        Some(*slice.iter().max().unwrap())
    }
}

fn est_palindrome(mot: &str) -> bool {
    let chars: Vec<char> = mot.chars().collect();
    let reversed: Vec<char> = chars.iter().rev().copied().collect();
    chars == reversed
}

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
    println!("Lance les tests : rustc --test 01_tests_corrige.rs && ./01_tests_corrige");
}
