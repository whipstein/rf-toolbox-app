#![allow(unused)]
use crate::types::XfmrNetwork;
use float_cmp::F64Margin;
use ndarray::prelude::*;
use num::complex::{c64, Complex64};
use rfkit::prelude::*;
use std::f64::consts::PI;
use std::str::FromStr;

fn calc_xfmr_z(
    freq: Frequency,
    ls: f64,
    km: f64,
    qp: f64,
    qs: f64,
    x: &Array1<MyFloat>,
) -> Array3<MyComplex> {
    let mut z = Array3::<MyComplex>::zeros((freq.npts(), 2, 2));

    let w = freq.w();
    let mut m = Array1::<MyFloat>::zeros(freq.npts());
    let mut n = Array1::<MyFloat>::zeros(freq.npts());
    let mut rp = Array1::<MyFloat>::zeros(freq.npts());
    let mut rs = Array1::<MyFloat>::zeros(freq.npts());
    for i in 0..freq.npts() {
        m[i] = km * (&x[0] * ls).sqrt();
        n[i] = (ls / &x[0]).sqrt();
        rp[i] = w[i] * &x[0] / qp;
        rs[i] = (w[i] * ls / qs).into();
    }

    for i in 0..freq.npts() {
        z[[i, 0, 1]] = MyComplex::from_f64(0.0, -1.0) * &m[i];
        z[[i, 1, 0]] = MyComplex::from_f64(0.0, -1.0) * &m[i];
        z[[i, 0, 0]] = MyComplex::new(rp[i].clone(), w[i] * &x[0]);
        z[[i, 1, 1]] = MyComplex::new(rs[i].clone(), (-w[i] * ls).into());
    }

    z
}

fn calc_err(meas: &Network, model: &Network) -> MyFloat {
    let mut err: f64 = 0.0;
    let meas_s = meas.s();
    let model_s = model.s();
    for i in 0..meas.freq().npts() {
        for port in [(0, 0), (0, 1), (1, 1)].iter() {
            err += ((model_s[[i, port.0, port.1]].re - meas_s[[i, port.0, port.1]].re)
                / meas_s[[i, port.0, port.1]].re)
                .powi(2)
                + ((model_s[[i, port.0, port.1]].im - meas_s[[i, port.0, port.1]].im)
                    / meas_s[[i, port.0, port.1]].im)
                    .powi(2);
        }
    }

    MyFloat::new(err)
}

fn eval_f_simplex(
    x: &Array1<MyFloat>,
    ls: f64,
    km: f64,
    qp: f64,
    qs: f64,
    meas: &Network,
) -> MyFloat {
    let model_z = calc_xfmr_z(meas.freq().clone(), ls, km, qp, qs, x);
    let model_z_c64 = Points::<Complex64>::from_shape_fn(model_z.dim(), |(i, j, k)| {
        model_z[[i, j, k]].clone().into()
    });
    let model = NetworkBuilder::new()
        .freq(meas.freq().clone())
        .z0(meas.z0().clone())
        .z(model_z_c64)
        .build();

    calc_err(meas, &model)
}

