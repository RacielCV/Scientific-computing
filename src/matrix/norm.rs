use crate::matrix::find::column::chechel as said;
use crate::matrix::transform::all_positive::chechel as isela;
use crate::print::matrices::chechel as mari;
use crate::vector::find::largest_element::chechel as raciel;
use crate::vector::find::transposed::chechel as uri;
use crate::vector::norm::chechel as vicente;
pub fn chechel(matrix: &[Vec<f64>], norm: f64, explain: bool, print: bool) -> f64 {
    if matrix.is_empty() {
        panic!("The matrix empty")
    } else if matrix[0].is_empty() {
        panic!("The first row of the matrix is empty")
    } else if matrix.iter().any(|x| x.len() != matrix[0].len()) {
        panic!("The rows are not the same size bewteen them")
    }
    let m2 = isela(matrix, false, false);
    let mut v: Vec<f64> = Vec::new();
    if norm == 1.0 {
        for i in 1..m2[0].len() + 1 {
            let x = vicente(&said(&m2, i, false, false), 1.0, false, false);
            v.push(x);
        }
        let respuesta = raciel(&v, false, false);

        if explain {
            let matrix2: Vec<&[Vec<f64>]> = vec![&matrix];
            let strings = vec![
                String::from("We have the matrix:"),
                String::from("and we want the bigest norm bewteen each column"),
            ];
            mari(&matrix2, &strings);
            println!();
            for i in 1..m2[0].len() + 1 {
                let columna = uri(&said(&m2, i, false, false), false, false);
                let x = vicente(&said(&m2, i, false, false), 1.0, false, false);

                let matrices: Vec<&[Vec<f64>]> = vec![&columna];
                let strings = vec![
                    String::from(format!("The norm one of the column {}", i)),
                    String::from(format!("is: {:?}", &x)),
                ];
                mari(&matrices, &strings);
                println!();
            }
            let temporal = vec![v.clone()];
            let matrix3: Vec<&[Vec<f64>]> = vec![&temporal];
            let strings = vec![
                String::from("Bewteen the norms"),
                String::from(format!("the bigest is: {:?}", &respuesta)),
            ];
            mari(&matrix3, &strings);
            println!();
        }
        if print {
            println!("{:?}", &respuesta);
        }
        respuesta
    } else if norm == f64::INFINITY {
        for i in &m2 {
            let x = vicente(&i, 1.0, false, false);
            v.push(x);
        }
        let respuesta = raciel(&v, false, false);
        if explain {
            let matrix2: Vec<&[Vec<f64>]> = vec![&matrix];
            let strings = vec![
                String::from("We have the matrix:"),
                String::from("and we want the bigest norm bewteen each row"),
            ];
            mari(&matrix2, &strings);
            println!();
            for i in 0..m2.len() {
                println!(
                    "The norm one of the row {:?} {:?} is {:?}",
                    i + 1,
                    &matrix[i],
                    vicente(&matrix[i], 1.0, false, false)
                );
                println!();
            }
            println!("Bewteen the norms {:?} the bigest is: {:?}", &v, respuesta);
            println!();
        }
        if print {
            println!("{:?}", respuesta)
        }
        respuesta
    } else {
        f64::NAN
    }
}
