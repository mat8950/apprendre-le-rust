// CORRIGÉ - Compile : rustc 03_match_corrige.rs && ./03_match_corrige

fn main() {
    let mois = 3;

    let saison = match mois {
        3..=5 => "Printemps",
        6..=8 => "Été",
        9..=11 => "Automne",
        12 | 1 | 2 => "Hiver",
        _ => "Invalide",
    };
    println!("Mois {} → {}", mois, saison);

    // Match sur tuple
    let point = (3, 0);
    let description = match point {
        (0, 0) => "origine",
        (_x, 0) => "axe X",
        (0, _y) => "axe Y",
        (_, _) => "autre point",
    };
    println!("Point {:?} → {}", point, description);
}
