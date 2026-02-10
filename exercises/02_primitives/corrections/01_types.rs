// CORRIGE - Compile : rustc 01_types_corrige.rs && ./01_types_corrige

fn main() {
    let age: u8 = 25;
    let score: i32 = -42;
    let etoiles: u64 = 200_000_000_000;
    println!("age={}, score={}, etoiles={}", age, score, etoiles);
    println!("2025 : bin={:b}, oct={:o}, hex={:x}", 2025, 2025, 2025);
}
