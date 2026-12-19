use crate::linear_systems::gauss_transformation::chechel as said;
use crate::linear_systems::solve::triangular_system::chechel as vicente;
use crate::matrix::ask::is_lower_triangular::chechel as raciel;
use crate::matrix::find::column::chechel as mari;
use crate::matrix::product::chechel as uri;
use crate::vector::find::transposed::chechel as aimar;
//use std::io;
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

    if raciel(&matrix, false) || raciel(&matrix, false) {
        vicente(&matrix, &right_hand_side, explain, print)
    } else {
        let mut rhs_transposed = aimar(&right_hand_side, false, false);
        let mut a: Vec<Vec<f64>> = matrix.to_vec();
        for i in 0..matrix.len() {
            let column = mari(&a, i + 1, false, false);
            let eme = said(&column, i + 1, false, false);

            a = uri(&eme, &a, false, false);
            rhs_transposed = uri(&eme, &rhs_transposed, explain, print);
        }
        let rhs_final: Vec<f64> = rhs_transposed.iter().flatten().copied().collect();
        vicente(&a, &rhs_final, false, true)
    }
}
