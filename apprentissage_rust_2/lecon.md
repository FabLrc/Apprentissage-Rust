## 📚 Leçon 2 : Les Types de Données en Rust

### Concepts clés

Rust est un langage **fortement typé** et **statiquement typé**. Cela signifie que le compilateur doit connaître le type de chaque variable à la compilation. Rust peut souvent **inférer** le type, mais parfois tu dois l'annoter explicitement.

### Les types scalaires (primitifs)

#### 1. **Les entiers**

```/dev/null/example.rs#L1-10
fn main() {
    // Entiers signés (peuvent être négatifs)
    let x: i8 = -5;      // 8 bits  (-128 à 127)
    let y: i32 = 100;    // 32 bits (par défaut pour les entiers)
    let z: i64 = 1000;   // 64 bits
    
    // Entiers non signés (toujours positifs)
    let a: u8 = 255;     // 8 bits  (0 à 255)
    let b: u32 = 5000;   // 32 bits
}
```

**Astuce** : `i` = integer (signé), `u` = unsigned (non signé)

#### 2. **Les nombres à virgule flottante**

```/dev/null/example.rs#L1-5
fn main() {
    let x: f32 = 3.14;      // 32 bits (simple précision)
    let y: f64 = 2.71828;   // 64 bits (par défaut, double précision)
    let z = 1.5;            // f64 par inférence
}
```

#### 3. **Les booléens**

```/dev/null/example.rs#L1-5
fn main() {
    let t: bool = true;
    let f = false;  // Type inféré
    println!("t vaut {} et f vaut {}", t, f);
}
```

#### 4. **Les caractères**

```/dev/null/example.rs#L1-6
fn main() {
    let c: char = 'z';
    let emoji = '😊';  // Les char supportent Unicode !
    let heart = '❤';
    println!("Caractères : {}, {}, {}", c, emoji, heart);
}
```

**Important** : Utilise des **guillemets simples** `'` pour les `char`, et des **guillemets doubles** `"` pour les chaînes de caractères.

### Les types composés

#### 5. **Les tuples** (grouper plusieurs valeurs)

```/dev/null/example.rs#L1-11
fn main() {
    let tup: (i32, f64, char) = (500, 6.4, 'a');
    
    // Déstructuration
    let (x, y, z) = tup;
    println!("x = {}, y = {}, z = {}", x, y, z);
    
    // Accès par index
    let premier = tup.0;
    println!("Premier élément : {}", premier);
}
```

#### 6. **Les tableaux** (taille fixe, même type)

```/dev/null/example.rs#L1-9
fn main() {
    let arr: [i32; 5] = [1, 2, 3, 4, 5];  // [type; taille]
    let arr2 = [3; 5];  // [3, 3, 3, 3, 3] (valeur répétée)
    
    // Accès aux éléments
    let premier = arr[0];
    let deuxieme = arr[1];
    println!("Premier : {}, Deuxième : {}", premier, deuxieme);
}
```

### L'annotation de type explicite

```/dev/null/example.rs#L1-7
fn main() {
    // Sans annotation (inférence)
    let x = 5;           // i32 par défaut
    
    // Avec annotation
    let y: u8 = 5;       // Force le type u8
}
