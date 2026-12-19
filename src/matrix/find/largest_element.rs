use crate::vector::find::largest_element::chechel as raciel;
pub fn chechel(matrix: &[Vec<f64>], explain: bool, print: bool) -> f64 {
    let mut maximos = Vec::new();
    for i in matrix {
        maximos.push(raciel(i, false, false));
    }
    let x = raciel(&maximos, false, false);
    let len = x.to_string().len();
    if explain {
        let mut max_of_max = Vec::new();
        for i in matrix {
            print!("We have: {:^len$?} => ", i);
            let mut primero = i[0];
            for j in 0..i.len() - 1 {
                let segundo = i[j + 1];
                if j == i.len() - 2 {
                    print!(
                        "{:^len$} < {:^len$} => the maximum of this row is {:^len$}",
                        primero.min(segundo),
                        primero.max(segundo),
                        primero.max(segundo)
                    );
                    max_of_max.push(primero.max(segundo));
                } else {
                    print!(
                        "{:^len$} < {:^len$} => ",
                        primero.min(segundo),
                        primero.max(segundo)
                    );
                }
                primero = primero.max(segundo);
            }
            println!();
        }
        if print {
            println!("Now have the new vector of maximums:");
            let _maximo = raciel(&max_of_max, true, true);
        } else {
            println!("Now have the new vector of maximums:");
            let _maximo = raciel(&max_of_max, false, true);
        }
    }
    if print {
        if explain {
        } else {
            println!("{x}");
        }
    }
    x
}
