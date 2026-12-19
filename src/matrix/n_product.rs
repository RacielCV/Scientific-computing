use crate::matrix::find::column::chechel as vicente;
use crate::print::dot_product::chechel as said;
use crate::print::matrices::chechel as mari;
use crate::vector::dot_product::chechel as raciel;
use crate::vector::find::transposed::chechel as isela;

pub fn chechel(matrices: &[&[Vec<f64>]], explain: bool, print: bool) -> Vec<Vec<f64>> {
    if matrices.is_empty() {
        panic!("There are no matrices")
    }
    if matrices.len() == 1 {
        panic!("There is only one matrix")
    } else if matrices.len() == 2 {
        multiplicacion(&matrices[0], &matrices[1], explain, print)
    } else {
        if explain {
            println!("We want the product of the matrices:");
            println!();
            let mut strings: Vec<String> = Vec::new();
            strings.push(String::from(""));
            for _i in 0..matrices.len() - 1 {
                strings.push(String::from("*"));
            }
            strings.push(String::from("=>"));
            mari(&matrices, &strings);
        }
        let mut matrix1 = matrices[0].to_vec();
        let mut matrix2 = matrices[1].to_vec();
        let mut resultado: Vec<Vec<f64>>;
        for i in 2..matrices.len() {
            resultado = multiplicacion(&matrix1, &matrix2, false, false);
            if explain {
                println!();
                let matrices: Vec<&[Vec<f64>]> = vec![&matrix1, &matrix2, &resultado];
                let strings = vec![
                    String::from(""),
                    String::from("*"),
                    String::from("="),
                    String::from("=>"),
                ];
                mari(&matrices, &strings);
            }
            matrix1 = resultado;
            matrix2 = matrices[i].to_vec();
        }
        let respuesta = multiplicacion(&matrix1, &matrix2, false, false);
        if explain {
            println!();
            let matrices: Vec<&[Vec<f64>]> = vec![&matrix1, &matrix2, &respuesta];
            let strings = vec![
                String::from(""),
                String::from("*"),
                String::from("="),
                String::from(""),
            ];
            mari(&matrices, &strings);
        }
        if print {
            let matrices: Vec<&[Vec<f64>]> = vec![&respuesta];
            let strings = vec![String::from(""), String::from("")];
            mari(&matrices, &strings);
        }
        respuesta
    }
}

fn multiplicacion(
    first_matrix: &[Vec<f64>],
    second_matrix: &[Vec<f64>],
    explain: bool,
    print: bool,
) -> Vec<Vec<f64>> {
    if first_matrix.is_empty() || second_matrix.is_empty() {
        panic!("Some matrix empty")
    } else if first_matrix[0].is_empty() || second_matrix[0].is_empty() {
        panic!("The first row of some matrix is empty")
    } else if first_matrix
        .iter()
        .any(|x| x.len() != first_matrix[0].len())
        || second_matrix
            .iter()
            .any(|x| x.len() != second_matrix[0].len())
    {
        panic!("The rows of some matrix are not the same size bewteen them")
    }
    let m3 = resolver(first_matrix, second_matrix);
    if explain {
        println!("We have the product:");
        let matrices: Vec<&[Vec<f64>]> = vec![first_matrix, second_matrix];
        let strings = vec![String::from(""), String::from("*"), String::from("")];
        mari(&matrices, &strings);
        println!();
        for i in 0..first_matrix.len() {
            for j in 1..second_matrix[0].len() + 1 {
                println!("The {}_{j} position of the matrix product is:", i + 1);
                let no_columna = &vicente(&second_matrix, j, false, false);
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
        let matrices: Vec<&[Vec<f64>]> = vec![first_matrix, second_matrix, &m3];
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
