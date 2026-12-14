use crate::matrix::create::full_of::chechel as said;
use crate::matrix::create::identity::chechel as raciel;
use crate::matrix::find::column::chechel as vicente;
use crate::matrix::find::transposed::chechel as isela;
use crate::matrix::product::chechel as mari;
use crate::matrix::sum::chechel as uri;

pub fn chechel(a: &[f64], pivot_index: usize, print: bool, explain: bool) -> Vec<Vec<f64>> {
    if a.is_empty() {
        panic!("The vector is empty")
    }
    if pivot_index == 0 {
        panic!("Pivot index starts at 1");
    }
    if a[pivot_index - 1] == 0.0 {
        panic!("the pivot is 0")
    }
    let leng = a.len();
    let identity = raciel(leng, false);
    let mut mk = said(leng, 1, 0.0, false); //mk is alrready negative
    let ek = isela(
        &vec![vicente(&identity, pivot_index.clone(), false, false)],
        false,
        false,
    );

    for i in pivot_index..leng {
        mk[i][0] = -a[i] / a[pivot_index - 1];
    }
    let mkek = mari(&mk, &ek, false, false);
    uri(&identity, &mkek, true, false)
}
