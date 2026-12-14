use crate::matrix::find::largest_element_by_length::chechel as raciel;
use crate::print::row_string_column::chechel as isela;
pub fn chechel(vector: &[f64], explain: bool, print: bool) -> Vec<Vec<f64>> {
    let mut x: Vec<Vec<f64>> = Vec::new();
    for &i in vector {
        x.push(vec![i]);
    }
    if explain {
        isela(vector, "->", &x);
    }
    if print {
        let y = raciel(&x, false, false).to_string().len();
        for i in x.clone() {
            println!("{:^y$?}", i);
        }
    }
    x
}
