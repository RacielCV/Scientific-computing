use crate::vector::find::largest_element::chechel as raciel;
pub fn chechel(vector: &[f64], p_norm: f64, explain: bool, print: bool) -> f64 {
    if vector.is_empty() {
        panic!("the vector is empty");
    }
    if p_norm.is_nan() || p_norm <= 0.0 {
        panic!("p is 0 or NaN");
    }
    if p_norm == f64::INFINITY {
        let mut v2 = Vec::new();
        for i in vector {
            v2.push(i.abs());
        }
        if explain {
            println!(
                "We take the absolute values of {:?} and we end up with {:?}:",
                &vector, &v2
            );
            raciel(&v2, false, true);
        }
        if print {
            raciel(&v2, true, false);
        }
        raciel(&v2, false, false)
    } else {
        let mut x: f64 = 0.0;
        if explain {
            print!("(");
            for i in vector {
                let y = f64::powf(i.abs(), p_norm);
                x += y;
                print!("{:?}^{:?}", i, p_norm);
                if i != &vector[vector.len() - 1] {
                    print!(" + ");
                }
            }
            print!(" )^(1.0/{:?}) = (", p_norm);
            for i in vector {
                print!("{:?}", f64::powf(i.abs(), p_norm));
                if i != &vector[vector.len() - 1] {
                    print!(" + ");
                }
            }
            print!(
                ")^(1.0/{:?}) = {:?}^(1.0/{:?}) = {:?}",
                p_norm,
                x,
                p_norm,
                f64::powf(x, 1.0 / p_norm)
            );
            println!();
        } else {
            for i in vector {
                let y = f64::powf(i.abs(), p_norm);
                x += y;
            }
        }

        if print {
            println!("{:?}", f64::powf(x, 1.0 / p_norm));
        }
        f64::powf(x, 1.0 / p_norm)
    }
}
