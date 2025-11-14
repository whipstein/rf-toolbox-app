#![allow(unused)]
use crate::error::Error;
use crate::matching_calculator::bp::{calc_bp1, calc_bp2, calc_bp3, calc_bp4};
use crate::matching_calculator::ell::{
    calc_ell_hp_cl, calc_ell_hp_lc, calc_ell_lp_cl, calc_ell_lp_lc,
};
use ndarray::prelude::*;
use rfkit::prelude::*;
// use crate::matching_calculator::ell_w_q::{
//     calc_hp_ell_cl_w_q, calc_hp_ell_lc_w_q, calc_lp_ell_cl_w_q, calc_lp_ell_lc_w_q,
// };
use crate::matching_calculator::hp::{calc_hp1, calc_hp2};
use crate::matching_calculator::lp::{calc_lp1, calc_lp2};
use crate::matching_calculator::pi::calc_pi;
use crate::matching_calculator::tee::calc_tee;
// use crate::rf_utils::{calc_gamma, calc_rc, calc_z, scale, unscale};
use crate::states::AppState;
use float_cmp::F64Margin;
use num::complex::{c64, Complex64};
use regex::Regex;
use std::f64::consts::PI;
use std::f64::{INFINITY, NAN};
use std::str::FromStr;
use std::sync::Mutex;
use tauri::ipc::Response;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

pub mod bp;
pub mod ell;
// pub mod ell_w_q;
pub mod hp;
pub mod lp;
pub mod pi;
pub mod tee;
pub mod xfmr;

#[tauri::command]
pub async fn start_matching_network_calculator(app: AppHandle) -> tauri::Result<()> {
    let re = Regex::new(r"Matching-Network-Calculator-(?<i>\d+)").unwrap();
    let mut i: usize = 0;

    for key in app.webview_windows().keys() {
        match re.captures(key) {
            Some(val) => {
                if val["i"].parse::<usize>().unwrap() > i {
                    i = val["i"].parse::<usize>().unwrap();
                }
            }
            None => (),
        };
    }

    i += 1;

    WebviewWindowBuilder::new(
        &app,
        format!("Matching-Network-Calculator-{}", i),
        WebviewUrl::App("src/matchingCalculator.html".into()),
    )
    .inner_size(1200.0, 1150.0)
    .build()?;

    Ok(())
}

#[tauri::command]
pub async fn get_matching_network_state(
    app_state_mutex: State<'_, Mutex<AppState>>,
) -> Result<Response, Error> {
    let state = app_state_mutex.lock()?;
    Ok(Response::new(
        serde_json::to_string(&state.matching_network).unwrap(),
    ))
}

// #[derive(serde::Serialize, Default, Debug, PartialEq)]
// pub struct MatchingReturn {
//     pub zs: ComplexReturn,
//     pub zl: ComplexReturn,
//     pub hp1: CCLL,
//     pub hp2: CCLL,
//     pub lp1: CCLL,
//     pub lp2: CCLL,
//     pub bp1: CCLL,
//     pub bp2: CCLL,
//     pub bp3: CCLL,
//     pub bp4: CCLL,
//     pub pi: PiTee,
//     pub tee: PiTee,
//     pub hp_ell_cl: CL,
//     pub hp_ell_cl_w_q: CLQ,
//     pub hp_ell_lc: CL,
//     pub hp_ell_lc_w_q: CLQ,
//     pub lp_ell_cl: CL,
//     pub lp_ell_cl_w_q: CLQ,
//     pub lp_ell_lc: CL,
//     pub lp_ell_lc_w_q: CLQ,
// }

// #[derive(serde::Serialize, Default, Debug, PartialEq)]
// pub struct CCLL {
//     cs: f64,
//     cl: f64,
//     ls: f64,
//     ll: f64,
//     c_scale: String,
//     l_scale: String,
// }

// #[derive(serde::Serialize, Default, Debug, PartialEq)]
// pub struct PiTee {
//     c: f64,
//     cs: f64,
//     cl: f64,
//     l: f64,
//     ls: f64,
//     ll: f64,
//     q: f64,
//     c_scale: String,
//     l_scale: String,
// }

