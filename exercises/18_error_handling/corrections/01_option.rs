// CORRIGE - Compile : rustc 01_option_corrige.rs && ./01_option_corrige
// Sujet : Option<T> et ses combinateurs

fn trouver_pair(nombres: &[i32]) -> Option<i32> {
    nombres.iter().find(|&&x| x % 2 == 0).copied()
}

fn main() {
    let avec_pair = [1, 3, 5, 4, 7];
    let sans_pair = [1, 3, 5];

    let resultat1 = trouver_pair(&avec_pair);
    let resultat2 = trouver_pair(&sans_pair);

    println!("Premier pair dans {:?} : {:?}", avec_pair, resultat1);
    println!("Premier pair dans {:?} : {:?}", sans_pair, resultat2);

    // unwrap_or : valeur par defaut si None
    println!("Avec unwrap_or(0) : {}", resultat2.unwrap_or(0));

    // map : transforme la valeur si Some
    let double = resultat1.map(|x| x * 2);
    println!("Double du pair trouve : {:?}", double);
}
