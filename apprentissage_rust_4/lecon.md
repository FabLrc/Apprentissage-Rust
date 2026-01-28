## 📚 Leçon 4 : Les Structures de Contrôle en Rust

### Concepts clés

Les structures de contrôle permettent de diriger le flux d'exécution de ton programme. En Rust, elles ont des particularités intéressantes : beaucoup sont des **expressions** qui retournent des valeurs.

---

## 1. Les Conditions : `if` / `else`

### Syntaxe de base

```rust
fn main() {
    let nombre = 5;
    
    if nombre > 0 {
        println!("Le nombre est positif");
    } else if nombre < 0 {
        println!("Le nombre est négatif");
    } else {
        println!("Le nombre est zéro");
    }
}
```

**Important** : Pas besoin de parenthèses autour de la condition (contrairement à C/Java) !

### `if` est une expression

En Rust, `if` peut retourner une valeur :

```rust
fn main() {
    let nombre = 5;
    
    // if comme expression
    let message = if nombre > 0 {
        "positif"
    } else {
        "négatif ou zéro"
    };
    
    println!("Le nombre est {}", message);
}
```

**Attention** : Les deux branches doivent retourner le même type !

```rust
// ❌ Erreur : types différents
let x = if true { 5 } else { "texte" };

// ✅ Correct : même type
let x = if true { 5 } else { 10 };
```

### Conditions multiples

```rust
fn main() {
    let age = 25;
    let est_etudiant = true;
    
    if age >= 18 && est_etudiant {
        println!("Adulte étudiant");
    } else if age >= 18 {
        println!("Adulte non-étudiant");
    } else {
        println!("Mineur");
    }
}
```

**Opérateurs logiques** :
- `&&` : ET logique
- `||` : OU logique
- `!` : NON logique

---

## 2. Les Boucles

Rust propose trois types de boucles : `loop`, `while`, et `for`.

### `loop` - Boucle infinie

```rust
fn main() {
    let mut compteur = 0;
    
    loop {
        compteur += 1;
        println!("Compteur : {}", compteur);
        
        if compteur == 5 {
            break;  // Sort de la boucle
        }
    }
}
```

**`break`** : Sort de la boucle  
**`continue`** : Passe à l'itération suivante

### `loop` peut retourner une valeur

```rust
fn main() {
    let mut compteur = 0;
    
    let resultat = loop {
        compteur += 1;
        
        if compteur == 10 {
            break compteur * 2;  // Retourne une valeur
        }
    };
    
    println!("Résultat : {}", resultat);  // Affiche 20
}
```

### `while` - Boucle conditionnelle

```rust
fn main() {
    let mut nombre = 5;
    
    while nombre > 0 {
        println!("{}", nombre);
        nombre -= 1;
    }
    
    println!("Décollage ! 🚀");
}
```

### `for` - Itération sur une plage ou collection

```rust
fn main() {
    // Itérer sur une plage (range)
    for i in 1..6 {  // 1 à 5 (6 exclu)
        println!("i = {}", i);
    }
    
    // Itérer sur une plage inclusive
    for i in 1..=5 {  // 1 à 5 (5 inclus)
        println!("i = {}", i);
    }
    
    // Itérer sur un tableau
    let nombres = [10, 20, 30, 40, 50];
    for nombre in nombres {
        println!("Nombre : {}", nombre);
    }
}
```

**Ranges** :
- `1..5` : De 1 à 4 (5 exclu)
- `1..=5` : De 1 à 5 (5 inclus)

### `for` inversé

```rust
fn main() {
    // Compte à rebours
    for i in (1..=5).rev() {
        println!("{}", i);
    }
    println!("Décollage ! 🚀");
}
```

---

## 3. Labels de boucles

Tu peux nommer des boucles pour contrôler les `break` et `continue` dans des boucles imbriquées :

```rust
fn main() {
    'externe: loop {
        println!("Boucle externe");
        
        loop {
            println!("Boucle interne");
            break 'externe;  // Sort de la boucle externe
        }
    }
    
    println!("Fin");
}
```

---

## 4. `match` - Pattern Matching

`match` est comme un `switch` super puissant. Il doit couvrir tous les cas possibles.

### Syntaxe de base

```rust
fn main() {
    let nombre = 3;
    
    match nombre {
        1 => println!("Un"),
        2 => println!("Deux"),
        3 => println!("Trois"),
        _ => println!("Autre chose"),  // _ = cas par défaut
    }
}
```

### `match` est une expression

```rust
fn main() {
    let nombre = 2;
    
    let texte = match nombre {
        1 => "un",
        2 => "deux",
        3 => "trois",
        _ => "autre",
    };
    
    println!("Le nombre en lettres : {}", texte);
}
```

### Matcher plusieurs valeurs

```rust
fn main() {
    let nombre = 5;
    
    match nombre {
        1 | 2 => println!("Un ou deux"),
        3..=5 => println!("Trois à cinq"),
        _ => println!("Autre"),
    }
}
```

### Matcher avec conditions (guards)

```rust
fn main() {
    let nombre = 7;
    
    match nombre {
        n if n < 0 => println!("Négatif"),
        n if n % 2 == 0 => println!("Pair positif"),
        _ => println!("Impair positif"),
    }
}
```

### Matcher des tuples

```rust
fn main() {
    let point = (0, 5);
    
    match point {
        (0, 0) => println!("Origine"),
        (0, y) => println!("Sur l'axe Y à {}", y),
        (x, 0) => println!("Sur l'axe X à {}", x),
        (x, y) => println!("Point ({}, {})", x, y),
    }
}
```

---

## 5. Exemples récapitulatifs

### Exemple 1 : Fonction avec conditions

```rust
fn evaluer_note(note: u8) -> &'static str {
    if note >= 90 {
        "Excellent"
    } else if note >= 70 {
        "Bien"
    } else if note >= 50 {
        "Passable"
    } else {
        "Insuffisant"
    }
}

fn main() {
    println!("Note de 85 : {}", evaluer_note(85));
}
```

### Exemple 2 : Boucle pour calculer une somme

```rust
fn main() {
    let mut somme = 0;
    
    for i in 1..=10 {
        somme += i;
    }
    
    println!("Somme de 1 à 10 : {}", somme);
}
```

### Exemple 3 : Match pour classifier

```rust
fn classifier_age(age: u8) -> &'static str {
    match age {
        0..=12 => "Enfant",
        13..=17 => "Adolescent",
        18..=64 => "Adulte",
        _ => "Senior",
    }
}

fn main() {
    println!("25 ans : {}", classifier_age(25));
    println!("70 ans : {}", classifier_age(70));
}
```

---

## 📝 Points clés à retenir

1. ✅ `if` est une expression qui peut retourner une valeur
2. ✅ Pas de parenthèses autour des conditions
3. ✅ `loop` pour boucles infinies, `while` pour conditions, `for` pour itérations
4. ✅ `break` peut retourner une valeur depuis `loop`
5. ✅ `match` doit couvrir tous les cas (exhaustivité)
6. ✅ Utilise `_` comme cas par défaut dans `match`
7. ✅ Les ranges : `1..5` (exclu) vs `1..=5` (inclus)
8. ✅ `match` est plus puissant que `if/else` pour les patterns complexes

---

## 🎯 Quand utiliser quoi ?

| Structure | Utilisation |
|-----------|-------------|
| `if/else` | Conditions simples ou multiples |
| `match` | Pattern matching, conditions complexes, exhaustivité requise |
| `loop` | Boucle infinie avec `break` conditionnel |
| `while` | Boucle tant qu'une condition est vraie |
| `for` | Itération sur une plage ou collection |