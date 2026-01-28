## 🎯 Exercice 4 : Structures de Contrôle

**Objectif** : Créer un programme qui utilise toutes les structures de contrôle vues dans la leçon.

---

## Programme à réaliser : Calculatrice et Analyseur de Nombres

Tu vas créer plusieurs fonctions qui utilisent différentes structures de contrôle.

---

### Partie 1 : Fonctions avec `if/else`

#### 1. `classifier_nombre(n: i32) -> &'static str`

Retourne une classification du nombre :
- Si `n > 0` : retourner `"positif"`
- Si `n < 0` : retourner `"négatif"`
- Si `n == 0` : retourner `"zéro"`

#### 2. `evaluer_temperature(temp: f64) -> &'static str`

Retourne une description selon la température :
- `temp < 0.0` : `"Glacial"`
- `0.0 <= temp < 15.0` : `"Froid"`
- `15.0 <= temp < 25.0` : `"Agréable"`
- `temp >= 25.0` : `"Chaud"`

#### 3. `peut_voter(age: u8, est_citoyen: bool) -> bool`

Retourne `true` si la personne peut voter (âge >= 18 ET citoyen), sinon `false`.

---

### Partie 2 : Fonctions avec boucles

#### 4. `compter_jusqua(n: u32)`

Affiche tous les nombres de 1 à `n` (inclus) en utilisant une boucle `for`.

Exemple : `compter_jusqua(5)` affiche :
```
1
2
3
4
5
```

#### 5. `somme_des_pairs(limite: u32) -> u32`

Calcule et retourne la somme de tous les nombres pairs de 0 à `limite` (inclus).
Utilise une boucle `for` avec une condition `if`.

Exemple : `somme_des_pairs(10)` retourne `30` (0+2+4+6+8+10)

#### 6. `table_multiplication(n: u32)`

Affiche la table de multiplication de `n` de 1 à 10.
Utilise une boucle `for`.

Exemple : `table_multiplication(5)` affiche :
```
5 x 1 = 5
5 x 2 = 10
5 x 3 = 15
...
5 x 10 = 50
```

#### 7. `compte_a_rebours(depuis: u32)`

Affiche un compte à rebours depuis `depuis` jusqu'à 1, puis affiche "Décollage ! 🚀".
Utilise une boucle `for` avec `.rev()`.

Exemple : `compte_a_rebours(5)` affiche :
```
5
4
3
2
1
Décollage ! 🚀
```

---

### Partie 3 : Fonctions avec `match`

#### 8. `jour_de_semaine(numero: u8) -> &'static str`

Retourne le nom du jour selon le numéro (1 = Lundi, 7 = Dimanche).
Si le numéro n'est pas entre 1 et 7, retourne `"Invalide"`.
Utilise `match`.

#### 9. `note_en_lettre(note: u8) -> char`

Convertit une note sur 100 en lettre :
- `90..=100` : `'A'`
- `80..=89` : `'B'`
- `70..=79` : `'C'`
- `60..=69` : `'D'`
- `0..=59` : `'F'`
- Autres : `'?'`

Utilise `match` avec des ranges.

#### 10. `analyser_point(x: i32, y: i32) -> &'static str`

Analyse un point (x, y) et retourne :
- Si `(0, 0)` : `"Origine"`
- Si `y == 0` : `"Sur l'axe X"`
- Si `x == 0` : `"Sur l'axe Y"`
- Si `x > 0 && y > 0` : `"Quadrant 1"`
- Si `x < 0 && y > 0` : `"Quadrant 2"`
- Si `x < 0 && y < 0` : `"Quadrant 3"`
- Si `x > 0 && y < 0` : `"Quadrant 4"`

Utilise `match` sur un tuple `(x, y)` avec des guards si nécessaire.

---

### Partie 4 : Fonction challenge avec `loop`

#### 11. `trouver_premier_multiple(n: u32, multiple_de: u32) -> u32`

Trouve et retourne le premier nombre >= `n` qui est un multiple de `multiple_de`.
Utilise une boucle `loop` avec `break` qui retourne la valeur.

Exemple : `trouver_premier_multiple(10, 3)` retourne `12` (car 12 est le premier multiple de 3 >= 10)

---

### Dans la fonction `main()`

Tu dois tester **toutes** les fonctions avec différentes valeurs et afficher les résultats de manière organisée.

**Suggestion de structure** :
```rust
fn main() {
    println!("=== PARTIE 1 : CONDITIONS ===\n");
    // Tests des fonctions 1, 2, 3
    
    println!("\n=== PARTIE 2 : BOUCLES ===\n");
    // Tests des fonctions 4, 5, 6, 7
    
    println!("\n=== PARTIE 3 : PATTERN MATCHING ===\n");
    // Tests des fonctions 8, 9, 10
    
    println!("\n=== PARTIE 4 : CHALLENGE ===\n");
    // Test de la fonction 11
}
```

---

## 📋 Exemple de sortie attendue

```
=== PARTIE 1 : CONDITIONS ===

Le nombre 5 est : positif
Le nombre -3 est : négatif
Température 22°C : Agréable
Peut voter (20 ans, citoyen) : true

=== PARTIE 2 : BOUCLES ===

Compter jusqu'à 5 :
1
2
3
4
5

Somme des pairs jusqu'à 10 : 30

Table de multiplication de 7 :
7 x 1 = 7
7 x 2 = 14
...

Compte à rebours :
5
4
3
2
1
Décollage ! 🚀

=== PARTIE 3 : PATTERN MATCHING ===

Jour 1 : Lundi
Jour 5 : Vendredi
Note 85 : B
Point (0, 0) : Origine
Point (3, -4) : Quadrant 4

=== PARTIE 4 : CHALLENGE ===

Premier multiple de 3 >= 10 : 12
Premier multiple de 7 >= 50 : 56
```

---

## 💡 Conseils

1. **Définis toutes les fonctions en dehors de `main()`** (convention Rust)
2. **Utilise les expressions** sans `;` pour les retours
3. **N'utilise pas `return`** sauf si nécessaire
4. **Formate bien ton code** avec des espaces et des commentaires
5. **Teste chaque fonction** avec plusieurs valeurs

---

## 🎯 Critères de réussite

- ✅ Toutes les 11 fonctions sont implémentées
- ✅ Utilisation correcte de `if/else`, `for`, `loop`, `while`, et `match`
- ✅ Types de paramètres et retours corrects
- ✅ Le programme compile sans erreur
- ✅ Les tests dans `main()` sont complets et organisés

---

**Bon courage ! Cet exercice est plus conséquent, prends ton temps ! 💪**