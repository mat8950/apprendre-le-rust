// Compile : rustc 01_raw_pointers.rs && ./01_raw_pointers
// Sujet : pointeurs bruts et unsafe

fn main() {
    let mut a = 5;
    let mut b = 10;

    // TODO: Utilise des raw pointers pour échanger les valeurs de a et b
    // let pa = &mut a as *mut i32;
    // let pb = &mut b as *mut i32;
    // unsafe { std::ptr::swap(pa, pb); }
    // Affiche a et b après le swap
    todo!("Swap avec raw pointers");
}
