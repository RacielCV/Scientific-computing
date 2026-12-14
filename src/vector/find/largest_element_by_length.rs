pub fn chechel(vector: &[f64], explain: bool, print: bool) -> f64 {
    if vector.is_empty() {
        panic!("Your vector is empty")
    }
    let x = vector.iter().map(|x| format!("{x:?}").len()).max().unwrap();
    let y = vector
        .iter()
        .copied()
        .max_by_key(|x| format!("{x:?}").len())
        .unwrap_or(0.0);
    if explain {
        println!("From {:?}", vector);
        for i in vector {
            println!("{:-<x$?}", i)
        }
        println!();
        if print {
            println!("The element with less '-' is:");
        } else {
            println!(
                "Then {} has less '-' so its the largest element of the vector by length ",
                y
            );
        }
    }
    if print {
        println!("{y:?}")
    }
    y as f64
}
