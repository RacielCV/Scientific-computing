pub fn chechel(vector: &[f64], explain: bool, print: bool) -> Vec<f64> {
    if vector.is_empty() {
        panic!("The vector is empty");
    }
    let mut x = Vec::new();
    for &i in vector {
        x.push(-1.0 * i);
    }
    if explain {
        println!("{:?} -> {:?}", vector, x);
    }
    if print {
        println!("{:?}", x);
    }
    x
}
