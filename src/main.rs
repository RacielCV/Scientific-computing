use cientific_computing::*;
fn main() {
    let m1 = vec![
        vec![1.0, 1.0, 1.0],
        vec![4.0, 2.0, 2.0],
        vec![5.0, 6.0, 3.0],
    ];
    matrix::norm::chechel(&m1, 1.0, true, true);
}
