use crate::matrix::create::full_of::chechel as raciel;
use crate::matrix::find::largest_element_by_length::chechel as vicente;
use crate::matrix::find::largest_element_by_length::chechel as said;
pub fn chechel(matrix: &[Vec<f64>], explain: bool, print: bool) -> Vec<Vec<f64>> {
    if matrix.is_empty() {
        panic!("The matrix empty")
    } else if matrix[0].is_empty() {
        panic!("the first row of the matrix is empty")
    } else if matrix.iter().any(|x| x.len() != matrix[0].len()) {
        panic!("the rows are not the same size bewteen them")
    }
    let mut m2 = raciel(matrix[0].len(), matrix.len(), 0.0, false);
    for i in 0..matrix.len() {
        for j in 0..matrix[0].len() {
            m2[j][i] = matrix[i][j];
        }
    }
    if explain {
        imprimir(matrix, &m2);
    }
    if print {
        if explain {
            println!()
        }
        let x = vicente(matrix, false, false).to_string().len();
        for i in &m2 {
            println!("{:^x$?}", i)
        }
    }
    m2
}
fn imprimir(m1: &[Vec<f64>], m2: &[Vec<f64>]) {
    let hmax = m1.len().max(m2.len());
    let hm1 = (hmax - m1.len()) / 2;
    let hm2 = (hmax - m2.len()) / 2;
    let x1 = said(m1, false, false).to_string().len();
    let x2 = said(m2, false, false).to_string().len();

    let vacio1 = format!("{:^x1$?}", m1[0]).chars().count();
    let vacio2 = format!("{:^x2$?}", m2[0]).chars().count();

    let mut raciel0 = 0;
    let mut raciel1 = 0;
    for i in 0..hmax {
        if i >= hm1 && i < hm1 + m1.len() {
            print!("{:^x1$?}", m1[raciel0]);
            raciel0 += 1;
        } else {
            print!("{:>vacio1$}", "");
        }

        if i == hmax / 2 {
            print!(" -> ");
        } else {
            print!("    ");
        }

        if i >= hm2 && i < hm2 + m2.len() {
            print!("{:^x2$?}", m2[raciel1]);
            raciel1 += 1;
        } else {
            print!("{:>vacio2$}", "");
        }
        println!();
    }
}
