#![allow(unused)]
use crate::types::EllNetwork;
use float_cmp::F64Margin;
use num::complex::Complex;
use rfkit::prelude::*;
use std::f64::consts::PI;
use std::f64::{INFINITY, NAN};
use std::str::FromStr;

// ---CAP---------
//          |
//         IND
//          |
//         GND
pub fn calc_ell_hp_cl(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    c_scale: &Scale,
    l_scale: &Scale,
) -> Result<EllNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut c: f64;
    let mut l: f64;
    let mut q: f64;

    if (zs.re == zl.re) && (zs.im == (-zl.im)) {
        c = 0.0;
        l = 0.0;
        q = zs.im / zs.re;
    } else {
        let qs = zl.im / zl.re;
        let c1 = -1.0 / (w * zs.im);
        let l1 = (1.0 + qs.powi(2)) * zl.im / (w * qs.powi(2));
        let rp = (1.0 + qs.powi(2)) * zl.re;

        if zs.re > rp {
            c = NAN;
            l = NAN;
            q = NAN;
        } else {
            q = ((rp / zs.re - 1.0) as f64).sqrt();
            l = rp / (w * q);
            c = 1.0 / (q * w * zs.re);

            if zs.im != 0.0 {
                if c1 == c {
                    c = INFINITY;
                } else {
                    c *= c1 / (c1 - c);
                }
            }

            if zl.im != 0.0 {
                if l1 == l {
                    l = INFINITY;
                } else {
                    l *= l1 / (l1 - l);
                }
            }

            if (c < 0.0) || (l < 0.0) {
                c = NAN;
                l = NAN;
                q = NAN;
            }
        }
    }

    let mut out = EllNetwork::default();
    if c.is_nan() || c == INFINITY {
        out.c = None
    } else {
        out.c = Some(UnitValBuilder::new().val(c).scale(*c_scale).build());
    }
    if l.is_nan() || l == INFINITY {
        out.l = None
    } else {
        out.l = Some(UnitValBuilder::new().val(l).scale(*l_scale).build());
    }
    out.q = q;

    Ok(out)
}

// --------CAP----
//     |
//    IND
//     |
//    GND
pub fn calc_ell_hp_lc(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    c_scale: &Scale,
    l_scale: &Scale,
) -> Result<EllNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut c: f64;
    let mut l: f64;
    let mut q: f64;

    if (zs.re == zl.re) && (zs.im == (-zl.im)) {
        c = 0.0;
        l = 0.0;
        q = zs.im / zs.re;
    } else {
        let qs = zs.im / zs.re;
        let c1 = -1.0 / (w * zl.im);
        let l1 = (1.0 + qs.powi(2)) * zs.im / (w * qs.powi(2));
        let rp = (1.0 + qs.powi(2)) * zs.re;
        let rs = zl.re + 0.0;

        if rs > rp {
            c = NAN;
            l = NAN;
            q = NAN;
        } else {
            q = ((rp / rs - 1.0) as f64).sqrt();
            l = rp / (w * q);
            c = 1.0 / (q * w * rs);

            if zl.im != 0.0 {
                if c1 == c {
                    c = INFINITY;
                } else {
                    c *= c1 / (c1 - c);
                }
            }

            if zs.im != 0.0 {
                if l1 == l {
                    l = INFINITY;
                } else {
                    l *= l1 / (l1 - l);
                }
            }

            if (c < 0.0) || (l < 0.0) {
                c = NAN;
                l = NAN;
                q = NAN;
            }
        }
    }

    let mut out = EllNetwork::default();
    if c.is_nan() || c == INFINITY {
        out.c = None
    } else {
        out.c = Some(UnitValBuilder::new().val(c).scale(*c_scale).build());
    }
    if l.is_nan() || l == INFINITY {
        out.l = None
    } else {
        out.l = Some(UnitValBuilder::new().val(l).scale(*l_scale).build());
    }
    out.q = q;

    Ok(out)
}

