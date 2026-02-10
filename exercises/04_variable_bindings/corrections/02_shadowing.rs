// CORRIGE - Compile : rustc 02_shadowing_corrige.rs && ./02_shadowing_corrige

fn main() {
    let x = "hello";
    println!("x (str) = {}", x);

    let x = x.len();
    println!("x (len) = {}", x);

    let x = x * 2;
    println!("x (double) = {}", x);
}
