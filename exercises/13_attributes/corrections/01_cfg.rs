// CORRIGÉ - Compile : rustc 01_cfg_corrige.rs && ./01_cfg_corrige

fn main() {
    let os = if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else {
        "OS inconnu"
    };
    println!("Système d'exploitation : {}", os);

    let arch = if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64 (ARM 64 bits)"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else {
        "architecture inconnue"
    };
    println!("Architecture : {}", arch);
}
