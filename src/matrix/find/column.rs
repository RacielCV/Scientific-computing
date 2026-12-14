use crate::print::matrices::chechel as isela;
use crate::vector::find::transposed::chechel as raciel;
pub fn chechel(
    matrix: &[Vec<f64>],
    column_to_obtain: usize,
    explain: bool,
    print: bool,
) -> Vec<f64> {
    if matrix.is_empty() {
        panic!("The matrix is empty")
    }
    if column_to_obtain == 0 {
        panic!("Column index starts at 1");
    }
    let definitiva: Vec<f64> = matrix.iter().map(|x| x[column_to_obtain - 1]).collect();
    if explain {
        let definitiva_transposed = raciel(&definitiva, false, false);
        let definitiva_prov = vec![definitiva.clone()];
        let matrices = vec![matrix, &definitiva_transposed, &definitiva_prov];
        let strings = vec![
            String::from(""),
            String::from(format!("First take the column {} ->", column_to_obtain)),
            String::from("Then take its transposed ->"),
            String::from(""),
        ];
        isela(&matrices, &strings);
        println!()
    }
    if print {
        println!("{:?}", definitiva);
    }
    definitiva
}
