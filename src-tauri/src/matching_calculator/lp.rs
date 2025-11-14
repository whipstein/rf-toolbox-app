#![allow(unused)]
use crate::types::ClclNetwork;
use float_cmp::F64Margin;
use num::complex::Complex;
use rfkit::prelude::*;
use std::f64::consts::PI;
use std::f64::{INFINITY, NAN};
use std::str::FromStr;

// --------IND-------IND--
//     |         |
//    CAP       CAP
//     |         |
//    GND       GND
pub fn calc_lp1(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    c_scale: &Scale,
    l_scale: &Scale,
) -> Result<ClclNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut cs: f64;
    let mut cl: f64;
    let mut ls: f64;
    let mut ll: f64;

    let mut q = -zs.im / zs.re;
    let rp = (1.0 + q.powi(2)) * zs.re;
    let rv = ((rp * zl.re) as f64).sqrt();

    if rp <= rv {
        cs = NAN;
        cl = NAN;
        ls = NAN;
        ll = NAN;
        q = NAN;
    } else {
        let qs = ((rp / rv - 1.0) as f64).sqrt();
        let ql = (rv / zl.re - 1.0).sqrt();
        let cp = q / (w * rp);
        cs = qs / (w * rp) - cp;
        ls = qs * rv / w;
        ll = zl.re * ql / w - zl.im / w;
        cl = ql / (w * rv);

        if (cs < 0.0) || (cl < 0.0) || (ls < 0.0) || (ll < 0.0) {
            cs = NAN;
            cl = NAN;
            ls = NAN;
            ll = NAN;
            q = NAN;
        }
    }

    let mut out = ClclNetwork::default();
    if cs.is_nan() || cs == INFINITY {
        out.c_src = None
    } else {
        out.c_src = Some(UnitValBuilder::new().val(cs).scale(*c_scale).build());
    }
    if cl.is_nan() || cl == INFINITY {
        out.c_load = None
    } else {
        out.c_load = Some(UnitValBuilder::new().val(cl).scale(*c_scale).build());
    }
    if ls.is_nan() || ls == INFINITY {
        out.l_src = None
    } else {
        out.l_src = Some(UnitValBuilder::new().val(ls).scale(*l_scale).build());
    }
    if ll.is_nan() || ll == INFINITY {
        out.l_load = None
    } else {
        out.l_load = Some(UnitValBuilder::new().val(ll).scale(*l_scale).build());
    }
    out.q = q;

    Ok(out)
}

// --IND--------IND-------
//         |         |
//        CAP       CAP
//         |         |
//        GND       GND
pub fn calc_lp2(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    c_scale: &Scale,
    l_scale: &Scale,
) -> Result<ClclNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut cs: f64;
    let mut cl: f64;
    let mut ls: f64;
    let mut ll: f64;

    let mut q = -zl.im / zl.re;
    let rp = (1.0 + q.powi(2)) * zl.re;
    let rv = ((rp * zs.re) as f64).sqrt();
    if rp <= rv {
        cs = NAN;
        cl = NAN;
        ls = NAN;
        ll = NAN;
        q = NAN;
    } else {
        let qs = ((rp / rv - 1.0) as f64).sqrt();
        let ql = (rv / zs.re - 1.0).sqrt();
        let cp = q / (w * rp);
        cs = qs / (w * rp) - cp;
        ls = qs * rv / w;
        ll = zs.re * ql / w - zs.im / w;
        cl = ql / (w * rv);

        if (cs < 0.0) || (cl < 0.0) || (ls < 0.0) || (ll < 0.0) {
            cs = NAN;
            cl = NAN;
            ls = NAN;
            ll = NAN;
            q = NAN;
        }
    }

    let mut out = ClclNetwork::default();
    if cs.is_nan() || cs == INFINITY {
        out.c_src = None
    } else {
        out.c_src = Some(UnitValBuilder::new().val(cs).scale(*c_scale).build());
    }
    if cl.is_nan() || cl == INFINITY {
        out.c_load = None
    } else {
        out.c_load = Some(UnitValBuilder::new().val(cl).scale(*c_scale).build());
    }
    if ls.is_nan() || ls == INFINITY {
        out.l_src = None
    } else {
        out.l_src = Some(UnitValBuilder::new().val(ls).scale(*l_scale).build());
    }
    if ll.is_nan() || ll == INFINITY {
        out.l_load = None
    } else {
        out.l_load = Some(UnitValBuilder::new().val(ll).scale(*l_scale).build());
    }
    out.q = q;

    Ok(out)
}

#[cfg(test)]
mod matching_calculator_lp_tests {
    use super::*;
    use ndarray::prelude::*;
    use rfkit::util::comp_f64;
    use std::f64::consts::PI;