// --------IND----
//     |
//    CAP
//     |
//    GND
pub fn calc_ell_lp_cl(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    c_scale: &Scale,
    l_scale: &Scale,
) -> Result<EllNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut c: f64;
    let mut l: f64;
    let mut q: f64;

    if (zs.re == zl.re) && (zs.im == (-zl.im)) {
        c = 0.0;
        l = 0.0;
        q = zs.im / zs.re;
    } else {
        let qs = -zs.im / zs.re;
        let rp = zs.re * (1.0 + qs.powi(2));

        if zl.re > rp {
            c = NAN;
            l = NAN;
            q = NAN;
        } else {
            q = (rp / zl.re - 1.0).sqrt();
            let cp = q / (rp * w);
            let c1 = qs / (rp * w);
            c = cp - c1;
            let ls = q * zl.re / w;
            let l1 = zl.im / w;
            l = ls - l1;

            if (c < 0.0) || (l < 0.0) {
                c = NAN;
                l = NAN;
                q = NAN;
            }
        }
    }

    let mut out = EllNetwork::default();
    if c.is_nan() || c == INFINITY {
        out.c = None
    } else {
        out.c = Some(UnitValBuilder::new().val(c).scale(*c_scale).build());
    }
    if l.is_nan() || l == INFINITY {
        out.l = None
    } else {
        out.l = Some(UnitValBuilder::new().val(l).scale(*l_scale).build());
    }
    out.q = q;

    Ok(out)
}

// ---IND---------
//          |
//         CAP
//          |
//         GND
pub fn calc_ell_lp_lc(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    c_scale: &Scale,
    l_scale: &Scale,
) -> Result<EllNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut c: f64;
    let mut l: f64;
    let mut q: f64;

    if (zs.re == zl.re) && (zs.im == (-zl.im)) {
        c = 0.0;
        l = 0.0;
        q = zs.im / zs.re;
    } else {
        let qs = -zl.im / zl.re;
        let rp = zl.re * (1.0 + qs.powi(2));

        if zs.re > rp {
            c = NAN;
            l = NAN;
            q = NAN;
        } else {
            q = (rp / zs.re - 1.0).sqrt();
            let cp = q / (rp * w);
            let c1 = qs / (rp * w);
            c = cp - c1;
            let ls = q * zs.re / w;
            let l1 = zs.im / w;
            l = ls - l1;

            if (c < 0.0) || (l < 0.0) {
                c = NAN;
                l = NAN;
                q = NAN;
            }
        }
    }

    let mut out = EllNetwork::default();
    if c.is_nan() || c == INFINITY {
        out.c = None
    } else {
        out.c = Some(UnitValBuilder::new().val(c).scale(*c_scale).build());
    }
    if l.is_nan() || l == INFINITY {
        out.l = None
    } else {
        out.l = Some(UnitValBuilder::new().val(l).scale(*l_scale).build());
    }
    out.q = q;

    Ok(out)
}

#[cfg(test)]
mod matching_calculator_ell_tests {
    use super::*;
    use ndarray::prelude::*;
    use rfkit::util::comp_f64;
    use std::f64::consts::PI;

    mod ell_cl_hp_tests {
        use super::*;

