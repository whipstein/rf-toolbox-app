#![allow(dead_code)]
use float_cmp::{approx_eq, F64Margin};
use num::complex::{c64, Complex, Complex64};
use rfkit::prelude::*;
use std::f64::consts::PI;
use std::str::FromStr;
use std::string::ToString;

pub fn gen_complex(re: f64, im: f64, imp: &str) -> Result<Complex64, String> {
    match ComplexNumberType::from_str(imp) {
        Ok(ComplexNumberType::ReIm) => Ok(c64(re, im)),
        Ok(ComplexNumberType::MagAng) => Ok(Complex::from_polar(re, im * PI / 180.0)),
        Ok(ComplexNumberType::Db) => {
            Ok(Complex::from_polar(10_f64.powf(re / 20.0), im * PI / 180.0))
        }
        Err(_) => Err("ComplexType not recognized".to_string()),
    }
}

// #[tauri::command(rename_all = "snake_case")]
// pub fn get_c64_inv(re: f64, im: f64) -> Result<ComplexReturn, String> {
//     let mut val = Complex::<f64>::new(re, im);
//     val = val.inv();

//     Ok(ComplexReturn {
//         re: val.re,
//         im: val.im,
//     })
// }

// pub fn scale(val: f64, unit: &Unit) -> f64 {
//     val * unit.scale()
// }

// pub fn unscale(val: f64, unit: &Unit) -> f64 {
//     val * unit.unscale()
// }

// pub fn calc_gamma(z: Complex64, z0: f64) -> Complex64 {
//     let z0: f64 = z0;

//     (z - z0) / (z + z0)
// }

// pub fn calc_gamma_from_rc(r: &Element, c: &Element, z0: f64, freq: &Frequency) -> Complex64 {
//     let z = 1.0
//         / c64(
//             1.0 / r.clone().get_val(),
//             2.0 * std::f64::consts::PI * freq.freq() * c.clone().get_val(),
//         );

//     (z - z0) / (z + z0)
// }

// pub fn calc_z(gamma: Complex64, z0: f64) -> Complex64 {
//     z0 * (1.0 + gamma) / (1.0 - gamma)
// }

// pub fn calc_z_norm(gamma: Complex64, z0: f64) -> Complex64 {
//     calc_z(gamma, z0) / z0
// }

// pub fn calc_z_from_rc(r: &Element, c: &Element, freq: &Frequency) -> Complex64 {
//     1.0 / c64(
//         1.0 / r.clone().get_val(),
//         2.0 * std::f64::consts::PI * freq.freq() * c.clone().get_val(),
//     )
// }

// pub fn calc_rc(z: Complex64, freq: &Frequency, rscale: &Unit, cscale: &Unit) -> (Element, Element) {
//     let y = 1.0 / z;

//     (
//         Element::new(1.0 / y.re, rscale),
//         Element::new(y.im / (2.0 * std::f64::consts::PI * freq.freq()), cscale),
//     )
// }

pub fn comp_c64(
    calc: &Complex64,
    exemplar: &Complex64,
    precision: F64Margin,
    test: &str,
    idx: &str,
) {
    comp_f64(
        &(*calc).re,
        &(*exemplar).re,
        precision,
        test,
        &(idx.to_owned() + ".re"),
    );
    comp_f64(
        &(*calc).im,
        &(*exemplar).im,
        precision,
        test,
        &(idx.to_owned() + ".im"),
    );
}

pub fn comp_f64(calc: &f64, exemplar: &f64, precision: F64Margin, test: &str, idx: &str) {
    debug_assert!(
        // approx_eq!(f64, *calc, *exemplar, F64Margin::default()),
        approx_eq!(f64, *calc, *exemplar, precision),
        " Failed test {} at location {}\n  exemplar: {}\n      calc: {}",
        test,
        idx,
        exemplar,
        calc
    );
}

pub fn comp_vec_f64(
    calc: Vec<f64>,
    exemplar: Vec<f64>,
    precision: F64Margin,
    test: &str,
    idx: &str,
) {
    for i in 0..calc.len() {
        comp_f64(
            &calc[i],
            &exemplar[i],
            precision,
            test,
            &(idx.to_owned() + "[" + i.to_string().as_str() + "]"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gen_complex() {
        let re = 42.4;
        let im = -19.6;
        let mag = 0.435;
        let ang = 69.3;
        let db = 15.6;
        let angdb = -127.3;
        let exemplar = [
            c64(42.4, -19.6),
            c64(0.15376155704397684, 0.40691815341099224),
            c64(-3.65144119629969, -4.793201713570547),
        ];
        let test_ri = gen_complex(re, im, "ri").unwrap();
        let test_ma = gen_complex(mag, ang, "ma").unwrap();
        let test_db = gen_complex(db, angdb, "db").unwrap();

        comp_c64(
            &test_ri,
            &exemplar[0],
            F64Margin::default(),
            "gen_complex()",
            "ri",
        );
        comp_c64(
            &test_ma,
            &exemplar[1],
            F64Margin::default(),
            "gen_complex()",
            "ma",
        );
        comp_c64(
            &test_db,
            &exemplar[2],
            F64Margin::default(),
            "gen_complex()",
            "db",
        );
    }
}
