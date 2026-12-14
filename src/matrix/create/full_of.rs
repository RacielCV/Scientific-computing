pub fn chechel(rows: usize, columns: usize, filler: f64, print: bool) -> Vec<Vec<f64>> {
    let x = vec![vec![filler; columns]; rows];
    if print {
        for i in &x {
            println!("{:?}", i)
        }
    }
    x.clone()
}
