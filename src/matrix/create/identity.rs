use crate::matrix::create::full_of::chechel as raciel;
use crate::print::matrices::chechel as said;
pub fn chechel(length: usize, print: bool) -> Vec<Vec<f64>> {
    let mut i = raciel(length, length, 0.0, false);
    for j in 0..length {
        for k in 0..length {
            if j == k {
                i[j][k] = 1.0;
            }
        }
    }
    if print {
        let matrices: Vec<&[Vec<f64>]> = vec![&i];
        let strings = vec![String::from(""), String::from("")];
        said(&matrices, &strings);
    }
    i
}
