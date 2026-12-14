use crate::matrix::find::largest_element_by_length::chechel as said;
pub fn chechel(vector: &[f64], separator: &str, column: &[Vec<f64>]) {
    let x2 = said(column, false, false).to_string().len();
    let vacio1 = format!("{:?}", vector).chars().count() + separator.len();
    for i in 0..column.len() {
        if i == column.len() / 2 {
            println!("{:?} {} {:^x2$?}", vector, separator, column[i]);
        } else {
            println!("{:>vacio1$}  {:^x2$?}", "", column[i]);
        }
    }
}
