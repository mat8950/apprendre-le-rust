// CORRIGE - Compile : rustc 02_ffi_corrige.rs && ./02_ffi_corrige
// Sujet : FFI (Foreign Function Interface)

extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    unsafe {
        println!("abs(-42) = {}", abs(-42));
    }
    println!("Appel FFI vers la fonction C abs() reussi !");
}
