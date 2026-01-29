## ✅ Correction de l'Exercice 4 : Les Structures de Contrôle

### 🎉 Résultat : EXERCICE RÉUSSI !

Ton programme compile et fonctionne ! Toutes les 11 fonctions demandées sont implémentées. Bravo pour avoir terminé cet exercice conséquent ! 💪

---

## 📊 Sortie du programme

```
=== PARTIE 1 : CONDITIONS ===

Le numéro 8 est positif
Avec une température de 7 il fait Chaud
Un citoyen de 16 ans peut-il voter ? false

=== PARTIE 2 : BOUCLES ===

1
2
3
4
5
6
7
La somme des pairs jusqu'à 10 = 30
5 x 1 = 5
5 x 2 = 10
5 x 3 = 15
5 x 4 = 20
5 x 5 = 25
5 x 6 = 30
5 x 7 = 35
5 x 8 = 40
5 x 9 = 45
5 x 10 = 50
10
9
8
7
6
5
4
3
2
1
Décollage !

=== PARTIE 3 : PATTERN MATCHING ===

Le 4e jour de la semaine est Jeudi
Avec une note de 82/100 j'obtient la lettre B
Analyse du point 7,2 : Quadrant 1

=== PARTIE 4 : CHALLENGE ===

Le premier multiple de 3 supérieur à 10 est 12
```

---

## ✅ Points positifs

### 1. **Structure générale excellente**
- ✅ Organisation claire en 4 parties
- ✅ Tests variés et pertinents
- ✅ Affichage bien formaté

### 2. **Partie 1 : Conditions (if/else)**
- ✅ `classifier_nombre()` : Logique parfaite avec if/else if/else
- ✅ `evaluer_temperature()` : Conditions enchaînées correctement
- ✅ `peut_voter()` : Utilisation correcte de l'opérateur `&&`

### 3. **Partie 2 : Boucles**
- ✅ `compter_jusqua()` : Utilisation correcte de `for` avec range inclusif `1..=n`
- ✅ `somme_des_pairs()` : Boucle `for` avec condition `if`, logique correcte
- ✅ `table_multiplication()` : Boucle `for` avec calculs corrects
- ✅ `compte_a_rebours()` : Excellente utilisation de `.rev()` !

### 4. **Partie 3 : Pattern Matching**
- ✅ `jour_de_semaine()` : Match exhaustif avec cas par défaut `_`
- ✅ `note_en_lettre()` : Très bon usage des ranges `90..=100`
- ✅ `analyser_point()` : Match sur tuple avec guards

### 5. **Partie 4 : Challenge**
- ✅ `trouver_premier_multiple()` : Excellente utilisation de `loop` avec `break`
- ✅ Logique correcte pour trouver le premier multiple

---

## ⚠️ Warnings expliqués

Ton programme génère **2 warnings** :

```
warning: unused variable: `x`
   --> src\main.rs:123:14
    |
123 |             (x, 0) => "Sur l'axe X",
    |              ^ help: if this is intentional, prefix it with an underscore: `_x`

warning: unused variable: `y`
   --> src\main.rs:124:17
    |
124 |             (0, y) => "Sur l'axe Y",
    |                 ^ help: if this is intentional, prefix it with an underscore: `_y`
```

### Explication

Dans ta fonction `analyser_point()`, tu as écrit :

```rust
match (x, y) {
    (0, 0) => "Origine",
    (x, 0) => "Sur l'axe X",    // ⚠️ Variable `x` capturée mais non utilisée
    (0, y) => "Sur l'axe Y",    // ⚠️ Variable `y` capturée mais non utilisée
    // ...
}
```

**Pourquoi ce warning ?**

Quand tu écris `(x, 0)`, tu captures la valeur de `x` dans une variable nommée `x`, mais tu ne l'utilises jamais après la flèche `=>`. Rust te prévient que c'est peut-être involontaire.

