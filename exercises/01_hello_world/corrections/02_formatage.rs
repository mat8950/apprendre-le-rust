// CORRIGE - Compile : rustc 02_formatage_corrige.rs && ./02_formatage_corrige

fn main() {
    println!("bin={:b}, oct={:o}, hex={:x}", 255, 255, 255);
    println!("[{:>10.2}]", 9.5);
    println!("{:05}", 42);
}
