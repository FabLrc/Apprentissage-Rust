## 🎯 Exercice 3 : Créer et utiliser des fonctions

**Objectif** : Créer un programme avec plusieurs fonctions pour manipuler des nombres.

Le programme doit contenir les fonctions suivantes :

### 1. `calculer_carre(n: i32) -> i32`
Calcule et retourne le carré d'un nombre.

### 2. `est_pair(n: i32) -> bool`
Vérifie si un nombre est pair. Retourne `true` si pair, `false` sinon.

### 3. `convertir_celsius_fahrenheit(celsius: f64) -> f64`
Convertit une température de Celsius en Fahrenheit (formule : `F = C * 9.0/5.0 + 32.0`).

### 4. `calculer_moyenne(a: f64, b: f64, c: f64) -> f64`
Calcule et retourne la moyenne de trois nombres.

### 5. `analyser_nombre(n: i32) -> (i32, bool, i32)`
Retourne un tuple contenant :
- Le carré du nombre
- Si le nombre est pair (true/false)
- La valeur absolue du nombre (utilise `n.abs()` ou `if n < 0 { -n } else { n }`)

### 6. `afficher_info_nombre(n: i32)`
Cette fonction ne retourne rien. Elle doit :
- Appeler `analyser_nombre(n)` pour obtenir les infos
- Afficher les résultats de manière formatée

### Dans la fonction `main()`

Tu dois :
1. Tester chaque fonction avec différentes valeurs
2. Afficher les résultats de manière claire
3. Utiliser `afficher_info_nombre()` avec au moins deux nombres différents (un positif et un négatif)

### Exemple de sortie attendue

```
=== Tests des fonctions ===

Le carré de 5 est : 25
Le nombre 5 est-il pair ? false

Température : 25°C = 77°F

Moyenne de 10.0, 20.0 et 30.0 : 20.0

=== Analyse complète ===
Analyse du nombre 7 :
  - Carré : 49
  - Pair : false
  - Valeur absolue : 7

Analyse du nombre -4 :
  - Carré : 16
  - Pair : true
  - Valeur absolue : 4
```

**Contraintes** :
- Toutes les fonctions doivent être définies **avant** ou **après** `main()` (teste les deux pour voir que l'ordre n'a pas d'importance)
- Utilise la syntaxe idiomatique de Rust (expression sans `;` pour les retours)
- N'utilise pas le mot-clé `return` sauf si vraiment nécessaire

**Astuce** : Pour la valeur absolue, tu peux utiliser la méthode `.abs()` sur les nombres : `n.abs()`

Bon courage ! 💪