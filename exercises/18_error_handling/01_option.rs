// Compile : rustc 01_option.rs && ./01_option
// Sujet : Option<T> et ses combinateurs

fn main() {
    // TODO: Écris fn trouver_pair(nombres: &[i32]) -> Option<i32>
    // qui retourne le premier nombre pair du slice
    // Utilise .iter().find(|&&x| x % 2 == 0).copied()
    // Teste avec [1, 3, 5, 4, 7] -> Some(4)
    // Teste avec [1, 3, 5] -> None
    // Utilise unwrap_or(0) et map(|x| x * 2)
    todo!("Option avec find, map, unwrap_or");
}