        #[test]
        fn test_calc_ell_cl_hp_1() {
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
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(8.58125245724517, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(69.18681390709257, Scale::Pico)
                        .build(),
                ),
                q: 2.0529004985170953,
            };
            let test = calc_ell_hp_cl(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_hp_cl(1)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_cl_hp_2() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(62.4)
                .im(-14.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(202.3)
                .im(23.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(7.259956731253384, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(84.92166229363517, Scale::Pico)
                        .build(),
                ),
                q: 1.5114976179652644,
            };
            let test = calc_ell_hp_cl(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_hp_cl(2)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_cl_hp_3() {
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
            let exemplar = EllNetwork {
                c: None,
                l: None,
                q: NAN,
            };
            let test = calc_ell_hp_cl(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            assert_eq!(test.c, exemplar.c);
            assert_eq!(test.l, exemplar.l);
            assert!(test.q.is_nan());
        }
    }

    mod ell_lc_hp_tests {
        use super::*;

        #[test]
        fn test_calc_ell_lc_hp_1() {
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
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(8.58125245724517, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(69.18681390709257, Scale::Pico)
                        .build(),
                ),
                q: 2.0529004985170953,
            };
            let test = calc_ell_hp_lc(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_hp_lc(1)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_lc_hp_2() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(202.3)
                .im(23.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(62.4)
                .im(-14.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(7.259956731253384, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(84.92166229363517, Scale::Pico)
                        .build(),
                ),
                q: 1.5114976179652644,
            };
            let test = calc_ell_hp_lc(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_hp_lc(2)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_lc_hp_3() {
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
            let exemplar = EllNetwork {
                c: None,
                l: None,
                q: NAN,
            };
            let test = calc_ell_hp_lc(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            assert_eq!(test.c, exemplar.c);
            assert_eq!(test.l, exemplar.l);
            assert!(test.q.is_nan());
        }
    }

    mod ell_cl_lp_tests {
        use super::*;

        #[test]
        fn test_calc_ell_cl_lp_1() {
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
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(5.906505625073422, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(61.719118523742445, Scale::Pico)
                        .build(),
                ),
                q: 2.0529004985170953,
            };
            let test = calc_ell_lp_cl(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_lp_cl(1)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_cl_lp_2() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(202.3)
                .im(23.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(62.4)
                .im(-14.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(4.591825108066532, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(63.035457356652394, Scale::Pico)
                        .build(),
                ),
                q: 1.5114976179652644,
            };
            let test = calc_ell_lp_cl(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_lp_cl(2)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_cl_lp_3() {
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
            let exemplar = EllNetwork {
                c: None,
                l: None,
                q: NAN,
            };
            let test = calc_ell_lp_cl(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            assert_eq!(test.c, exemplar.c);
            assert_eq!(test.l, exemplar.l);
            assert!(test.q.is_nan());
        }
    }

    mod ell_lc_lp_tests {
        use super::*;

        #[test]
        fn test_calc_ell_lc_lp_1() {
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
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(5.906505625073422, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(61.719118523742445, Scale::Pico)
                        .build(),
                ),
                q: 2.0529004985170953,
            };
            let test = calc_ell_lp_lc(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_lp_lc(1)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_lc_lp_2() {
            let z0 = 50.0;
            let freq = FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build();
            let mut src = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(62.4)
                .im(-14.6)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            let mut load = ImpedanceBuilder::new()
                .kind(ImpedanceType::Z)
                .category(ComplexNumberType::ReIm)
                .mode(ImpedanceMode::Se)
                .re(202.3)
                .im(23.2)
                .z0(z0)
                .freq(freq.unitval(0))
                .build();
            src.diff_to_se();
            load.diff_to_se();
            let c_scale = Scale::Femto;
            let l_scale = Scale::Pico;
            let exemplar = EllNetwork {
                c: Some(
                    UnitValBuilder::new()
                        .val_scaled(4.591825108066532, Scale::Femto)
                        .build(),
                ),
                l: Some(
                    UnitValBuilder::new()
                        .val_scaled(63.035457356652394, Scale::Pico)
                        .build(),
                ),
                q: 1.5114976179652644,
            };
            let test = calc_ell_lp_lc(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            let test_name = "calc_ell_lp_lc(2)";
            comp_f64(
                &test.c.unwrap().val(),
                &exemplar.c.unwrap().val(),
                F64Margin::default(),
                test_name,
                "c",
            );
            assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
            comp_f64(
                &test.l.unwrap().val(),
                &exemplar.l.unwrap().val(),
                F64Margin::default(),
                test_name,
                "l",
            );
            assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
            comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
        }

        #[test]
        fn test_calc_ell_lc_lp_3() {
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
            let exemplar = EllNetwork {
                c: None,
                l: None,
                q: NAN,
            };
            let test = calc_ell_lp_lc(&src, &load, &freq, &c_scale, &l_scale).unwrap();
            assert_eq!(test.c, exemplar.c);
            assert_eq!(test.l, exemplar.l);
            assert!(test.q.is_nan());
        }
    }
}
