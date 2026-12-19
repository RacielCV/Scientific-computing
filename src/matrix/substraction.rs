use crate::matrix::create::full_of::chechel as raciel;
use crate::print::matrices::chechel as said;

pub fn chechel(
    first_matrix: &[Vec<f64>],
    second_matrix: &[Vec<f64>],
    explain: bool,
    print: bool,
) -> Vec<Vec<f64>> {
    if first_matrix.is_empty() {
        panic!("The matrix empty")
    } else if first_matrix[0].is_empty() {
        panic!("the first row of the matrix is empty")
    } else if first_matrix
        .iter()
        .any(|x| x.len() != first_matrix[0].len())
    {
        panic!("the rows are not the same size bewteen them")
    }
    if second_matrix.is_empty() {
        panic!("The matrix empty")
    } else if second_matrix[0].is_empty() {
        panic!("the first row of the matrix is empty")
    } else if second_matrix
        .iter()
        .any(|x| x.len() != second_matrix[0].len())
    {
        panic!("the rows are not the same size bewteen them")
    }
    if first_matrix.len() != second_matrix.len()
        || first_matrix
            .iter()
            .zip(second_matrix)
            .any(|(a, b)| a.len() != b.len())
    {
        panic!("The matrices are not the same size!!!");
    }
    let f_lg = first_matrix.len();
    let mut m3 = raciel(f_lg, first_matrix[0].len(), 0.0, false);
    for i in 0..f_lg {
        for j in 0..first_matrix[i].len() {
            m3[i][j] = first_matrix[i][j] - second_matrix[i][j];
        }
    }
    if explain {
        let matrices = vec![first_matrix, second_matrix, &m3];
        let strings = vec![
            String::from(""),
            String::from("-"),
            String::from("="),
            String::from(""),
        ];
        said(&matrices, &strings);
        println!()
    }
    if print {
        let matrices: Vec<&[Vec<f64>]> = vec![&m3];
        let strings = vec![String::from(""), String::from("")];
        said(&matrices, &strings);
    }
    m3
}
