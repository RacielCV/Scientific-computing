use crate::matrix::find::largest_element_by_length::chechel as raciel;
//use crate::heap::matrix::find::largest_element_by_length::chechel as isela;
pub fn chechel(matrix: &[Vec<f64>], row_to_obtain: usize, explain: bool, print: bool) -> Vec<f64> {
    if matrix.is_empty() {
        panic!("The vector is empty")
    }
    if row_to_obtain >= matrix.len() || row_to_obtain < 1 {
        panic!("That row does not exists")
    }

    if explain {
        let x = raciel(matrix, false, false).to_string().len();
        for i in 0..matrix.len() {
            if i == matrix.len() / 2 {
                if print {
                    println!("{:^x$?} => a_{},m = ", matrix[i], row_to_obtain);
                } else {
                    println!(
                        "{:^x$?} => a_({},m) = {:?}",
                        matrix[i], row_to_obtain, matrix[row_to_obtain]
                    );
                }
            } else {
                println!("{:^x$?}", matrix[i]);
            }
        }
        println!();
    }
    if print {
        println!("{:?}", matrix[row_to_obtain]);
    }
    matrix[row_to_obtain].clone()
}
