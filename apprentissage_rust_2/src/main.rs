fn main() {
    let nom: char = 'F';
    let age: u8 = 25;
    let taille: f64 = 1.75;
    let est_etudiant: bool = true;

    let info_personne = (nom, age, taille, est_etudiant);

    let ages_famille: [u8; 5] = [50, 55, 20, 23, 18];

    let (nom, age, taille, est_etudiant) = info_personne;

    println!("Nom: {}", nom);
    println!("Age: {}", age);
    println!("Taille: {}", taille);
    println!("Est étudiant: {}", est_etudiant);

    let premier_age: u8 = ages_famille[0];
    println!("Premier age de la famille: {}", premier_age);

    let dernier_age: u8 = ages_famille[4];
    println!("Dernier age de la famille: {}", dernier_age);

    let somme_ages: u8 = ages_famille[0] + ages_famille[1] + ages_famille[2] + ages_famille[3] + ages_famille[4];
    let moyenne_ages: f64 = somme_ages as f64 / 5.0;
    println!("Moyenne des ages de la famille: {}", moyenne_ages);
}
