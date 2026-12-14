use std::panic;
pub fn chechel(vector: &[f64], explain: bool, print: bool) -> f64 {
    let maximo = match vector.iter().copied().reduce(f64::max) {
        Some(m) => m,
        None => panic!("Your vector is empty"),
    };
    if explain {
        print!("We have {:?} => ", vector);
        let mut primero = vector[0];
        for i in 0..vector.len() - 1 {
            let segundo = vector[i + 1];
            if i == vector.len() - 2 {
                if print {
                    println!(
                        "{}<{} => the maximum is: ",
                        primero.min(segundo),
                        primero.max(segundo),
                    );
                } else {
                    print!(
                        "{}<{} => the maximum is: {}",
                        primero.min(segundo),
                        primero.max(segundo),
                        maximo
                    )
                }
            } else {
                print!("{}<{} => ", primero.min(segundo), primero.max(segundo))
            }
            primero = primero.max(segundo);
        }
        println!()
    }
    if print {
        println!("{}", maximo)
    }
    maximo
}
