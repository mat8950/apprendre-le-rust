// CORRIGÉ - Compile : rustc 01_fonctions_corrige.rs && ./01_fonctions_corrige

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn fizzbuzz(n: i32) -> String {
    if n % 15 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for i in 1..=20 {
        println!("{}: {} (pair: {})", i, fizzbuzz(i), is_even(i));
    }
}