// -----          -----
//     |          |
//    IND  -km-  IND
//     |          |
//    GND        GND
pub fn calc_xfmr(
    src: &Impedance,
    load: &Impedance,
    freq: &Frequency,
    km: f64,
    qp: f64,
    qs: f64,
    l_scale: &Scale,
) -> Result<XfmrNetwork, String> {
    let w = freq.w_pt(0);
    let zs = src.z();
    let zl = load.z();

    let mut lp: f64;

    let ls = -(((qs * zl.im.powi(2) + qs * zl.re.powi(2)) * zs.im)
        / ((2.0 * qs * zl.im + 2.0 * zl.re) * zs.im + qs * zl.im.powi(2) + qs * zl.re.powi(2)))
        / w;

    let net = NetworkBuilder::new()
        .freq(freq.clone())
        .z0(array![src.z(), load.z()])
        .s(points![
            Complex64,
            [
                [c64(0.0, 0.0), c64(1.0, 0.0)],
                [c64(1.0, 0.0), c64(0.0, 0.0)]
            ]
        ])
        .build();

    let mut minimizer = rfkit::minimize::myfloat::NelderMeadBounded::new(
        array![MyFloat::new(ls)],
        array![MyFloat::new(1.0 / l_scale.multiplier())],
        array![MyFloat::new(0.0)],
        array![MyFloat::new(200.0 * l_scale.multiplier())],
        move |x: &Array1<MyFloat>| eval_f_simplex(x, ls, km, qp, qs, &net),
    );
    minimizer.minimize(Some(5000));
    let lp = minimizer.x()[0].clone();

    let mut out = XfmrNetwork::default();
    if lp.is_nan() || lp == f64::INFINITY {
        out.lp = None
    } else {
        out.lp = Some(
            UnitValBuilder::new()
                .val(lp.to_f64())
                .scale(*l_scale)
                .build(),
        );
    }
    if ls.is_nan() || ls == f64::INFINITY {
        out.ls = None
    } else {
        out.ls = Some(UnitValBuilder::new().val(ls).scale(*l_scale).build());
    }
    out.km = km;
    out.qp = qp;
    out.qs = qs;

    println!("{:?}", minimizer.final_value());
    println!("{:?}", minimizer.tolerance());
    println!("{:?}", minimizer.iterations());
    Ok(out)
}

#[cfg(test)]
mod matching_calculator_xfmr_tests {
    use super::*;
    use ndarray::prelude::*;
    use rfkit::util::comp_f64;
    use std::f64::consts::PI;

    #[test]
    fn test_calc_xfmr() {
        let z0 = 50.0;
        let freq = FrequencyBuilder::new()
            .freqs_scaled(array![275.0], Scale::Giga)
            .build();
        let src = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Se)
            .re(42.4)
            .im(-19.6)
            .z0(z0)
            .freq(freq.unitval(0))
            .build();
        let load = ImpedanceBuilder::new()
            .kind(ImpedanceType::Z)
            .category(ComplexNumberType::ReIm)
            .mode(ImpedanceMode::Se)
            .re(212.3)
            .im(-43.2)
            .z0(z0)
            .freq(freq.unitval(0))
            .build();
        let l_scale = Scale::Pico;
        let km = 0.4;
        let qp = 25.0;
        let qs = 15.0;
        let exemplar = XfmrNetwork {
            lp: Some(
                UnitValBuilder::new()
                    .val_scaled(3.498285705078592, Scale::Pico)
                    .build(),
            ),
            ls: Some(
                UnitValBuilder::new()
                    .val_scaled(6.772022183008002, Scale::Pico)
                    .build(),
            ),
            km: km,
            qp: qp,
            qs: qs,
        };
        let test = calc_xfmr(&src, &load, &freq, km, qp, qs, &l_scale).unwrap();
        let test_name = "calc_xfmr()";
        comp_f64(
            &test.lp.unwrap().val(),
            &exemplar.lp.unwrap().val(),
            F64Margin::default(),
            test_name,
            "lp",
        );
        assert_eq!(test.lp.unwrap().scale(), exemplar.lp.unwrap().scale());
        comp_f64(
            &test.ls.unwrap().val(),
            &exemplar.ls.unwrap().val(),
            F64Margin::default(),
            test_name,
            "ls",
        );
        assert_eq!(test.ls.unwrap().scale(), exemplar.ls.unwrap().scale());
        comp_f64(
            &test.km,
            &exemplar.km,
            F64Margin::default(),
            test_name,
            "km",
        );
        comp_f64(
            &test.qp,
            &exemplar.qp,
            F64Margin::default(),
            test_name,
            "qp",
        );
        comp_f64(
            &test.qs,
            &exemplar.qs,
            F64Margin::default(),
            test_name,
            "qs",
        );
    }
}
