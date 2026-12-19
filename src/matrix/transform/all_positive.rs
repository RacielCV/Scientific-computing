use crate::matrix::find::largest_element_by_length::chechel as said;
use crate::vector::transform::all_positive::chechel as raciel;
pub fn chechel(matrix: &[Vec<f64>], explain: bool, print: bool) -> Vec<Vec<f64>> {
    if matrix.is_empty() {
        panic!("The matrix empty")
    } else if matrix[0].is_empty() {
        panic!("The first row of the matrix is empty")
    } else if matrix.iter().any(|x| x.len() != matrix[0].len()) {
        panic!("The rows are not the same size bewteen them")
    }
    let mut x: Vec<Vec<f64>> = Vec::new();
    for i in matrix {
        x.push(raciel(&i, false, false));
    }
    if explain {
        imprimir(matrix, &x);
        println!();
    }
    if print {
        let x3 = said(&x, false, false).to_string().len();
        for i in &x {
            println!("{:^x3$?}", i);
        }
    }
    x
}
fn imprimir(m1: &[Vec<f64>], m2: &[Vec<f64>]) {
    let hmax = m1.len().max(m2.len());
    let hm1 = (hmax - m1.len()) / 2;
    let hm2 = (hmax - m2.len()) / 2;
    let x1 = format!("{:?}", said(m1, false, false)).len();
    let x2 = format!("{:?}", said(m2, false, false)).len();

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
