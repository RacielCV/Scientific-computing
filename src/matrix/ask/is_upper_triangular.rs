pub fn chechel(m1: &[Vec<f64>], print: bool) -> bool {
    if m1.is_empty() {
        panic!("The matrix is empty")
    }
    if m1.len() != m1[0].len() {
        panic!("Is not an squared matrix")
    }
    let mut x = true;
    for i in 0..m1.len() {
        if m1[i][i] == 0.0 {
            panic!("Some element in the diagonal is 0")
        }
        for j in 0..m1.len() {
            if i > j && m1[i][j] != 0.0 {
                x = false;
            }
        }
    }
    if print {
        for i in m1 {
            let y1 = m1
                .iter()
                .flatten()
                .map(|x| format!("{x:?}").len())
                .max()
                .unwrap_or(0);
            println!("{:^y1$?}", i);
        }
    }
    x
}
