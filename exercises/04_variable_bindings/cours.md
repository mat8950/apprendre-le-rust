# 04 - Variable Bindings (Liaisons de variables)

> Ref: [Rust by Example - Variable Bindings](https://doc.rust-lang.org/rust-by-example/variable_bindings.html)

## Immutabilite par defaut

En Rust, les variables sont **immutables par defaut**. C'est un choix de conception qui favorise la surete :

```rust
fn main() {
    let x = 5;
    // x = 10;  // ERREUR : cannot assign twice to immutable variable
    println!("x = {}", x);
}
```

Pour rendre une variable modifiable, on utilise le mot-cle `mut` :

```rust
fn main() {
    let mut compteur = 0;
    println!("Avant : {}", compteur);

    compteur += 1;
    println!("Apres : {}", compteur);

    let mut texte = String::from("Bonjour");
    texte.push_str(" le monde !");
    println!("{}", texte);
}
```

L'interet de l'immutabilite par defaut :
- Le compilateur peut optimiser plus agressivement
- Le code est plus facile a raisonner (pas de modification surprise)
- On voit immediatement quelles variables changent grace a `mut`

---

## Portee et blocs (`{}`)

Chaque paire d'accolades `{}` cree un nouveau **scope** (portee). Une variable n'existe que dans le scope ou elle est declaree :

```rust
fn main() {
    let exterieur = 42;

    {
        // Ce bloc cree un nouveau scope
        let interieur = 10;
        println!("Interieur : {}", interieur);  // OK
        println!("Exterieur : {}", exterieur);  // OK, accessible depuis un scope parent
    }

    // println!("{}", interieur);  // ERREUR : `interieur` n'existe plus ici
    println!("Exterieur : {}", exterieur);  // OK
}
```

Les variables sont **detruites** (drop) a la fin de leur scope. C'est un concept fondamental en Rust lie au systeme de propriete (ownership).

---

## Shadowing (masquage)

On peut re-declarer une variable avec le meme nom dans le meme scope. La nouvelle declaration **masque** (shadow) l'ancienne :

```rust
fn main() {
    let x = 5;
    println!("x = {}", x); // 5

    let x = x + 1;          // Nouvelle variable qui masque l'ancienne
    println!("x = {}", x); // 6

    let x = x * 2;
    println!("x = {}", x); // 12
}
```

### Changement de type avec le shadowing

Contrairement a `mut`, le shadowing permet de **changer le type** d'une variable :

```rust
fn main() {
    let donnee = "42";           // &str
    let donnee = donnee.len();   // usize (la longueur de la chaine)
    let donnee = donnee * 2;     // usize
    println!("Resultat : {}", donnee); // 4 (longueur "42" = 2, * 2 = 4)
}
```

Avec `mut`, on ne peut pas changer le type :

```rust
fn main() {
    let mut espaces = "   ";
    // espaces = espaces.len();  // ERREUR : types incompatibles
}
```

### Shadowing dans un bloc interieur

```rust
fn main() {
    let x = 10;

    {
        let x = x + 5;      // Shadow dans le bloc interieur
        println!("x interieur = {}", x); // 15
    }

    println!("x exterieur = {}", x); // 10 (pas modifie)
}
```

---

## Declarer puis initialiser

On peut declarer une variable sans l'initialiser immediatement. Le compilateur **interdit** de l'utiliser avant son initialisation :

```rust
fn main() {
    let resultat;  // Declaration sans initialisation

    // ... du code ...

    resultat = 42; // Initialisation plus tard

    println!("Resultat : {}", resultat); // OK
}
```

Le compilateur verifie **statiquement** que toutes les branches de code initialisent la variable avant usage :

```rust
fn main() {
    let message;
    let condition = true;

    if condition {
        message = "Condition vraie";
    } else {
        message = "Condition fausse";
    }

    // Le compilateur sait que `message` est initialise dans tous les cas
    println!("{}", message);
}
```

Mais ceci echoue :

```rust
fn main() {
    let message;
    let condition = true;

    if condition {
        message = "Condition vraie";
    }
    // ERREUR si on essaie d'utiliser message ici :
    // le compilateur ne peut pas garantir que le `if` a ete execute
    // println!("{}", message);
}
```

---

## Freezing (gel)

Quand une variable mutable est **masquee** (shadowed) par une declaration immutable, elle est "gelee" : on ne peut plus la modifier dans ce scope :

```rust
fn main() {
    let mut x = 10;
    x += 5;           // OK, x est mutable
    println!("x = {}", x); // 15

    {
        let x = x;    // Shadow immutable : x est "gele" dans ce bloc
        // x += 1;    // ERREUR : x n'est plus mutable ici
        println!("x gele = {}", x); // 15
    }

    x += 5;           // OK, on retrouve le x mutable du scope parent
    println!("x = {}", x); // 20
}
```

---

## Resume

| Concept | Description | Exemple |
|---|---|---|
| Immutable par defaut | Les variables ne peuvent pas etre modifiees | `let x = 5;` |
| `mut` | Rend une variable modifiable | `let mut x = 5; x += 1;` |
| Scope `{}` | Variable detruite a la fin du bloc | `{ let x = 5; }` |
| Shadowing | Re-declaration avec le meme nom | `let x = 5; let x = x + 1;` |
| Changement de type | Shadowing permet de changer le type | `let s = "42"; let s = s.len();` |
| Declare first | Declaration sans initialisation | `let x; x = 42;` |
| Freezing | Shadow immutable gele la variable | `let mut x = 5; { let x = x; }` |
