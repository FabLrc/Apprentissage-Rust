## 🎯 Exercice 2 : Manipulation des types

**Objectif** : Crée un programme qui calcule des informations sur une personne.

Le programme doit :

1. Déclarer les variables suivantes :
   - `nom` : un caractère (char) représentant l'initiale de ton prénom (ex: 'F' pour Fabien)
   - `age` : ton âge en entier (u8)
   - `taille` : ta taille en mètres avec décimales (f64) (ex: 1.75)
   - `est_etudiant` : un booléen indiquant si tu es étudiant

2. Créer un **tuple** nommé `info_personne` qui contient ces 4 valeurs

3. Créer un **tableau** nommé `ages_famille` contenant 5 âges de membres de ta famille (ou des valeurs fictives)

4. Afficher :
   - Le tuple complet
   - Chaque élément du tuple individuellement en les déstructurant
   - Le premier et le dernier âge du tableau
   - La moyenne des âges (tu peux faire la somme manuellement puis diviser par 5)

**Contrainte** : Tu dois annoter explicitement le type de chaque variable (ne compte pas sur l'inférence).

**Astuce** : Pour la moyenne, utilise des nombres à virgule : `(age1 as f64 + age2 as f64 + ...) / 5.0
