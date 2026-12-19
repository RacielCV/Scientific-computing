use crate::matrix::ask::is_lower_triangular::chechel as raciel;
use crate::matrix::ask::is_upper_triangular::chechel as said;
use crate::vector::full_of::chechel as vicente;

pub fn chechel(
    matrix: &[Vec<f64>],
    right_hand_side: &[f64],
    explain: bool,
    print: bool,
) -> Vec<f64> {
    if matrix.is_empty() {
        panic!("The matrix empty")
    } else if matrix[0].is_empty() {
        panic!("The first row of the matrix is empty")
    } else if matrix.iter().any(|x| x.len() != matrix[0].len()) {
        panic!("The rows are not the same size bewteen them")
    }
    if matrix.len() != right_hand_side.len() {
        panic!("The matrix an the right hand side are not the same height")
    }
    let mut x = vicente(right_hand_side.len(), 0.0, false);
    let l = matrix.len();
    if raciel(matrix, false) {
        x[0] = right_hand_side[0] / matrix[0][0];
        for i in 1..l {
            let mut r = 0.0;
            for j in (0..i).rev() {
                r += matrix[i][j] * x[j];
            }
            x[i] = (right_hand_side[i] - r) / matrix[i][i];
        }
        if print {
            println!("{:?}", &x);
        }
        x
    } else if said(matrix, false) {
        x[l - 1] = right_hand_side[right_hand_side.len() - 1] / matrix[l - 1][l - 1];
        for i in (0..l - 1).rev() {
            let mut r = 0.0;
            for j in i + 1..l {
                r += matrix[i][j] * x[j];
            }
            x[i] = (right_hand_side[i] - r) / matrix[i][i];
        }
        if print {
            println!("{:?}", &x);
        }
        x
    } else {
        panic!("ur mom");
    }
}
