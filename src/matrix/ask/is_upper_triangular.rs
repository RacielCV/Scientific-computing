pub fn chechel(matrix: &[Vec<f64>], print: bool) -> bool {
    if matrix.is_empty() {
        panic!("The matrix empty")
    } else if matrix[0].is_empty() {
        panic!("the first row of the matrix is empty")
    } else if matrix.iter().any(|x| x.len() != matrix[0].len()) {
        panic!("the rows are not the same size bewteen them")
    }
    if matrix.is_empty() {
        panic!("The matrix is empty")
    }
    if matrix.len() != matrix[0].len() {
        panic!("Is not an squared matrix")
    }
    let mut x = true;
    for i in 0..matrix.len() {
        if matrix[i][i] == 0.0 {
            panic!("Some element in the diagonal is 0")
        }
        for j in 0..matrix.len() {
            if i > j && matrix[i][j] != 0.0 {
                x = false;
            }
        }
    }
    if print {
        for i in matrix {
            let y1 = matrix
                .iter()
                .flatten()
                .map(|x| format!("{x:?}").len())
                .max()
                .unwrap_or(0);
            println!("{:^y1$?}", i);
        }
    }
    x
}