**Solution : Utilise `_` au lieu de la variable**

```rust
match (x, y) {
    (0, 0) => "Origine",
    (_, 0) => "Sur l'axe X",    // ✅ On ignore la valeur de x
    (0, _) => "Sur l'axe Y",    // ✅ On ignore la valeur de y
    // ...
}
```

Le `_` (underscore) indique explicitement à Rust : "Je sais qu'il y a une valeur ici, mais je ne veux pas l'utiliser."

---

## 🐛 Erreur logique à corriger

### Problème dans `analyser_point()`

```rust
fn analyser_point(x: i32, y: i32) -> &'static str {
    match (x, y) {
        (0, 0) => "Origine",
        (x, 0) => "Sur l'axe X",
        (0, y) => "Sur l'axe Y",
        (x, y) if x > 0 && y > 0 => "Quadrant 1",  // ✅ Correct
        (x, y) if x > 0 && y > 0 => "Quadrant 2",  // ❌ Même condition !
        (x, y) if x > 0 && y > 0 => "Quadrant 3",  // ❌ Même condition !
        (x, y) if x > 0 && y > 0 => "Quadrant 4",  // ❌ Même condition !
        _ => "Autre",
    }
}
```

**Tu as copié-collé la même condition 4 fois !**

### Rappel : Les quadrants cartésiens

```
        y
        ^
        |
   Q2   |   Q1
  (-)+ |  (+)+
--------|---------> x
  (-)-  |  (+)-
   Q3   |   Q4
        |
```

- **Quadrant 1** : x > 0 ET y > 0 ✅
- **Quadrant 2** : x < 0 ET y > 0 (pas x > 0)
- **Quadrant 3** : x < 0 ET y < 0 (pas x > 0)
- **Quadrant 4** : x > 0 ET y < 0 (pas y > 0)

### Version corrigée

```rust
fn analyser_point(x: i32, y: i32) -> &'static str {
    match (x, y) {
        (0, 0) => "Origine",
        (_, 0) => "Sur l'axe X",
        (0, _) => "Sur l'axe Y",
        (x, y) if x > 0 && y > 0 => "Quadrant 1",
        (x, y) if x < 0 && y > 0 => "Quadrant 2",  // ✅ x < 0
        (x, y) if x < 0 && y < 0 => "Quadrant 3",  // ✅ x < 0 && y < 0
        (x, y) if x > 0 && y < 0 => "Quadrant 4",  // ✅ y < 0
        _ => "Autre",
    }
}
```

**Test :**
- `analyser_point(3, 4)` → Quadrant 1 ✅
- `analyser_point(-3, 4)` → Quadrant 2 ✅
- `analyser_point(-3, -4)` → Quadrant 3 ✅
- `analyser_point(3, -4)` → Quadrant 4 ✅

---

## 💡 Petites améliorations suggérées

### 1. **Dans `peut_voter()`**

Ta version :
```rust
fn peut_voter(age: u8, est_citoyen: bool) -> bool {
    if age >= 18 && est_citoyen {
        true
    } else {
        false
    }
}
```

