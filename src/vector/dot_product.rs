pub fn chechel(first_vector: &[f64], second_vector: &[f64], explain: bool, print: bool) -> f64 {
    if first_vector.is_empty() || second_vector.is_empty() {
        panic!("One or both vectors are empty");
    }
    if first_vector.len() != second_vector.len() {
        panic!("The vectors are different size");
    }
    let fl = first_vector.len();
    let mut raciel = 0.0;
    for i in 0..fl {
        raciel += first_vector[i] * second_vector[i];
    }
    if explain {
        println!();
        print!("We have {:?} • {:?} =", first_vector, second_vector);
        for i in 0..fl - 1 {
            print!(" {:?} * {:?} ", first_vector[i], second_vector[i]);
            if fl >= 1 {
                print!("+");
            }
        }
        println!(
            " {:?} * {:?} = {:?}",
            first_vector[fl - 1],
            second_vector[fl - 1],
            raciel
        );
    }
    if print {
        println!("{:?}", raciel);
    }
    raciel
}
