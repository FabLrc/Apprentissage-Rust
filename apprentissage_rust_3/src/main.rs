fn main() {
    fn calculer_carre(n: i32) -> i32 {
        n * n
    }
    fn est_pair(n: i32) -> bool {
        n % 2 == 0
    }

    fn convertir_celsius_fahrenheit(celsius: f64) -> f64 {
        // (formule : `F = C * 9.0/5.0 + 32.0`)
        celsius * 9.0/5.0 + 32.0
    }

    fn calculer_moyenne(a: f64, b: f64, c: f64) -> f64 {
        (a+b+c)/3.0
    }

    fn analyser_nombre(n: i32) -> (i32, bool, i32) {
        let carre = calculer_carre(n);
        let pair = est_pair(n);
        return (carre, pair, n.abs())
    }

    fn afficher_info_nombre(n: i32) {
        let (carre, pair, absolu) = analyser_nombre(n);
        println!("Voici les détails du nombre {} :", n);
        println!("Le carré est {}, est-il pair : {}, et son absolu est : {}", carre, pair, absolu);
    }

    // TESTS

    println!("Test du carré avec 7 : {}", calculer_carre(7));
    println!("Test de la parrité de 12 : {}", est_pair(12));
    println!("Test conversion Celsius vers Fahreinheit avec 40,3°C : {}", convertir_celsius_fahrenheit(40.3));
    println!("Test de moyenne avec les nombres 7.2, 12.5, 18 : {}", calculer_moyenne(7.2, 12.5, 18.0));

    afficher_info_nombre(45);
    afficher_info_nombre(-32);
}