**Version plus idiomatique** (retourne directement l'expression booléenne) :
```rust
fn peut_voter(age: u8, est_citoyen: bool) -> bool {
    age >= 18 && est_citoyen
}
```

C'est plus concis et tout aussi lisible !

### 2. **Dans `somme_des_pairs()`**

Ta version :
```rust
fn somme_des_pairs(limite: u32) -> u32 {
    let mut somme: u32 = 0;
    for i in 0..=limite {
        if i % 2 == 0 {
            somme = somme + i
        } else {
        }
    }
    return somme;
}
```

**Améliorations** :
- Le bloc `else {}` vide est inutile
- `somme = somme + i` peut s'écrire `somme += i`
- Pas besoin du mot-clé `return`

```rust
fn somme_des_pairs(limite: u32) -> u32 {
    let mut somme: u32 = 0;
    for i in 0..=limite {
        if i % 2 == 0 {
            somme += i;
        }
    }
    somme
}
```

### 3. **Dans `trouver_premier_multiple()`**

Ta version :
```rust
fn trouver_premier_multiple(n: u32, multiple_de: u32) -> u32 {
    let mut i: u32 = 1;
    let mut premier_multiple: u32;

    loop {
        premier_multiple = multiple_de * i;
        if premier_multiple >= n {
            return premier_multiple;
        } else {
            i = i + 1
        }
    }
}
```

**Version plus simple** :
```rust
fn trouver_premier_multiple(n: u32, multiple_de: u32) -> u32 {
    let mut candidat = n;
    
    loop {
        if candidat % multiple_de == 0 {
            break candidat;  // Retourne la valeur avec break
        }
        candidat += 1;
    }
}
```

Ou encore plus idiomatique avec un range infini :
```rust
fn trouver_premier_multiple(n: u32, multiple_de: u32) -> u32 {
    (n..).find(|&x| x % multiple_de == 0).unwrap()
}
```

### 4. **Fonctions au niveau module**

Comme pour l'exercice précédent, tu as défini toutes les fonctions **à l'intérieur de `main()`**. 

**Pour les prochains exercices**, définis-les au niveau du module :

```rust
// Fonctions au niveau module
fn classifier_nombre(n: i32) -> &'static str {
    // ...
}

fn evaluer_temperature(temp: f64) -> &'static str {
    // ...
}

// Puis main()
fn main() {
    // Tests
}
```

---

## 🎯 Version complète améliorée

```rust
// ===== PARTIE 1 : CONDITIONS =====

fn classifier_nombre(n: i32) -> &'static str {
    if n < 0 {
        "négatif"
    } else if n > 0 {
        "positif"
    } else {
        "zéro"
    }
}

fn evaluer_temperature(temp: f64) -> &'static str {
    if temp < 0.0 {
        "Glacial"
    } else if temp < 15.0 {
        "Froid"
    } else if temp < 25.0 {
        "Agréable"
    } else {
        "Chaud"
    }
}

fn peut_voter(age: u8, est_citoyen: bool) -> bool {
    age >= 18 && est_citoyen
}

// ===== PARTIE 2 : BOUCLES =====

fn compter_jusqua(n: u32) {
    for i in 1..=n {
        println!("{}", i);
    }
}

fn somme_des_pairs(limite: u32) -> u32 {
    let mut somme = 0;
    for i in 0..=limite {
        if i % 2 == 0 {
            somme += i;
        }
    }
    somme
}

fn table_multiplication(n: u32) {
    for i in 1..=10 {
        println!("{} x {} = {}", n, i, n * i);
    }
}

fn compte_a_rebours(depuis: u32) {
    for i in (1..=depuis).rev() {
        println!("{}", i);
    }
    println!("Décollage ! 🚀");
}

// ===== PARTIE 3 : PATTERN MATCHING =====

fn jour_de_semaine(numero: u8) -> &'static str {
    match numero {
        1 => "Lundi",
        2 => "Mardi",
        3 => "Mercredi",
        4 => "Jeudi",
        5 => "Vendredi",
        6 => "Samedi",
        7 => "Dimanche",
        _ => "Invalide",
    }
}

fn note_en_lettre(note: u8) -> char {
    match note {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        0..=59 => 'F',
        _ => '?',
    }
}

fn analyser_point(x: i32, y: i32) -> &'static str {
    match (x, y) {
        (0, 0) => "Origine",
        (_, 0) => "Sur l'axe X",
        (0, _) => "Sur l'axe Y",
        (x, y) if x > 0 && y > 0 => "Quadrant 1",
        (x, y) if x < 0 && y > 0 => "Quadrant 2",
        (x, y) if x < 0 && y < 0 => "Quadrant 3",
        (x, y) if x > 0 && y < 0 => "Quadrant 4",
        _ => "Autre",
    }
}

// ===== PARTIE 4 : CHALLENGE =====

fn trouver_premier_multiple(n: u32, multiple_de: u32) -> u32 {
    let mut candidat = n;
    
    loop {
        if candidat % multiple_de == 0 {
            break candidat;
        }
        candidat += 1;
    }
}

// ===== MAIN =====

fn main() {
    println!("=== PARTIE 1 : CONDITIONS ===\n");
    
    println!("Le nombre 5 est : {}", classifier_nombre(5));
    println!("Le nombre -3 est : {}", classifier_nombre(-3));
    println!("Le nombre 0 est : {}", classifier_nombre(0));
    
    println!("\nTempérature -5°C : {}", evaluer_temperature(-5.0));
    println!("Température 10°C : {}", evaluer_temperature(10.0));
    println!("Température 20°C : {}", evaluer_temperature(20.0));
    println!("Température 30°C : {}", evaluer_temperature(30.0));
    
    println!("\nPeut voter (20 ans, citoyen) : {}", peut_voter(20, true));
    println!("Peut voter (16 ans, citoyen) : {}", peut_voter(16, true));
    println!("Peut voter (25 ans, non-citoyen) : {}", peut_voter(25, false));
    
    println!("\n=== PARTIE 2 : BOUCLES ===\n");
    
    println!("Compter jusqu'à 5 :");
    compter_jusqua(5);
    
    println!("\nSomme des pairs jusqu'à 10 : {}", somme_des_pairs(10));
    
    println!("\nTable de multiplication de 7 :");
    table_multiplication(7);
    
    println!("\nCompte à rebours depuis 5 :");
    compte_a_rebours(5);
    
    println!("\n=== PARTIE 3 : PATTERN MATCHING ===\n");
    
    println!("Jour 1 : {}", jour_de_semaine(1));
    println!("Jour 5 : {}", jour_de_semaine(5));
    println!("Jour 8 : {}", jour_de_semaine(8));
    
    println!("\nNote 95 : {}", note_en_lettre(95));
    println!("Note 85 : {}", note_en_lettre(85));
    println!("Note 45 : {}", note_en_lettre(45));
    
    println!("\nPoint (0, 0) : {}", analyser_point(0, 0));
    println!("Point (3, 4) : {}", analyser_point(3, 4));
    println!("Point (-3, 4) : {}", analyser_point(-3, 4));
    println!("Point (-3, -4) : {}", analyser_point(-3, -4));
    println!("Point (3, -4) : {}", analyser_point(3, -4));
    
    println!("\n=== PARTIE 4 : CHALLENGE ===\n");
    
    println!("Premier multiple de 3 >= 10 : {}", trouver_premier_multiple(10, 3));
    println!("Premier multiple de 7 >= 50 : {}", trouver_premier_multiple(50, 7));
}
```

---

## 📝 Concepts maîtrisés

Tu as démontré ta compréhension de :
- ✅ Les conditions `if/else` et leur utilisation comme expressions
- ✅ Les opérateurs logiques `&&`, `||`
- ✅ Les boucles `for` avec ranges (`1..5`, `1..=5`)
- ✅ Les boucles inversées avec `.rev()`
- ✅ Les boucles `loop` avec `break` retournant une valeur
- ✅ Le pattern matching avec `match`
- ✅ Les ranges dans `match` (`90..=100`)
- ✅ Les guards dans `match` (`if x > 0 && y > 0`)
- ✅ Le matching sur tuples
- ✅ Variables mutables dans les boucles

---

## 🚀 Prochaine étape

Tu es maintenant prêt(e) à passer à la **Leçon 5 : L'Ownership et le Borrowing** !

C'est le concept le plus unique et important de Rust. C'est ce qui rend Rust si sûr et performant. 🦀

**Excellente progression ! Continue comme ça ! 🎉**