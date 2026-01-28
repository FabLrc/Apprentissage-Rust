## 📚 Leçon 1 : Les Variables et la Mutabilité en Rust

### Concepts clés

En Rust, les variables sont **immuables par défaut**. C'est une particularité importante qui distingue Rust des autres langages. Cela signifie qu'une fois qu'une valeur est assignée à une variable, tu ne peux plus la modifier, sauf si tu la déclares explicitement comme **mutable** avec le mot-clé `mut`.

### Syntaxe de base

```/dev/null/example.rs#L1-10
fn main() {
    // Variable immuable (par défaut)
    let x = 5;
    println!("La valeur de x est : {}", x);
    
    // Variable mutable
    let mut y = 10;
    println!("La valeur initiale de y est : {}", y);
    y = 15; // On peut modifier y car elle est mutable
    println!("La nouvelle valeur de y est : {}", y);
}
```

### Points importants

1. **`let`** : Déclare une variable
2. **`mut`** : Rend une variable modifiable
3. **`println!`** : Macro pour afficher du texte (notez le `!`)
4. **`{}`** : Placeholder pour insérer des valeurs dans le texte

### Le Shadowing

Rust permet aussi le "shadowing" : tu peux redéclarer une variable avec le même nom :

```/dev/null/example.rs#L1-8
fn main() {
    let x = 5;
    let x = x + 1;  // Nouvelle variable qui "masque" l'ancienne
    let x = x * 2;  // Encore une nouvelle variable
    
    println!("La valeur de x est : {}", x); // Affiche 12
}
