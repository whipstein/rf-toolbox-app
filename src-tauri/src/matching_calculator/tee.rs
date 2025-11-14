#![allow(unused)]
use crate::types::PiTeeNetwork;
use float_cmp::F64Margin;
use num::complex::Complex;
use rfkit::prelude::*;
use std::f64::consts::PI;
use std::f64::{INFINITY, NAN};
use std::str::FromStr;

pub fn calc_tee(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    q_tgt: f64,
    c_scale: &Scale,
    l_scale: &Scale,
) -> Result<PiTeeNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut c: f64;
    let mut cs: f64;
    let mut cl: f64;
    let mut l: f64;
    let mut ls: f64;
    let mut ll: f64;
    let mut q = q_tgt;

    if q_tgt < 0.0 {
        c = NAN;
        cs = NAN;
        cl = NAN;
        l = NAN;
        ls = NAN;
        ll = NAN;
        q = NAN;
    } else {
        if (q_tgt == 0.0) && (zs.re == zl.re) {
            cs = 0.0;
            cl = 0.0;
            l = 0.0;
            ls = 0.0;
            ll = 0.0;
            c = 0.0;
            q = 0.0;
        } else {
            if q_tgt < (zs.re.max(zl.re) / zs.re.min(zl.re) - 1.0).sqrt() {
                c = NAN;
                cs = NAN;
                cl = NAN;
                l = NAN;
                ls = NAN;
                ll = NAN;
                q = NAN;
            } else {
                let rv = zs.re.min(zl.re) * (q_tgt.powi(2) + 1.0);

                let mut qx = (rv / zs.re - 1.0).sqrt();
                cs = 1.0 / (w * zs.re * qx);
                if zs.im != 0.0 {
                    if cs == -1.0 / (w * zs.im) {
                        cs = INFINITY;
                    } else {
                        cs *= -1.0 / (w * zs.im) / (cs + 1.0 / (w * zs.im));
                    }
                }

                let l5 = rv / (w * qx);
                qx = (rv / zl.re - 1.0).sqrt();
                cl = 1.0 / (w * zl.re * qx);
                if zl.im != 0.0 {
                    if cl == -1.0 / (w * zs.im) {
                        cl = INFINITY;
                    } else {
                        cl *= -1.0 / (w * zs.im) / (cl + 1.0 / (w * zs.im));
                    }
                }

                let l1 = rv / (w * qx);
                l = l1 * l5 / (l1 + l5);

                qx = (rv / zs.re - 1.0).sqrt();
                ls = qx * zs.re / w - zs.im / w;
                let c5 = qx / (w * rv);
                qx = (rv / zl.re - 1.0).sqrt();
                ll = qx * zl.re / w - zl.im / w;
                c = c5 + (qx / (w * rv));

                if (c < 0.0) || (ls < 0.0) || (ll < 0.0) {
                    c = NAN;
                    ls = NAN;
                    ll = NAN;
                }
                if (l < 0.0) || (cs < 0.0) || (cl < 0.0) || (cs == INFINITY) || (cl == INFINITY) {
                    l = NAN;
                    cs = NAN;
                    cl = NAN;
                }
            }
        }
    }

    let mut out = PiTeeNetwork::default();
    if cs.is_nan() || cs == INFINITY {
        out.c_src = None
    } else {
        out.c_src = Some(UnitValBuilder::new().val(cs).scale(*c_scale).build());
    }
    if l.is_nan() || l == INFINITY {
        out.l = None
    } else {
        out.l = Some(UnitValBuilder::new().val(l).scale(*l_scale).build());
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
    if c.is_nan() || c == INFINITY {
        out.c = None
    } else {
        out.c = Some(UnitValBuilder::new().val(c).scale(*c_scale).build());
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
mod matching_calculator_tee_tests {
    use super::*;
    use ndarray::prelude::*;
    use rfkit::util::comp_f64;
    use std::f64::consts::PI;

    #[test]
    fn test_calc_tee_1() {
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
        let q = 4.32;
        let c_scale = Scale::Femto;
        let l_scale = Scale::Pico;
        let exemplar = PiTeeNetwork {
            c: Some(
                UnitValBuilder::new()
                    .val_scaled(4.186603177852454, Scale::Femto)
                    .build(),
            ),
            c_src: None,
            c_load: None,
            l: None,
            l_src: Some(
                UnitValBuilder::new()
                    .val_scaled(117.35101636675431, Scale::Pico)
                    .build(),
            ),
            l_load: Some(
                UnitValBuilder::new()
                    .val_scaled(185.20322518485523, Scale::Pico)
                    .build(),
            ),
            q: 4.32,
        };
        let test = calc_tee(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        let test_name = "calc_tee()";
        comp_f64(
            &test.c.unwrap().val(),
            &exemplar.c.unwrap().val(),
            F64Margin::default(),
            test_name,
            "c",
        );
        assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
        assert_eq!(test.c_src, None);
        assert_eq!(test.c_load, None);
        assert_eq!(test.l, None);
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
    fn test_calc_tee_2() {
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
        let q = 1.99;
        let c_scale = Scale::Femto;
        let l_scale = Scale::Pico;
        let exemplar = PiTeeNetwork {
            c: None,
            c_src: None,
            c_load: None,
            l: None,
            l_src: None,
            l_load: None,
            q: NAN,
        };
        let test = calc_tee(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        assert_eq!(test.c, None);
        assert_eq!(test.c_src, None);
        assert_eq!(test.c_load, None);
        assert_eq!(test.l, None);
        assert_eq!(test.l_src, None);
        assert_eq!(test.l_load, None);
        assert!(test.q.is_nan());
    }

    #[test]
    fn test_calc_tee_3() {
        let z0 = 50.0;
        let freq = FrequencyBuilder::new()
            .freqs_scaled(array![275.0], Scale::Giga)
            .build();
        let mut src = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Se)
            .re(212.3)
            .im(-363.20820041403255)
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
        let q = 4.32;
        let c_scale = Scale::Femto;
        let l_scale = Scale::Pico;
        let exemplar = PiTeeNetwork {
            c: Some(
                UnitValBuilder::new()
                    .val_scaled(4.186603177852454, Scale::Femto)
                    .build(),
            ),
            c_src: None,
            c_load: None,
            l: None,
            l_src: Some(
                UnitValBuilder::new()
                    .val_scaled(420.4100397629459, Scale::Pico)
                    .build(),
            ),
            l_load: Some(
                UnitValBuilder::new()
                    .val_scaled(117.35101636675431, Scale::Pico)
                    .build(),
            ),
            q: 4.32,
        };
        let test = calc_tee(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        let test_name = "calc_tee()";
        comp_f64(
            &test.c.unwrap().val(),
            &exemplar.c.unwrap().val(),
            F64Margin::default(),
            test_name,
            "c",
        );
        assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
        assert_eq!(test.c_src, None);
        assert_eq!(test.c_load, None);
        assert_eq!(test.l, None);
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
    fn test_calc_tee_4() {
        let z0 = 50.0;
        let freq = FrequencyBuilder::new()
            .freqs_scaled(array![275.0], Scale::Giga)
            .build();
        let mut src = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Se)
            .re(212.3)
            .im(-183.168)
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
        let q = 4.32;
        let c_scale = Scale::Femto;
        let l_scale = Scale::Pico;
        let exemplar = PiTeeNetwork {
            c: Some(
                UnitValBuilder::new()
                    .val_scaled(4.186603177852454, Scale::Femto)
                    .build(),
            ),
            c_src: None,
            c_load: None,
            l: None,
            l_src: Some(
                UnitValBuilder::new()
                    .val_scaled(316.2126293951322, Scale::Pico)
                    .build(),
            ),
            l_load: Some(
                UnitValBuilder::new()
                    .val_scaled(117.35101636675431, Scale::Pico)
                    .build(),
            ),
            q: 4.32,
        };
        let test = calc_tee(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        let test_name = "calc_tee()";
        comp_f64(
            &test.c.unwrap().val(),
            &exemplar.c.unwrap().val(),
            F64Margin::default(),
            test_name,
            "c",
        );
        assert_eq!(test.c.unwrap().unit(), exemplar.c.unwrap().unit());
        assert_eq!(test.c_src, None);
        assert_eq!(test.c_load, None);
        assert_eq!(test.l, None);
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
