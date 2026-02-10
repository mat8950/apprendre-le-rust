// CORRIGE - Compile : rustc 01_raw_pointers_corrige.rs && ./01_raw_pointers_corrige
// Sujet : pointeurs bruts et unsafe

fn main() {
    let mut a = 5;
    let mut b = 10;

    println!("Avant swap : a = {}, b = {}", a, b);

    let pa = &mut a as *mut i32;
    let pb = &mut b as *mut i32;
    unsafe {
        std::ptr::swap(pa, pb);
    }

    println!("Apres swap : a = {}, b = {}", a, b);
}
