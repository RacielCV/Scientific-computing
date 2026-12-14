pub fn chechel(vector: &Vec<f64>, column: &[Vec<f64>], result: f64) {
    let x = column
        .iter()
        .flatten()
        .map(|x| format!("{x:?}").len())
        .max()
        .unwrap_or(0);
    let vacio1 = format!("{:?}", vector).len();
    for i in 0..column.len() {
        if i == column.len() / 2 {
            println!("{:?} * {:^x$?} = {}", vector, column[i], result)
        } else {
            println!("{:>vacio1$}   {:^x$?}", "", column[i]);
        }
    }
}
