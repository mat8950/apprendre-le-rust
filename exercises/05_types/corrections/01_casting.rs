// CORRIGÉ - Compile : rustc 01_casting_corrige.rs && ./01_casting_corrige

fn main() {
    // Troncature : 3.99 → 3
    let decimal = 3.99_f64;
    let entier = decimal as i32;
    println!("{} en i32 → {} (troncature)", decimal, entier);

    // Overflow : 1000 mod 256 = 232
    let grand = 1000_u16;
    let petit = grand as u8;
    println!("{} en u8 → {} (overflow)", grand, petit);

    // Caractère → code ASCII
    let lettre = 'A';
    let code = lettre as u8;
    println!("'{}' en u8 → {} (ASCII)", lettre, code);
}
