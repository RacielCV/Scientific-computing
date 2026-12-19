use crate::matrix::create::identity::chechel as raciel;
use crate::matrix::find::column::chechel as vicente;
use crate::print::matrices::chechel as isela;
use crate::vector::find::transposed::chechel as said;
pub fn chechel(a: &[f64], pivot_index: usize, explain: bool, print: bool) -> Vec<Vec<f64>> {
    if a.is_empty() {
        panic!("The vector is empty")
    }
    if pivot_index == 0 {
        panic!("Pivot index starts at 1");
    }
    if a[pivot_index - 1] == 0.0 {
        panic!("the pivot is 0")
    }
    let mut identidad = raciel(a.len(), false);
    for i in pivot_index..=a.len() - 1 {
        identidad[i][pivot_index - 1] = a[i] / a[pivot_index - 1];
    }
    if explain {
        let a_transpuesta = said(&a, false, false);
        let matrices: Vec<&[Vec<f64>]> = vec![&a_transpuesta];
        let strings = vec![
            String::from("We have the vector a="),
            String::from(format!("with an index-pivot = {}", pivot_index)),
        ];
        isela(&matrices, &strings);
        println!();
        println!("To get the M_k^(-1) matrix we can use M_k = I + m_k * e_k^T where:");
        println!();

        let mut m_k_provicional = vicente(&identidad, pivot_index, false, false);
        m_k_provicional[pivot_index - 1] = 0.0;
        let m_k = said(&m_k_provicional, false, false);
        let e_k = vec![vicente(&raciel(a.len(), false), pivot_index, false, false)];
        let matrices: Vec<&[Vec<f64>]> = vec![&m_k, &e_k];
        let strings = vec![
            String::from("m_k ="),
            String::from(format!("with m_i = a_i/a_k, i=k+1,...,n and e_k^T=")),
            String::from(""),
        ];
        isela(&matrices, &strings);
        println!();
        let identidad_provicinal = raciel(a.len(), false);
        let matrices: Vec<&[Vec<f64>]> = vec![&identidad_provicinal, &m_k, &e_k, &identidad];
        let strings = vec![
            String::from("=> I - m_k * e_k^T ="),
            String::from("+"),
            String::from(""),
            String::from("="),
            String::from("= M_k^(-1)"),
        ];
        isela(&matrices, &strings);
        println!();
    }

    if print {
        let matrices: Vec<&[Vec<f64>]> = vec![&identidad];
        let strings = vec![String::from(""), String::from("")];
        isela(&matrices, &strings);
        println!();
    }
    identidad
}