    mod lp1_tests {
        use super::*;

        #[test]
        fn test_calc_lp1_1() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(42.4)
                .im(-19.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(212.3)
                .im(43.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = ClclNetwork {
                c_src: None,
                c_load: None,
                l_src: None,
                l_load: None,
                q: NAN,
            };
            let test = calc_lp1(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            assert_eq!(test.c_src, exemplar.c_src);
            assert_eq!(test.c_load, exemplar.c_load);
            assert_eq!(test.l_src, exemplar.l_src);
            assert_eq!(test.l_load, exemplar.l_load);
            assert!(test.q.is_nan());
        }

        #[test]
        fn test_calc_lp1_2() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(212.3)
                .im(43.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(42.4)
                .im(-19.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = ClclNetwork {
                c_src: Some(
                    UnitValBuilder::new()
                        .val_scaled(3.498285705078592, Scale::Femto)
                        .build(),
                ),
                c_load: Some(
                    UnitValBuilder::new()
                        .val_scaled(6.772022183008002, Scale::Femto)
                        .build(),
                ),
                l_src: Some(
                    UnitValBuilder::new()
                        .val_scaled(63.48256505664435, Scale::Pico)
                        .build(),
                ),
                l_load: Some(
                    UnitValBuilder::new()
                        .val_scaled(39.14388565971301, Scale::Pico)
                        .build(),
                ),
                q: -0.203485633537447,
            };
            let test = calc_lp1(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_lp1()";
            comp_f64(
                &test.c_src.unwrap().val(),
                &exemplar.c_src.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c_src",
            );
            assert_eq!(test.c_src.unwrap().unit(), exemplar.c_src.unwrap().unit());
            comp_f64(
                &test.c_load.unwrap().val(),
                &exemplar.c_load.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c_load",
            );
            assert_eq!(test.c_load.unwrap().unit(), exemplar.c_load.unwrap().unit());
            comp_f64(
                &test.l_src.unwrap().val(),
                &exemplar.l_src.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l_src",
            );
            assert_eq!(test.l_src.unwrap().unit(), exemplar.l_src.unwrap().unit());
            comp_f64(
                &test.l_load.unwrap().val(),
                &exemplar.l_load.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l_load",
            );
            assert_eq!(test.l_load.unwrap().unit(), exemplar.l_load.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }
    }

    mod lp2_tests {
        use super::*;

        #[test]
        fn test_calc_lp2_1() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(42.4)
                .im(-19.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(212.3)
                .im(43.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = ClclNetwork {
                c_src: Some(
                    UnitValBuilder::new()
                        .val_scaled(3.498285705078592, Scale::Femto)
                        .build(),
                ),
                c_load: Some(
                    UnitValBuilder::new()
                        .val_scaled(6.772022183008002, Scale::Femto)
                        .build(),
                ),
                l_src: Some(
                    UnitValBuilder::new()
                        .val_scaled(63.48256505664435, Scale::Pico)
                        .build(),
                ),
                l_load: Some(
                    UnitValBuilder::new()
                        .val_scaled(39.14388565971301, Scale::Pico)
                        .build(),
                ),
                q: -0.203485633537447,
            };
            let test = calc_lp2(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_lp2()";
            comp_f64(
                &test.c_src.unwrap().val(),
                &exemplar.c_src.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c_src",
            );
            assert_eq!(test.c_src.unwrap().unit(), exemplar.c_src.unwrap().unit());
            comp_f64(
                &test.c_load.unwrap().val(),
                &exemplar.c_load.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c_load",
            );
            assert_eq!(test.c_load.unwrap().unit(), exemplar.c_load.unwrap().unit());
            comp_f64(
                &test.l_src.unwrap().val(),
                &exemplar.l_src.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l_src",
            );
            assert_eq!(test.l_src.unwrap().unit(), exemplar.l_src.unwrap().unit());
            comp_f64(
                &test.l_load.unwrap().val(),
                &exemplar.l_load.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l_load",
            );
            assert_eq!(test.l_load.unwrap().unit(), exemplar.l_load.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_lp2_2() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(212.3)
                .im(43.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(42.4)
                .im(-19.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = ClclNetwork {
                c_src: None,
                c_load: None,
                l_src: None,
                l_load: None,
                q: NAN,
            };
            let test = calc_lp2(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            assert_eq!(test.c_src, exemplar.c_src);
            assert_eq!(test.c_load, exemplar.c_load);
            assert_eq!(test.l_src, exemplar.l_src);
            assert_eq!(test.l_load, exemplar.l_load);
            assert!(test.q.is_nan());
        }
    }
}
