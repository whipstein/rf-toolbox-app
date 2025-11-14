#![allow(unused)]
use crate::types::PiTeeNetwork;
use float_cmp::F64Margin;
use num::complex::Complex;
use rfkit::prelude::*;
use std::f64::consts::PI;
use std::f64::{INFINITY, NAN};
use std::str::FromStr;

pub fn calc_pi(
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
                let rv = zs.re.max(zl.re) / (q_tgt.powi(2) + 1.0);

                let qs = -zs.im / zs.re;
                let ql = -zl.im / zl.re;
                let rps = zs.re * (1.0 + qs.powi(2));
                let rpl = zl.re * (1.0 + ql.powi(2));

                //cs-l-cl pi network matching
                let cps = qs / (rps * w);
                let cpl = ql / (rpl * w);
                let mut qx = (rps / rv - 1.0).sqrt();
                cs = qx / (w * rps) - cps;
                let l5 = qx * rv / w;
                qx = (rpl / rv - 1.0).sqrt();
                cl = qx / (w * rpl) - cpl;
                l = l5 + (qx * rv / w);

                //ls-c-ll pi network matching
                qx = (rps / rv - 1.0).sqrt();
                ls = rps / (w * qx);
                if qs != 0.0 {
                    let lps = rps / (qs * w);
                    ls *= lps / (ls - lps);
                }
                let c5 = 1.0 / (w * qx * rv);
                qx = (rpl / rv - 1.0).sqrt();
                ll = rpl / (w * qx);
                if ql != 0.0 {
                    let lpl = rpl / (ql * w);
                    ll *= lpl / (ll - lpl);
                }
                let c1 = 1.0 / (w * qx * rv);
                c = c1 * c5 / (c1 + c5);

                if (c < 0.0) || (ls < 0.0) || (ll < 0.0) {
                    c = NAN;
                    ls = NAN;
                    ll = NAN;
                }
                if (l < 0.0) || (cs < 0.0) || (cl < 0.0) {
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
mod matching_calculator_pi_tests {
    use super::*;
    use ndarray::prelude::*;
    use rfkit::util::comp_f64;
    use std::f64::consts::PI;

    #[test]
    fn test_calc_pi1() {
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
            c: None,
            c_src: Some(
                UnitValBuilder::new()
                    .val_scaled(16.62637373190316, Scale::Femto)
                    .build(),
            ),
            c_load: Some(
                UnitValBuilder::new()
                    .val_scaled(12.08508737222243, Scale::Femto)
                    .build(),
            ),
            l: Some(
                UnitValBuilder::new()
                    .val_scaled(39.704380813877926, Scale::Pico)
                    .build(),
            ),
            l_src: None,
            l_load: None,
            q: 4.32,
        };
        let test = calc_pi(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        let test_name = "calc_pi()";
        assert_eq!(test.c, None);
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
            &test.l.unwrap().val(),
            &exemplar.l.unwrap().val(),
            F64Margin::default(),
            test_name,
            "l",
        );
        assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
        assert_eq!(test.l_src, None);
        assert_eq!(test.l_load, None);
        comp_f64(&test.q, &exemplar.q, F64Margin::default(), "calc_pi()", "q");
    }

    #[test]
    fn test_calc_pi2() {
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
        let test = calc_pi(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        assert_eq!(test.c, None);
        assert_eq!(test.c_src, None);
        assert_eq!(test.c_load, None);
        assert_eq!(test.l, None);
        assert_eq!(test.l_src, None);
        assert_eq!(test.l_load, None);
        assert!(test.q.is_nan());
    }

    #[test]
    fn test_calc_pi3() {
        let z0 = 50.0;
        let freq = FrequencyBuilder::new()
            .freqs_scaled(array![275.0], Scale::Giga)
            .build();
        let mut src = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Se)
            .re(42.4)
            .im(0.0)
            .z0(z0)
            .freq(freq.unitval(0))
            .build();
        let mut load = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Se)
            .re(212.3)
            .im(0.0)
            .z0(z0)
            .freq(freq.unitval(0))
            .build();
        src.diff_to_se();
        load.diff_to_se();
        let q = 3.88;
        let c_scale = Scale::Femto;
        let l_scale = Scale::Pico;
        let exemplar = PiTeeNetwork {
            c: Some(
                UnitValBuilder::new()
                    .val_scaled(8.157016433395613, Scale::Femto)
                    .build(),
            ),
            c_src: Some(
                UnitValBuilder::new()
                    .val_scaled(20.27486954435912, Scale::Femto)
                    .build(),
            ),
            c_load: Some(
                UnitValBuilder::new()
                    .val_scaled(10.57716232084193, Scale::Femto)
                    .build(),
            ),
            l: Some(
                UnitValBuilder::new()
                    .val_scaled(41.06232522178837, Scale::Pico)
                    .build(),
            ),
            l_src: Some(
                UnitValBuilder::new()
                    .val_scaled(16.520257301519933, Scale::Pico)
                    .build(),
            ),
            l_load: Some(
                UnitValBuilder::new()
                    .val_scaled(31.666911357459586, Scale::Pico)
                    .build(),
            ),
            q: 3.88,
        };
        let test = calc_pi(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        let test_name = "calc_pi()";
        comp_f64(
            &test.c.unwrap().val(),
            &exemplar.c.unwrap().val(),
            F64Margin::default(),
            test_name,
            "c",
        );
        comp_f64(
            &test.l_src.unwrap().val(),
            &exemplar.l_src.unwrap().val(),
            F64Margin::default(),
            test_name,
            "l_src",
        );
        comp_f64(
            &test.l_load.unwrap().val(),
            &exemplar.l_load.unwrap().val(),
            F64Margin::default(),
            test_name,
            "l_load",
        );
        comp_f64(
            &test.l.unwrap().val(),
            &exemplar.l.unwrap().val(),
            F64Margin::default(),
            test_name,
            "l",
        );
        comp_f64(
            &test.c_src.unwrap().val(),
            &exemplar.c_src.unwrap().val(),
            F64Margin::default(),
            test_name,
            "c_src",
        );
        comp_f64(
            &test.c_load.unwrap().val(),
            &exemplar.c_load.unwrap().val(),
            F64Margin::default(),
            test_name,
            "c_load",
        );
        comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
    }

    #[test]
    fn test_calc_pi4() {
        let z0 = 50.0;
        let freq = FrequencyBuilder::new()
            .freqs_scaled(array![275.0], Scale::Giga)
            .build();
        let mut src = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Diff)
            .re(42.4)
            .im(-19.6)
            .z0(z0)
            .freq(freq.unitval(0))
            .build();
        let mut load = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Diff)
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
            c: None,
            c_src: Some(
                UnitValBuilder::new()
                    .val_scaled(33.265761746620726, Scale::Femto)
                    .build(),
            ),
            c_load: Some(
                UnitValBuilder::new()
                    .val_scaled(24.181616361268695, Scale::Femto)
                    .build(),
            ),
            l: Some(
                UnitValBuilder::new()
                    .val_scaled(19.852190406938962, Scale::Pico)
                    .build(),
            ),
            l_src: None,
            l_load: None,
            q: 4.32,
        };
        let test = calc_pi(&src, &load, &freq, q, &c_scale, &l_scale).unwrap();
        let test_name = "calc_pi()";
        assert_eq!(test.c, None);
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
            &test.l.unwrap().val(),
            &exemplar.l.unwrap().val(),
            F64Margin::default(),
            test_name,
            "l",
        );
        assert_eq!(test.l.unwrap().unit(), exemplar.l.unwrap().unit());
        assert_eq!(test.l_src, None);
        assert_eq!(test.l_load, None);
        comp_f64(&test.q, &exemplar.q, F64Margin::default(), test_name, "q");
    }
}
