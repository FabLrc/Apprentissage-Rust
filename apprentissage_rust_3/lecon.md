## 📚 Leçon 3 : Les Fonctions en Rust

### Concepts clés

Les fonctions sont des blocs de code réutilisables. En Rust, elles sont définies avec le mot-clé `fn`. La fonction principale de tout programme Rust est `main()`.

### Syntaxe de base

```rust
fn nom_de_fonction() {
    // Code ici
}
```

**Convention** : Les noms de fonctions utilisent la notation `snake_case` (minuscules avec des underscores).

### Fonctions avec paramètres

```rust
fn saluer(nom: &str) {
    println!("Bonjour, {} !", nom);
}

fn additionner(a: i32, b: i32) {
    let somme = a + b;
    println!("La somme est : {}", somme);
}

fn main() {
    saluer("Alice");
    additionner(5, 3);
}
```

**Important** : Tu **dois** annoter le type de chaque paramètre.

### Fonctions avec valeur de retour

En Rust, il y a deux façons de retourner une valeur :

#### 1. Avec le mot-clé `return`

```rust
fn multiplier(a: i32, b: i32) -> i32 {
    return a * b;
}
```

#### 2. Expression sans point-virgule (idiomatique en Rust)

```rust
fn multiplier(a: i32, b: i32) -> i32 {
    a * b  // Pas de point-virgule = valeur retournée
}
```

**Astuce** : La deuxième méthode est préférée par la communauté Rust. Une expression sans `;` à la fin d'une fonction est automatiquement retournée.

### Différence entre expression et instruction

```rust
fn exemple() -> i32 {
    let x = 5;        // Instruction (avec ;)
    let y = {         // Bloc d'expression
        let z = 3;
        z + 2         // Expression retournée (sans ;)
    };
    
    x + y             // Expression retournée par la fonction
}
```

### Fonctions sans valeur de retour

Si une fonction ne retourne rien, elle retourne implicitement le type `()` (tuple vide, appelé "unit").

```rust
fn afficher_message() {
    println!("Ceci ne retourne rien");
}

// Équivalent à :
fn afficher_message() -> () {
    println!("Ceci ne retourne rien");
}
```

### Fonctions avec plusieurs valeurs de retour

Utilise un tuple pour retourner plusieurs valeurs :

```rust
fn diviser(dividende: i32, diviseur: i32) -> (i32, i32) {
    let quotient = dividende / diviseur;
    let reste = dividende % diviseur;
    (quotient, reste)  // Retourne un tuple
}

fn main() {
    let (q, r) = diviser(10, 3);
    println!("10 ÷ 3 = {} reste {}", q, r);
}
```

### Ordre de déclaration

En Rust, l'ordre de déclaration des fonctions n'a **pas d'importance**. Tu peux appeler une fonction avant ou après sa définition :

```rust
fn main() {
    fonction_appelee();  // OK, même si définie après
}

fn fonction_appelee() {
    println!("Je suis définie après main !");
}
```

### Fonctions imbriquées

Tu peux définir des fonctions à l'intérieur d'autres fonctions :

```rust
fn fonction_externe() {
    fn fonction_interne() {
        println!("Je suis interne !");
    }
    
    fonction_interne();
}
```

**Note** : La fonction interne n'est accessible que depuis la fonction externe.

### Exemples récapitulatifs

```rust
// Fonction simple
fn dire_bonjour() {
    println!("Bonjour !");
}

// Avec paramètres
fn calculer_aire(longueur: f64, largeur: f64) -> f64 {
    longueur * largeur
}

// Avec logique conditionnelle
fn est_majeur(age: u8) -> bool {
    age >= 18
}

// Avec plusieurs retours
fn analyser_nombre(n: i32) -> (&'static str, bool) {
    let parite = if n % 2 == 0 { "pair" } else { "impair" };
    let positif = n > 0;
    (parite, positif)
}

fn main() {
    dire_bonjour();
    
    let aire = calculer_aire(5.0, 3.0);
    println!("Aire : {}", aire);
    
    let majeur = est_majeur(25);
    println!("Majeur : {}", majeur);
    
    let (parite, positif) = analyser_nombre(-7);
    println!("Le nombre est {} et positif : {}", parite, positif);
}
```

### Points clés à retenir

1. ✅ Utilise `fn` pour déclarer une fonction
2. ✅ Annote toujours le type des paramètres
3. ✅ Utilise `->` pour spécifier le type de retour
4. ✅ Une expression sans `;` est retournée automatiquement
5. ✅ L'ordre de déclaration n'a pas d'importance
6. ✅ Utilise `snake_case` pour les noms de fonctions