// #[derive(serde::Serialize, Default, Debug, PartialEq)]
// pub struct CL {
//     c: f64,
//     l: f64,
//     q: f64,
//     c_scale: String,
//     l_scale: String,
// }

// #[derive(serde::Serialize, Default, Debug, PartialEq)]
// pub struct CLQ {
//     c: f64,
//     l: f64,
//     q: f64,
//     ind_q: f64,
//     sol: usize,
//     c_scale: String,
//     l_scale: String,
// }

#[tauri::command(rename_all = "snake_case")]
pub async fn calculate_matching_networks(
    rs: f64,
    xs: f64,
    rl: f64,
    xl: f64,
    imp: &str,
    ind_q: f64,
    network_q: f64,
    z0: f64,
    freq: f64,
    f_scale: &str,
    c_scale: &str,
    l_scale: &str,
    z_scale: &str,
    sd: u8,
    state_mutex: State<'_, Mutex<AppState>>,
) -> Result<Response, Error> {
    let mut state = state_mutex.lock()?;

    let cap_scale = Scale::from_str(c_scale).unwrap();
    let ind_scale = Scale::from_str(l_scale).unwrap();
    let freq = FrequencyBuilder::new()
        .freqs_scaled(array![freq], Scale::from_str(f_scale).unwrap())
        .build();
    let (kind, category) = match imp {
        "zri" => (ImpedanceType::Z, ComplexNumberType::ReIm),
        "yri" => (ImpedanceType::Y, ComplexNumberType::ReIm),
        "gma" => (ImpedanceType::Gamma, ComplexNumberType::MagAng),
        "gri" => (ImpedanceType::Gamma, ComplexNumberType::ReIm),
        "rpcp" => (ImpedanceType::Rpcp, ComplexNumberType::ReIm),
        "rscs" => (ImpedanceType::Rscs, ComplexNumberType::ReIm),
        _ => (ImpedanceType::Z, ComplexNumberType::ReIm),
    };
    let mode = ImpedanceMode::from_str(z_scale).unwrap();

    let mut zs = ImpedanceBuilder::new()
        .kind(kind)
        .category(category)
        .mode(mode)
        .x(rs)
        .y(xs)
        .z0(z0)
        .freq(freq.unitval(0))
        .build();
    zs.diff_to_se();
    let mut zl = ImpedanceBuilder::new()
        .kind(kind)
        .category(category)
        .mode(mode)
        .x(rl)
        .y(xl)
        .z0(z0)
        .freq(freq.unitval(0))
        .build();
    zl.diff_to_se();

    // let (zs_init, zl_init) = match imp {
    //     "zri" => (c64(rs, xs), c64(rl, xl)),
    //     "yri" => (1.0 / c64(rs, xs), 1.0 / c64(rl, xl)),
    //     "gma" => (
    //         calc_z(Complex64::from_polar(rs, xs * PI / 180.0), z0),
    //         calc_z(Complex64::from_polar(rl, xl * PI / 180.0), z0),
    //     ),
    //     "gri" => (
    //         calc_z(c64(rs, xs), z0),
    //         calc_z(c64(rl, xl), z0),
    //     ),
    //     "rc" => (
    //         1.0 / c64(1.0 / rs, unscale(xs, &cap_scale) * w),
    //         1.0 / c64(1.0 / rl, unscale(xl, &cap_scale) * w),
    //     ),
    //     _ => (
    //         c64(INFINITY, INFINITY),
    //         c64(INFINITY, INFINITY),
    //     ),
    // };

    // let (zs, zl) = match z_scale {
    //     "diff" => (zs_init / 2.0, zl_init / 2.0),
    //     "se" => (zs_init, zl_init),
    //     _ => (
    //         c64(INFINITY, INFINITY),
    //         c64(INFINITY, INFINITY),
    //     ),
    // };

    // if zs == c64(INFINITY, INFINITY) || zl == c64(INFINITY, INFINITY) {
    //     return Err(Error::InvalidValue("Impedance type not recognized".to_string()));
    // }

    state.matching_network.ell_highpass_cl =
        calc_ell_hp_cl(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    // out.hp_ell_cl_w_q = calc_hp_ell_cl_w_q(&zs, &zl, q, w, &cap_scale, &ind_scale)?;
    state.matching_network.ell_highpass_lc =
        calc_ell_hp_lc(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    // out.hp_ell_lc_w_q = calc_hp_ell_lc_w_q(&zs, &zl, q, w, &cap_scale, &ind_scale)?;
    state.matching_network.ell_lowpass_cl =
        calc_ell_lp_cl(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    // out.lp_ell_cl_w_q = calc_lp_ell_cl_w_q(&zs, &zl, q, w, &cap_scale, &ind_scale)?;
    state.matching_network.ell_lowpass_lc =
        calc_ell_lp_lc(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    // out.lp_ell_lc_w_q = calc_lp_ell_lc_w_q(&zs, &zl, q, w, &cap_scale, &ind_scale)?;
    state.matching_network.pi =
        calc_pi(&zs, &zl, &freq, network_q, &cap_scale, &ind_scale).unwrap();
    state.matching_network.tee =
        calc_tee(&zs, &zl, &freq, network_q, &cap_scale, &ind_scale).unwrap();
    state.matching_network.lp1 = calc_lp1(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    state.matching_network.lp2 = calc_lp2(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    state.matching_network.hp1 = calc_hp1(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    state.matching_network.hp2 = calc_hp2(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    state.matching_network.bp1 = calc_bp1(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    state.matching_network.bp2 = calc_bp2(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    state.matching_network.bp3 = calc_bp3(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    state.matching_network.bp4 = calc_bp4(&zs, &zl, &freq, &cap_scale, &ind_scale).unwrap();
    // out.zs = ComplexReturn {
    //     re: zs.re,
    //     im: zs.im,
    // };
    // out.zl = ComplexReturn {
    //     re: zl.re,
    //     im: zl.im,
    // };

    state.matching_network.rs = rs;
    state.matching_network.xs = xs;
    state.matching_network.rl = rl;
    state.matching_network.xl = xl;
    state.matching_network.zs = zs;
    state.matching_network.zl = zl;
    state.matching_network.z0 = z0;
    state.matching_network.ind_q = ind_q;
    state.matching_network.network_q = network_q;
    state.matching_network.mode = mode;
    state.matching_network.kind = kind;
    state.matching_network.category = category;
    state.matching_network.freq = freq;
    state.matching_network.cap_scale = cap_scale;
    state.matching_network.ind_scale = ind_scale;
    state.matching_network.significant_digits = sd;

    Ok(Response::new(
        serde_json::to_string(&state.matching_network).unwrap(),
    ))
}

// #[tauri::command(rename_all = "snake_case")]
// pub async fn change_impedance(
//     rs: f64,
//     xs: f64,
//     rl: f64,
//     xl: f64,
//     imp_in: &str,
//     imp_out: &str,
//     z0: f64,
//     freq: f64,
//     f_scale: &str,
//     c_scale: &str,
// ) -> Result<Complex2Return, String> {
//     if imp_in == imp_out {
//         return Ok(Complex2Return {
//             src: ComplexReturn { re: rs, im: xs },
//             load: ComplexReturn { re: rl, im: xl },
//         });
//     }

//     let freq_unit = Unit::from_str(f_scale).unwrap();
//     let cap_scale = Unit::from_str(c_scale).unwrap();

//     match imp_in {
//         "zri" => match imp_out {
//             "yri" => {
//                 let ys = c64(rs, xs).inv();
//                 let yl = c64(rl, xl).inv();
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: ys.re,
//                         im: ys.im,
//                     },
//                     load: ComplexReturn {
//                         re: yl.re,
//                         im: yl.im,
//                     },
//                 })
//             }
//             "gma" => {
//                 let gs = calc_gamma(c64(rs, xs), z0);
//                 let gl = calc_gamma(c64(rl, xl), z0);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.norm(),
//                         im: gs.arg() * 180.0 / PI,
//                     },
//                     load: ComplexReturn {
//                         re: gl.norm(),
//                         im: gl.arg() * 180.0 / PI,
//                     },
//                 })
//             }
//             "gri" => {
//                 let gs = calc_gamma(c64(rs, xs), z0);
//                 let gl = calc_gamma(c64(rl, xl), z0);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.re,
//                         im: gs.im,
//                     },
//                     load: ComplexReturn {
//                         re: gl.re,
//                         im: gl.im,
//                     },
//                 })
//             }
//             "rc" => {
//                 let (src_r, src_c) = calc_rc(
//                     c64(rs, xs),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 let (load_r, load_c) = calc_rc(
//                     c64(rl, xl),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: src_r.get_val_scaled(),
//                         im: src_c.get_val_scaled(),
//                     },
//                     load: ComplexReturn {
//                         re: load_r.get_val_scaled(),
//                         im: load_c.get_val_scaled(),
//                     },
//                 })
//             }
//             _ => Err("impedance unit(s) not recognized".to_string()),
//         },
//         "yri" => match imp_out {
//             "zri" => {
//                 let zs = c64(rs, xs).inv();
//                 let zl = c64(rl, xl).inv();
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: zs.re,
//                         im: zs.im,
//                     },
//                     load: ComplexReturn {
//                         re: zl.re,
//                         im: zl.im,
//                     },
//                 })
//             }
//             "gma" => {
//                 let gs = calc_gamma(c64(rs, xs).inv(), z0);
//                 let gl = calc_gamma(c64(rl, xl).inv(), z0);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.norm(),
//                         im: gs.arg() * 180.0 / PI,
//                     },
//                     load: ComplexReturn {
//                         re: gl.norm(),
//                         im: gl.arg() * 180.0 / PI,
//                     },
//                 })
//             }
//             "gri" => {
//                 let gs = calc_gamma(c64(rs, xs).inv(), z0);
//                 let gl = calc_gamma(c64(rl, xl).inv(), z0);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.re,
//                         im: gs.im,
//                     },
//                     load: ComplexReturn {
//                         re: gl.re,
//                         im: gl.im,
//                     },
//                 })
//             }
//             "rc" => {
//                 let (src_r, src_c) = calc_rc(
//                     c64(rs, xs).inv(),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 let (load_r, load_c) = calc_rc(
//                     c64(rl, xl).inv(),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: src_r.get_val_scaled(),
//                         im: src_c.get_val_scaled(),
//                     },
//                     load: ComplexReturn {
//                         re: load_r.get_val_scaled(),
//                         im: load_c.get_val_scaled(),
//                     },
//                 })
//             }
//             _ => Err("impedance unit(s) not recognized".to_string()),
//         },
//         "gma" => match imp_out {
//             "zri" => {
//                 let zs = calc_z(c64(rs, xs), z0);
//                 let zl = calc_z(c64(rl, xl), z0);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: zs.re,
//                         im: zs.im,
//                     },
//                     load: ComplexReturn {
//                         re: zl.re,
//                         im: zl.im,
//                     },
//                 })
//             }
//             "yri" => {
//                 let ys = calc_z(Complex64::from_polar(rs, xs * PI / 180.0), z0).inv();
//                 let yl = calc_z(Complex64::from_polar(rl, xl * PI / 180.0), z0).inv();
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: ys.re,
//                         im: ys.im,
//                     },
//                     load: ComplexReturn {
//                         re: yl.re,
//                         im: yl.im,
//                     },
//                 })
//             }
//             "gri" => {
//                 let gs = Complex64::from_polar(rs, xs * PI / 180.0);
//                 let gl = Complex64::from_polar(rl, xl * PI / 180.0);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.re,
//                         im: gs.im,
//                     },
//                     load: ComplexReturn {
//                         re: gl.re,
//                         im: gl.im,
//                     },
//                 })
//             }
//             "rc" => {
//                 let (src_r, src_c) = calc_rc(
//                     calc_z(c64(rs, xs), z0),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 let (load_r, load_c) = calc_rc(
//                     calc_z(c64(rl, xl), z0),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: src_r.get_val_scaled(),
//                         im: src_c.get_val_scaled(),
//                     },
//                     load: ComplexReturn {
//                         re: load_r.get_val_scaled(),
//                         im: load_c.get_val_scaled(),
//                     },
//                 })
//             }
//             _ => Err("impedance unit(s) not recognized".to_string()),
//         },
//         "gri" => match imp_out {
//             "zri" => {
//                 let zs = calc_z(c64(rs, xs), z0);
//                 let zl = calc_z(c64(rl, xl), z0);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: zs.re,
//                         im: zs.im,
//                     },
//                     load: ComplexReturn {
//                         re: zl.re,
//                         im: zl.im,
//                     },
//                 })
//             }
//             "yri" => {
//                 let ys = calc_z(c64(rs, xs), z0).inv();
//                 let yl = calc_z(c64(rl, xl), z0).inv();
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: ys.re,
//                         im: ys.im,
//                     },
//                     load: ComplexReturn {
//                         re: yl.re,
//                         im: yl.im,
//                     },
//                 })
//             }
//             "gma" => {
//                 let gs = c64(rs, xs);
//                 let gl = c64(rl, xl);
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.norm(),
//                         im: gs.arg() * 180.0 / PI,
//                     },
//                     load: ComplexReturn {
//                         re: gl.norm(),
//                         im: gl.arg() * 180.0 / PI,
//                     },
//                 })
//             }
//             "rc" => {
//                 let (src_r, src_c) = calc_rc(
//                     calc_z(c64(rs, xs), z0),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 let (load_r, load_c) = calc_rc(
//                     calc_z(c64(rl, xl), z0),
//                     &Frequency::new(freq,
//                     &freq_unit),
//                     &Unit::Base,
//                     &cap_scale,
//                 );
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: src_r.get_val_scaled(),
//                         im: src_c.get_val_scaled(),
//                     },
//                     load: ComplexReturn {
//                         re: load_r.get_val_scaled(),
//                         im: load_c.get_val_scaled(),
//                     },
//                 })
//             }
//             _ => Err("impedance unit(s) not recognized".to_string()),
//         },
//         "rc" => match imp_out {
//             "zri" => {
//                 let zs = c64(
//                     1.0 / rs,
//                     unscale(xs, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                 )
//                 .inv();
//                 let zl = c64(
//                     1.0 / rl,
//                     unscale(xl, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                 )
//                 .inv();
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: zs.re,
//                         im: zs.im,
//                     },
//                     load: ComplexReturn {
//                         re: zl.re,
//                         im: zl.im,
//                     },
//                 })
//             }
//             "yri" => {
//                 let ys = c64(
//                     1.0 / rs,
//                     unscale(xs, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                 );
//                 let yl = c64(
//                     1.0 / rl,
//                     unscale(xl, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                 );
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: ys.re,
//                         im: ys.im,
//                     },
//                     load: ComplexReturn {
//                         re: yl.re,
//                         im: yl.im,
//                     },
//                 })
//             }
//             "gma" => {
//                 let gs = calc_gamma(
//                     c64(
//                         1.0 / rs,
//                         unscale(xs, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                     )
//                     .inv(),
//                     z0,
//                 );
//                 let gl = calc_gamma(
//                     c64(
//                         1.0 / rl,
//                         unscale(xl, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                     )
//                     .inv(),
//                     z0,
//                 );
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.norm(),
//                         im: gs.arg() * 180.0 / PI,
//                     },
//                     load: ComplexReturn {
//                         re: gl.norm(),
//                         im: gl.arg() * 180.0 / PI,
//                     },
//                 })
//             }
//             "gri" => {
//                 let gs = calc_gamma(
//                     c64(
//                         1.0 / rs,
//                         unscale(xs, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                     )
//                     .inv(),
//                     z0,
//                 );
//                 let gl = calc_gamma(
//                     c64(
//                         1.0 / rl,
//                         unscale(xl, &cap_scale) * 2.0 * PI * unscale(freq, &freq_unit),
//                     )
//                     .inv(),
//                     z0,
//                 );
//                 Ok(Complex2Return {
//                     src: ComplexReturn {
//                         re: gs.re,
//                         im: gs.im,
//                     },
//                     load: ComplexReturn {
//                         re: gl.re,
//                         im: gl.im,
//                     },
//                 })
//             }
//             _ => Err("impedance unit(s) not recognized".to_string()),
//         },
//         _ => Err("impedance unit(s) not recognized".to_string()),
//     }
// }
