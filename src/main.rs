use scientific_computing::{linear_systems::solve::lu_system, matrix::product, *};
fn main() {
    let m1 = [
        vec![1.0, 2.0, 2.0],
        vec![4.0, 4.0, 2.1],
        vec![4.0, 6.0, 4.0],
    ];
    let b = vec![3.0, 6.0, 1.0];
    let x = lu_system::chechel(&m1, &b, false, false);
    let x_trs = vector::find::transposed::chechel(&x, false, false);
    let r = product::chechel(&m1, &x_trs, false, true);
}
