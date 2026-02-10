# 22 - Opérations Unsafe

> Rust by Example : [https://doc.rust-lang.org/rust-by-example/unsafe.html](https://doc.rust-lang.org/rust-by-example/unsafe.html)

Le mot-clé `unsafe` permet d'effectuer des opérations que le compilateur Rust ne peut pas vérifier comme sûres. C'est un mécanisme essentiel pour les cas où les garanties du compilateur sont trop restrictives, comme l'interopérabilité avec du code C ou les optimisations bas niveau.

---

## Pourquoi unsafe ?

Rust garantit la sécurité mémoire à la compilation, mais certaines opérations valides ne peuvent pas être prouvées sûres par le compilateur. `unsafe` permet de :

1. **Déréférencer des pointeurs bruts** (`*const T`, `*mut T`)
2. **Appeler des fonctions unsafe**
3. **Accéder à des variables statiques mutables**
4. **Implémenter un trait unsafe**
5. **Appeler des fonctions FFI** (Foreign Function Interface)

**Important** : `unsafe` ne désactive pas le borrow checker. Il déverrouille uniquement ces 5 opérations. Le reste du code Rust dans un bloc `unsafe` est toujours vérifié normalement.

---

## Pointeurs bruts (Raw Pointers)

Les pointeurs bruts (`*const T` et `*mut T`) sont similaires aux pointeurs C. Contrairement aux références Rust, ils :
- Peuvent être nuls
- N'ont aucune garantie de validité
- N'ont pas de durée de vie (lifetime)
- Peuvent pointer vers de la mémoire libérée

### Créer des pointeurs bruts (safe)

Créer un pointeur brut est **safe**. C'est le déréférencement qui est `unsafe` :

```rust
fn main() {
    let x = 42;

    // Créer des pointeurs bruts à partir de références (safe)
    let ptr_const: *const i32 = &x as *const i32;
    let ptr_mut: *mut i32 = &x as *const i32 as *mut i32;

    // Déréférencer est unsafe
    unsafe {
        println!("Valeur via ptr_const : {}", *ptr_const); // 42
    }

    // Pointeur vers une adresse arbitraire (dangereux !)
    let adresse = 0x012345usize;
    let _ptr_danger = adresse as *const i32;
    // Déréférencer ce pointeur causerait un crash (segfault)
}
```

### Swap avec pointeurs bruts

```rust
unsafe fn echanger_brut(a: *mut i32, b: *mut i32) {
    let temp = *a;
    *a = *b;
    *b = temp;
}

fn main() {
    let mut x = 10;
    let mut y = 20;

    unsafe {
        echanger_brut(&mut x as *mut i32, &mut y as *mut i32);
    }

    println!("x = {}, y = {}", x, y); // x = 20, y = 10
}
```

---

## Fonctions unsafe

Une fonction marquée `unsafe fn` indique que l'appelant doit respecter certains contrats que le compilateur ne peut pas vérifier.

```rust
/// Retourne l'élément à l'index donné sans vérification de bornes.
///
/// # Safety
/// L'appelant doit s'assurer que `index < slice.len()`.
unsafe fn element_sans_verification(slice: &[i32], index: usize) -> i32 {
    *slice.get_unchecked(index)
}

fn main() {
    let nombres = [10, 20, 30, 40, 50];

    // L'appel doit être dans un bloc unsafe
    unsafe {
        let val = element_sans_verification(&nombres, 2);
        println!("Élément : {}", val); // 30
    }

    // DANGER : ceci compilerait mais causerait un comportement indéfini !
    // unsafe {
    //     let val = element_sans_verification(&nombres, 100);
    // }
}
```

---

## Variables statiques mutables

Les variables globales mutables sont intrinsèquement dangereuses dans un contexte multi-thread (data races). Leur accès est donc `unsafe`.

```rust
static mut COMPTEUR: i32 = 0;

fn incrementer() {
    unsafe {
        COMPTEUR += 1;
    }
}

fn lire_compteur() -> i32 {
    unsafe { COMPTEUR }
}

fn main() {
    incrementer();
    incrementer();
    incrementer();

    println!("Compteur : {}", lire_compteur()); // 3
}
```

**Attention** : Les variables statiques mutables ne sont pas thread-safe. En multi-thread, utilisez `Mutex`, `AtomicI32`, ou d'autres primitives de synchronisation.

Les variables statiques **immutables** sont safe :

```rust
static SALUTATION: &str = "Bonjour !";

fn main() {
    println!("{}", SALUTATION); // Pas besoin de unsafe
}
```

---

## FFI (Foreign Function Interface)

Appeler des fonctions C est toujours `unsafe` car le compilateur Rust ne peut pas vérifier le code C.

```rust
// Déclarer des fonctions externes de la libc
extern "C" {
    fn abs(input: i32) -> i32;
    fn strlen(s: *const u8) -> usize;
}

fn main() {
    unsafe {
        // Appel de la fonction abs de la libc
        println!("|-42| = {}", abs(-42));  // 42
        println!("|100| = {}", abs(100));  // 100

        // strlen attend un pointeur vers une chaîne C (terminée par \0)
        let chaine_c = b"Bonjour\0";
        let longueur = strlen(chaine_c.as_ptr());
        println!("Longueur de 'Bonjour' : {}", longueur); // 7
    }
}
```

### Exposer une fonction Rust pour C

On peut aussi rendre des fonctions Rust appelables depuis C :

```rust
// Cette fonction peut être appelée depuis du code C
#[no_mangle]
pub extern "C" fn addition_rust(a: i32, b: i32) -> i32 {
    a + b
}
```

---

## Arithmétique de pointeurs

Comme en C, on peut faire de l'arithmétique sur les pointeurs bruts :

```rust
fn main() {
    let tableau = [10, 20, 30, 40, 50];
    let ptr = tableau.as_ptr(); // *const i32

    unsafe {
        // Avancer le pointeur
        for i in 0..5 {
            let val = *ptr.add(i);
            println!("tableau[{}] = {}", i, val);
        }

        // Accès direct avec offset
        let troisieme = *ptr.add(2);
        println!("\nTroisième élément : {}", troisieme); // 30
    }
}
```

---

## Quand utiliser unsafe ?

### Utilisations légitimes

- **FFI** : appeler du code C/C++ (bibliothèques système, etc.)
- **Optimisations critiques** : contourner les vérifications de bornes dans du code chaud
- **Abstractions bas niveau** : implémenter des structures de données (listes chaînées, arbres, etc.)
- **Inline assembly** : instructions CPU spécifiques

### Quand NE PAS utiliser unsafe

- **Pour contourner le borrow checker** : si le compilateur refuse votre code, c'est souvent qu'il y a un bug
- **Par paresse** : si une solution safe existe, utilisez-la
- **Sans documentation** : tout code unsafe doit avoir un commentaire `// Safety: ...` expliquant pourquoi c'est sûr

### Bonnes pratiques

```rust
// BIEN : encapsuler l'unsafe dans une interface safe
fn element_safe(slice: &[i32], index: usize) -> Option<i32> {
    if index < slice.len() {
        // Safety: on a vérifié que index < slice.len()
        Some(unsafe { *slice.get_unchecked(index) })
    } else {
        None
    }
}

// MAL : exposer l'unsafe à l'utilisateur
unsafe fn element_danger(slice: &[i32], index: usize) -> i32 {
    *slice.get_unchecked(index)
}
```

---

## Résumé

| Opération | Nécessite unsafe ? |
|-----------|-------------------|
| Créer un pointeur brut | Non |
| Déréférencer un pointeur brut | Oui |
| Appeler une fonction `unsafe fn` | Oui |
| Accéder à un `static mut` | Oui |
| Appeler une fonction FFI | Oui |
| Implémenter un trait `unsafe` | Oui |
| Utiliser des références normales | Non |
| Accéder à un `static` immutable | Non |
