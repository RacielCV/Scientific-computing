use crate::matrix::create::full_of::chechel as raciel;
pub fn chechel(length: usize, print: bool) -> Vec<Vec<f64>> {
    let mut i = raciel(length, length, 0.0, false);
    for j in 0..length {
        for k in 0..length {
            if j == k {
                i[j][k] = 1.0;
            }
        }
    }
    i
}
