// Compile : rustc 02_ffi.rs && ./02_ffi
// Sujet : FFI (Foreign Function Interface)

extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    // TODO: Appelle abs(-42) dans un bloc unsafe et affiche le résultat
    // unsafe { println!("abs(-42) = {}", abs(-42)); }
    todo!("Appelle une fonction C via FFI");
}
