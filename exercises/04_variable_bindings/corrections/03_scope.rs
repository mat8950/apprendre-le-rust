// CORRIGE - Compile : rustc 03_scope_corrige.rs && ./03_scope_corrige

fn main() {
    let mut x = 5;
    {
        let x = x * 2;
        println!("Dans le bloc : x = {}", x);
    }
    x += 1;
    println!("Apres le bloc : x = {}", x);
}
