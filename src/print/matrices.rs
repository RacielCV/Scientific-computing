pub fn chechel(matrices: &[&[Vec<f64>]], strings: &[String]) {
    let lg_m = matrices.len();
    let lg_s = strings.len();
    if lg_s != lg_m + 1 {
        panic!("You have to have one more string than the number of matrices");
    }
    for i in 0..lg_m {
        if matrices[i].is_empty() {
            panic!("There are no matrices or some matrix is empty")
        }
    }
    let max_height = matrices.iter().map(|x| x.len()).max().unwrap_or(0);
    for i in 0..max_height {
        for j in 0..lg_m {
            if i == max_height / 2 {
                print!(" {} ", strings[j]);
            } else {
                let vacio = format!(" {} ", strings[j]).chars().count();
                print!("{:>vacio$}", "");
            }
            let x = matrices[j]
                .iter()
                .flatten()
                .map(|x| format!("{x:?}").len())
                .max()
                .unwrap_or(0);
            let vacio = format!("{:^x$?}", matrices[j][0]).chars().count();
            let diferencia = (max_height - matrices[j].len()) / 2;
            if i >= diferencia && i < diferencia + matrices[j].len() {
                print!("{:^x$?}", matrices[j][i - diferencia]);
            } else {
                print!("{:>vacio$}", "");
            }
        }
        if i == max_height / 2 {
            print!(" {} ", strings[lg_s - 1]);
        }
        println!()
    }
}
