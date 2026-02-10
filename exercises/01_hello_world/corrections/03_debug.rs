// CORRIGE - Compile : rustc 03_debug_corrige.rs && ./03_debug_corrige

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    let p = Point { x: 3.0, y: -1.5 };
    println!("{:?}", p);
    println!("{:#?}", p);
}
