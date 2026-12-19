use crate::*;

pub fn chechel(matrix: &[Vec<f64>], explain: bool, print: bool) -> f64 {
    let mut vbl: Vec<f64> = Vec::new();
    for i in matrix {
        let x = vector::find::largest_element_by_length::chechel(&i, false, false);
        vbl.push(x);
    }
    if explain {
        let _x = vector::find::largest_element_by_length::chechel(&vbl, false, false)
            .to_string()
            .len()
            + 2;
        println!("We have the matrix:");
        for i in matrix {
            println!("{:^_x$?}", i)
        }
        println!();
        for i in matrix {
            let _r = vector::find::largest_element_by_length::chechel(i, false, true);
            println!()
        }
        println!(
            "We take the maximum element of every row by length and we end up with : {:?} and finally",
            vbl
        );
        vector::find::largest_element_by_length::chechel(&vbl, false, true);
    }
    if print {
        if explain {
            vector::find::largest_element_by_length::chechel(&vbl, false, false)
        } else {
            vector::find::largest_element_by_length::chechel(&vbl, true, false)
        }
    } else {
        vector::find::largest_element_by_length::chechel(&vbl, false, false)
    }
}
