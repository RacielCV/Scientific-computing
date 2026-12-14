use crate::matrix::find::column::chechel as said;
use crate::matrix::transform::all_positive::chechel as isela;
use crate::print::matrices::chechel as mari;
use crate::vector::find::largest_element::chechel as raciel;
use crate::vector::find::transposed::chechel as uri;
use crate::vector::norm::chechel as vicente;
pub fn chechel(m1: &[Vec<f64>], norm: f64, explain: bool, print: bool) -> f64 {
    if m1.is_empty() {
        panic!("Your matrix is empty");
    }
    let m2 = isela(m1, false, false);
    let mut v: Vec<f64> = Vec::new();
    if norm == 1.0 {
        for i in 1..m2[0].len() + 1 {
            let x = vicente(&said(&m2, i, false, false), 1.0, false, false);
            v.push(x);
        }
        let respuesta = raciel(&v, false, false);

        if explain {
            let matrix: Vec<&[Vec<f64>]> = vec![&m2];
            let strings = vec![
                String::from("We have the matrix:"),
                String::from("and we want the bigest norm bewteen each column"),
            ];
            mari(&matrix, &strings);
            println!();
            for i in 1..m2[0].len() + 1 {
                let columna = uri(&said(&m2, i, false, false), false, false);
                let x = vicente(&said(&m2, i, false, false), 1.0, false, false);

                let matrices: Vec<&[Vec<f64>]> = vec![&columna];
                let strings = vec![
                    String::from(format!("The norm of the column {}", i)),
                    String::from(format!("is: {}", &x)),
                ];
                mari(&matrices, &strings);
                println!();
            }
        }
        if print {}
        respuesta
    } else if norm == f64::INFINITY {
        for i in m2 {
            let x = vicente(&i, 1.0, false, false);
            v.push(x);
        }
        raciel(&v, false, false)
    } else {
        f64::NAN
    }
}
