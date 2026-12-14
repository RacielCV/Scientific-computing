use crate::matrix::find::column::chechel as vicente;
use crate::print::dot_product::chechel as said;
use crate::print::matrices::chechel as mari;
use crate::vector::dot_product::chechel as raciel;
use crate::vector::find::transposed::chechel as isela;

pub fn chechel(
    first_matrix: &[Vec<f64>],
    m2: &[Vec<f64>],
    explain: bool,
    print: bool,
) -> Vec<Vec<f64>> {
    let m3 = resolver(first_matrix, m2);
    if explain {
        println!("We have the product:");
        let matrices: Vec<&[Vec<f64>]> = vec![first_matrix, m2];
        let strings = vec![String::from(""), String::from("*"), String::from("")];
        mari(&matrices, &strings);
        println!();
        for i in 0..first_matrix.len() {
            for j in 1..m2[0].len() + 1 {
                println!("The {}_{j} position of the matrix product is:", i + 1);
                let no_columna = &vicente(&m2, j, false, false);
                let columna = isela(&no_columna, false, false);
                said(
                    &first_matrix[i],
                    &columna,
                    raciel(&first_matrix[i], &no_columna, false, false),
                );
                println!();
            }
        }
        println!("Finally the matrix product is:");
        let matrices: Vec<&[Vec<f64>]> = vec![first_matrix, m2, &m3];
        let strings = vec![
            String::from(""),
            String::from("*"),
            String::from("="),
            String::from(""),
        ];
        mari(&matrices, &strings);
        println!();
    }
    if print {
        let matrices: Vec<&[Vec<f64>]> = vec![&m3];
        let strings = vec![String::from(""), String::from("")];
        mari(&matrices, &strings);
    }
    m3
}

fn resolver(m1: &[Vec<f64>], m2: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if m1.is_empty() || m2.is_empty() {
        panic!("One or both of the matrices are empty")
    }
    if m1[0].len() != m2.len() {
        panic!("I can't make a product of the matrices")
    }
    let mut m3: Vec<Vec<f64>> = Vec::new();
    for i in m1 {
        let mut fila: Vec<f64> = Vec::new();
        for j in 1..m2[0].len() + 1 {
            fila.push(raciel(i, &vicente(&m2, j, false, false), false, false));
        }
        m3.push(fila);
    }
    m3
}
