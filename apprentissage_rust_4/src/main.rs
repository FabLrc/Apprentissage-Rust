fn main() {
    println!("=== PARTIE 1 : CONDITIONS ===\n");

    fn classifier_nombre(n: i32) -> &'static str {
        if n < 0 {
            "négatif"
        } else if n > 0 {
            "positif"
        } else {
            "zéro"
        }
    }

    println!("Le numéro 8 est {}", classifier_nombre(8));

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

    println!(
        "Avec une température de 7 il fait {}",
        evaluer_temperature(26.0)
    );

    fn peut_voter(age: u8, est_citoyen: bool) -> bool {
        if age >= 18 && est_citoyen {
            true
        } else {
            false
        }
    }

    println!(
        "Un citoyen de 16 ans peut-il voter ? {}",
        peut_voter(16, true)
    );

    println!("=== PARTIE 2 : BOUCLES ===\n");

    fn compter_jusqua(n: u32) {
        for i in 1..=n {
            println!("{}", i);
        }
    }

    compter_jusqua(7);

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

    println!("La somme des pairs jusqu'à 10 = {}", somme_des_pairs(10));

    fn table_multiplication(n: u32) {
        for i in 1..=10 {
            println!("{} x {} = {}", n, i, n * i)
        }
    }

    table_multiplication(5);

    fn compte_a_rebours(depuis: u32) {
        for i in (1..=depuis).rev() {
            println!("{}", i)
        }
        println!("Décollage !")
    }

    compte_a_rebours(10);

    println!("=== PARTIE 3 : PATTERN MATCHING ===\n");

    fn jour_de_semaine(numero: u8) -> &'static str {
        match numero {
            1 => "Lundi",
            2 => "Mardi",
            3 => "Mercredi",
            4 => "Jeudi",
            5 => "Vendredi",
            6 => "Samedi",
            7 => "Dmanche",
            _ => "Invalide",
        }
    }

    println!("Le 4e jour de la semaine est {}", jour_de_semaine(4));

    fn note_en_lettre(note: u8) -> char {
        match note {
            90..=100 => 'A',
            80..=89 => 'B',
            70..=79 => 'C',
            60..=69 => 'D',
            50..=59 => 'E',
            0..=49 => 'F',
            _ => '?',
        }
    }

    println!(
        "Avec une note de 82/100 j'obtient la lettre {}",
        note_en_lettre(82)
    );

    fn analyser_point(x: i32, y: i32) -> &'static str {
        match (x, y) {
            (0, 0) => "Origine",
            (x, 0) => "Sur l'axe X",
            (0, y) => "Sur l'axe Y",
            (x, y) if x > 0 && y > 0 => "Quadrant 1",
            (x, y) if x > 0 && y > 0 => "Quadrant 2",
            (x, y) if x > 0 && y > 0 => "Quadrant 3",
            (x, y) if x > 0 && y > 0 => "Quadrant 4",
            _ => "Autre",
        }
    }

    println!("Analyse du point 7,2 : {}", analyser_point(7, 2));

    println!("=== PARTIE 4 : CHALLENGE ===\n");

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

    println!(
        "Le premier multiple de 3 supérieur à 10 est {}",
        trouver_premier_multiple(10, 3)
    );
}
