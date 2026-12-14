pub fn chechel(columns: usize, filler: f64, print: bool) -> Vec<f64> {
    let x = vec![filler; columns];
    if print {
        println!("{:?}", x);
    }
    x
}
