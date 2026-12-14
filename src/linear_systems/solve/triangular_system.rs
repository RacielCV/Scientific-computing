use crate::matrix::ask::is_lower_triangular::chechel as raciel;
use crate::matrix::ask::is_upper_triangular::chechel as said;
use crate::vector::full_of::chechel as vicente;

pub fn chechel(matrix: &[Vec<f64>], b: &[f64], print: bool, explain: bool) -> Vec<f64> {
    let mut x = vicente(b.len(), 0.0, false);
    let l = matrix.len();
    if raciel(matrix, false) {
        x[0] = b[0] / matrix[0][0];
        for i in 1..l {
            let mut r = 0.0;
            for j in (0..i).rev() {
                r += matrix[i][j] * x[j];
            }
            x[i] = (b[i] - r) / matrix[i][i];
        }
        if print {
            println!("{:?}", &x);
        }
        x
    } else if said(matrix, false) {
        x[l - 1] = b[b.len() - 1] / matrix[l - 1][l - 1];
        for i in (0..l - 1).rev() {
            let mut r = 0.0;
            for j in i + 1..l {
                r += matrix[i][j] * x[j];
            }
            x[i] = (b[i] - r) / matrix[i][i];
        }
        if print {
            println!("{:?}", &x);
        }
        x
    } else {
        panic!("ur mom");
    }
}
