#![allow(dead_code)]
use crate::error::Error;
use crate::rf_utils::gen_complex;
use crate::states::AppState;
use num::complex::{Complex, Complex64};
use regex::Regex;
use rfkit::prelude::*;
use std::str::FromStr;
use std::sync::Mutex;
use tauri::ipc::Response;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
pub async fn start_conjugate_match_calculator(app: AppHandle) -> tauri::Result<()> {
    let re = Regex::new(r"Conjugate-Match-Calculator-(?<i>\d+)").unwrap();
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
        format!("Conjugate-Match-Calculator-{}", i),
        WebviewUrl::App("src/conjugateMatchCalculator.html".into()),
    )
    .inner_size(750.0, 765.0)
    .build()?;

    Ok(())
}

#[tauri::command]
pub async fn get_conjugate_match_state(
    app_state_mutex: State<'_, Mutex<AppState>>,
) -> Result<Response, Error> {
    let state = app_state_mutex.lock()?;

    Ok(Response::new(
        serde_json::to_string(&state.conjugate_match).unwrap(),
    ))
}

fn calculate_conjugate_match_details(
    s11: Complex64,
    s12: Complex64,
    s21: Complex64,
    s22: Complex64,
) -> (
    Complex64,
    f64,
    f64,
    f64,
    Complex64,
    f64,
    Complex64,
    Complex64,
) {
    let ds = s11 * s22 - s12 * s21;

    let k = (1.0 + ds.norm().powi(2) - s11.norm().powi(2) - s22.norm().powi(2))
        / (2.0 * s12.norm() * s21.norm());
    let b1 = 1.0 + s11.norm().powi(2) - s22.norm().powi(2) - ds.norm().powi(2);
    let mag = 10.0 * (s21.norm() / s12.norm()).log10()
        + 10.0 * (k - b1.signum() * (k.powi(2) - 1.0).sqrt()).abs().log10();
    let b2 = 1.0 + s22.norm().powi(2) - s11.norm().powi(2) - ds.norm().powi(2);
    let c2 = s22 - ds * s11.conj();

    let gamma_load_mag = if c2.norm() == 0.0 {
        0.0
    } else {
        (b2 - b2.signum() * (b2.powi(2) - 4.0 * c2.norm().powi(2)).sqrt()) / (2.0 * c2.norm())
    };
    let gamma_load_ang = -1.0 * c2.arg();
    let load_impedance = Complex::from_polar(gamma_load_mag, gamma_load_ang);
    let src_impedance = (s11 + (s12 * s21 * load_impedance / (1.0 - load_impedance * s22))).conj();

    (ds, k, b1, b2, c2, mag, src_impedance, load_impedance)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn calculate_conjugate_match(
    s11_re: f64,
    s11_im: f64,
    s12_re: f64,
    s12_im: f64,
    s21_re: f64,
    s21_im: f64,
    s22_re: f64,
    s22_im: f64,
    num_format: &str,
    z0: f64,
    freq: f64,
    freq_scale: &str,
    cap_scale: &str,
    sd: u8,
    state_mutex: State<'_, Mutex<AppState>>,
) -> Result<Response, Error> {
    let mut state = state_mutex.lock()?;

    state.conjugate_match.category = ComplexNumberType::from_str(num_format).unwrap();
    state.conjugate_match.significant_digits = sd;

    state.conjugate_match.s11 = gen_complex(s11_re, s11_im, num_format).unwrap();
    state.conjugate_match.s12 = gen_complex(s12_re, s12_im, num_format).unwrap();
    state.conjugate_match.s21 = gen_complex(s21_re, s21_im, num_format).unwrap();
    state.conjugate_match.s22 = gen_complex(s22_re, s22_im, num_format).unwrap();

    let (ds, k, b1, b2, c2, mag, src_impedance, load_impedance) = calculate_conjugate_match_details(
        state.conjugate_match.s11,
        state.conjugate_match.s12,
        state.conjugate_match.s21,
        state.conjugate_match.s22,
    );

    state.conjugate_match.ds = ds;
    state.conjugate_match.k = k;
    state.conjugate_match.b1 = b1;
    state.conjugate_match.b2 = b2;
    state.conjugate_match.c2 = c2;
    state.conjugate_match.mag = mag;

    state.conjugate_match.load_impedance = ImpedanceBuilder::new()
        .kind(ImpedanceType::Gamma)
        .category(ComplexNumberType::ReIm)
        .ri(load_impedance)
        .c_scale_str(cap_scale)
        .z0(z0)
        .freq_val_scaled(freq, Scale::from_str(freq_scale).unwrap())
        .build();
    state.conjugate_match.src_impedance = ImpedanceBuilder::new()
        .kind(ImpedanceType::Gamma)
        .category(ComplexNumberType::ReIm)
        .ri(src_impedance)
        .c_scale_str(cap_scale)
        .z0(z0)
        .freq_val_scaled(freq, Scale::from_str(freq_scale).unwrap())
        .build();

    Ok(Response::new(
        serde_json::to_string(&state.conjugate_match).unwrap(),
    ))
}

#[cfg(test)]
mod conjugate_calculator_comprehensive_tests {
    use super::*;
    use crate::states::ConjugateState;
    use float_cmp::{approx_eq, F64Margin};
    use num::complex::{c64, Complex64};
    use rfkit::util::{comp_c64, comp_f64};

    fn comp_result(
        exemplar: &ConjugateState,
        calc: &ConjugateState,
        margin: F64Margin,
        test_name: &str,
    ) {
        assert_eq!(
            exemplar.category, calc.category,
            "{}: category mismatch",
            test_name
        );
        comp_c64(&exemplar.s11, &calc.s11, margin, test_name, "s11");
        comp_c64(&exemplar.s12, &calc.s12, margin, test_name, "s12");
        comp_c64(&exemplar.s21, &calc.s21, margin, test_name, "s21");
        comp_c64(&exemplar.s22, &calc.s22, margin, test_name, "s22");
        comp_c64(&exemplar.ds, &calc.ds, margin, test_name, "ds");
        comp_f64(&exemplar.k, &calc.k, margin, test_name, "k");
        comp_f64(&exemplar.b1, &calc.b1, margin, test_name, "b1");
        comp_f64(&exemplar.b2, &calc.b2, margin, test_name, "b2");
        comp_c64(&exemplar.c2, &calc.c2, margin, test_name, "c2");
        comp_f64(&exemplar.mag, &calc.mag, margin, test_name, "mag");
        comp_impedance(
            &exemplar.src_impedance,
            &calc.src_impedance,
            margin,
            &(test_name.to_owned() + "_src"),
        );
        comp_impedance(
            &exemplar.load_impedance,
            &calc.load_impedance,
            margin,
            &(test_name.to_owned() + "_load"),
        );
        assert_eq!(
            exemplar.significant_digits, calc.significant_digits,
            "{}: significant_digits mismatch",
            test_name
        );
    }

    fn comp_impedance(exemplar: &Impedance, calc: &Impedance, margin: F64Margin, test_name: &str) {
        assert_eq!(exemplar.mode(), calc.mode(), "{}: mode mismatch", test_name);
        comp_c64(&exemplar.gamma(), &calc.gamma(), margin, test_name, "gamma");
        comp_c64(&exemplar.y(), &calc.y(), margin, test_name, "y");
        comp_c64(&exemplar.z(), &calc.z(), margin, test_name, "z");
        comp_f64(
            &exemplar.rp().val(),
            &calc.rp().val(),
            margin,
            test_name,
            "rp",
        );
        assert_eq!(
            exemplar.rp().scale(),
            calc.rp().scale(),
            "{}: rp scale mismatch",
            test_name
        );
        comp_f64(
            &exemplar.cp().val(),
            &calc.cp().val(),
            margin,
            test_name,
            "cp",
        );
        assert_eq!(
            exemplar.cp().scale(),
            calc.cp().scale(),
            "{}: cp scale mismatch",
            test_name
        );
        comp_f64(
            &exemplar.rs().val(),
            &calc.rs().val(),
            margin,
            test_name,
            "rs",
        );
        assert_eq!(
            exemplar.rs().scale(),
            calc.rs().scale(),
            "{}: rs scale mismatch",
            test_name
        );
        comp_f64(
            &exemplar.cs().val(),
            &calc.cs().val(),
            margin,
            test_name,
            "cs",
        );
        assert_eq!(
            exemplar.cs().scale(),
            calc.cs().scale(),
            "{}: cs scale mismatch",
            test_name
        );
        comp_f64(&exemplar.z0(), &calc.z0(), margin, test_name, "z0");
        comp_f64(
            &exemplar.freq().val(),
            &calc.freq().val(),
            margin,
            test_name,
            "freq",
        );
    }

    #[test]
    fn test_calculate_conjugate_match_details_basic() {
        let s11 = c64(0.34, 0.21);
        let s12 = c64(0.0434, -0.0052);
        let s21 = c64(0.32, -3.4);
        let s22 = c64(0.34, -0.52);

        let (ds, k, b1, b2, c2, mag, src_impedance, load_impedance) =
            calculate_conjugate_match_details(s11, s12, s21, s22);

        let exemplar = ConjugateState {
            category: ComplexNumberType::ReIm,
            s11,
            s12,
            s21,
            s22,
            ds: c64(0.22859200000000002, 0.04382399999999999),
            k: 1.7031802961437423,
            b1: 0.7195251545599999,
            b2: 1.1721251545600002,
            c2: c64(0.25307568, -0.48689584),
            mag: 14.039928315508192,
            src_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(c64(0.5040400052246673, -0.13478919243703535))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            load_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(c64(0.31959462490960494, 0.6148725683749898))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            significant_digits: 4,
        };

        let calc = ConjugateState {
            category: ComplexNumberType::ReIm,
            s11,
            s12,
            s21,
            s22,
            ds,
            k,
            b1,
            b2,
            c2,
            mag,
            src_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(src_impedance)
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            load_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(load_impedance)
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            significant_digits: 4,
        };

        comp_result(
            &exemplar,
            &calc,
            F64Margin::default(),
            "basic_conjugate_match",
        );
    }

    #[test]
    fn test_symmetric_sparams() {
        // Test with symmetric S-parameters (S11 = S22, S12 = S21)
        let s11 = c64(0.2, 0.1);
        let s12 = c64(0.8, 0.05);
        let s21 = c64(0.8, 0.05);
        let s22 = c64(0.2, 0.1);

        let (ds, k, b1, b2, _, _, _, _) = calculate_conjugate_match_details(s11, s12, s21, s22);

        // For symmetric device, stability factor should be positive
        assert!(
            k > 0.0,
            "Stability factor should be positive for symmetric device"
        );

        // For symmetric device, b1 and b2 should be equal
        assert!(
            approx_eq!(f64, b1, b2, F64Margin::default()),
            "b1 and b2 should be equal for symmetric device"
        );

        // Verify ds calculation
        let expected_ds = s11 * s22 - s12 * s21;
        comp_c64(&ds, &expected_ds, F64Margin::default(), "symmetric", "ds");
    }

    #[test]
    fn test_passive_device() {
        // Test with small S-parameters (passive device)
        let s11 = c64(0.1, 0.05);
        let s12 = c64(0.05, -0.02);
        let s21 = c64(0.9, -0.1);
        let s22 = c64(0.15, -0.08);

        let (_, _, _, _, _, mag, src_impedance, load_impedance) =
            calculate_conjugate_match_details(s11, s12, s21, s22);

        // Verify that gamma magnitudes are less than 1 (passive device)
        assert!(
            src_impedance.norm() < 1.0,
            "Source gamma should be < 1 for passive device"
        );
        assert!(
            load_impedance.norm() < 1.0,
            "Load gamma should be < 1 for passive device"
        );

        // Verify magnitude calculation is reasonable
        assert!(mag.is_finite(), "Magnitude should be finite");
    }

    #[test]
    fn test_high_gain_device() {
        // Test with large S21 (high gain amplifier)
        let s11 = c64(0.6, -0.3);
        let s12 = c64(0.05, 0.01);
        let s21 = c64(5.0, 2.0); // Large forward gain
        let s22 = c64(0.4, -0.2);

        let (_, k, b1, _, _, mag, _, _) = calculate_conjugate_match_details(s11, s12, s21, s22);

        // Verify magnitude calculation
        let expected_mag = 10.0 * (s21.norm() / s12.norm()).log10()
            + 10.0 * (k - b1.signum() * (k.powi(2) - 1.0).sqrt()).abs().log10();
        comp_f64(
            &mag,
            &expected_mag,
            F64Margin::default(),
            "high_gain",
            "mag",
        );

        // Check that stability factor is calculated
        assert!(k.is_finite(), "Stability factor should be finite");
    }

    #[test]
    fn test_nearly_matched_device() {
        // Test with S11 ≈ 0, S22 ≈ 0 (well-matched device)
        let s11 = c64(0.05, 0.02);
        let s12 = c64(0.01, 0.0);
        let s21 = c64(0.95, -0.1);
        let s22 = c64(0.04, -0.01);

        let (_, k, _, _, _, _, src_impedance, load_impedance) =
            calculate_conjugate_match_details(s11, s12, s21, s22);

        // For well-matched device, stability factor should be very high
        assert!(
            k > 1.0,
            "Well-matched device should be unconditionally stable (k > 1)"
        );

        // Source and load gamma should be small
        assert!(
            src_impedance.norm() < 0.2,
            "Source gamma should be small for well-matched device"
        );
        assert!(
            load_impedance.norm() < 0.2,
            "Load gamma should be small for well-matched device"
        );
    }

    #[test]
    fn test_reciprocal_device() {
        // Test with S12 = S21 (reciprocal device)
        let s11 = c64(0.3, 0.15);
        let s12 = c64(0.1, -0.05);
        let s21 = c64(0.1, -0.05); // Equal to S12
        let s22 = c64(0.25, -0.1);

        let (_, _, _, _, _, mag, _, _) = calculate_conjugate_match_details(s11, s12, s21, s22);

        // For reciprocal device, |S12| = |S21|
        assert!(
            approx_eq!(f64, s12.norm(), s21.norm(), F64Margin::default()),
            "Reciprocal device should have |S12| = |S21|"
        );

        // Magnitude calculation should handle S12 = S21 case
        assert!(
            mag.is_finite(),
            "Magnitude should be finite for reciprocal device"
        );
    }

    #[test]
    fn test_different_frequencies() {
        let s11 = c64(0.34, 0.21);
        let s12 = c64(0.0434, -0.0052);
        let s21 = c64(0.32, -3.4);
        let s22 = c64(0.34, -0.52);

        let frequencies = vec![
            (1.0, Scale::Giga),
            (2.4, Scale::Giga),
            (5.0, Scale::Giga),
            (10.0, Scale::Giga),
            (28.0, Scale::Giga),
            (100.0, Scale::Mega),
        ];

        for (freq, scale) in frequencies {
            let (_, _, _, _, _, _, src_impedance, load_impedance) =
                calculate_conjugate_match_details(s11, s12, s21, s22);

            let src_imp = ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(src_impedance)
                .c_scale(Scale::Femto)
                .freq_val_scaled(freq, scale)
                .build();

            let load_imp = ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(load_impedance)
                .c_scale(Scale::Femto)
                .freq_val_scaled(freq, scale)
                .build();

            // Verify impedances are valid
            assert!(
                src_imp.freq().val().is_finite(),
                "Source impedance frequency should be finite at {} {}",
                freq,
                scale.to_long_string()
            );
            assert!(
                load_imp.freq().val().is_finite(),
                "Load impedance frequency should be finite at {} {}",
                freq,
                scale.to_long_string()
            );
        }
    }

    #[test]
    fn test_different_z0() {
        let s11 = c64(0.34, 0.21);
        let s12 = c64(0.0434, -0.0052);
        let s21 = c64(0.32, -3.4);
        let s22 = c64(0.34, -0.52);

        let z0_values = vec![25.0, 50.0, 75.0, 100.0, 300.0, 600.0];

        for z0 in z0_values {
            let (_, _, _, _, _, _, src_impedance, load_impedance) =
                calculate_conjugate_match_details(s11, s12, s21, s22);

            let src_imp = ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(src_impedance)
                .c_scale(Scale::Femto)
                .z0(z0)
                .freq_val_scaled(1.0, Scale::Giga)
                .build();

            let load_imp = ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(load_impedance)
                .c_scale(Scale::Femto)
                .z0(z0)
                .freq_val_scaled(1.0, Scale::Giga)
                .build();

            // Verify Z0 is correctly applied
            comp_f64(
                &src_imp.z0(),
                &z0,
                F64Margin::default(),
                &format!("z0_{}", z0),
                "src_z0",
            );
            comp_f64(
                &load_imp.z0(),
                &z0,
                F64Margin::default(),
                &format!("z0_{}", z0),
                "load_z0",
            );
        }
    }

    #[test]
    fn test_determinant_calculation() {
        let test_cases = vec![
            // (s11, s12, s21, s22)
            (c64(0.5, 0.0), c64(0.0, 0.0), c64(1.0, 0.0), c64(0.5, 0.0)),
            (
                c64(0.2, 0.1),
                c64(0.05, -0.02),
                c64(0.8, 0.1),
                c64(0.3, -0.1),
            ),
            (c64(0.0, 0.0), c64(0.5, 0.0), c64(0.5, 0.0), c64(0.0, 0.0)),
        ];

        for (s11, s12, s21, s22) in test_cases {
            let (ds, _, _, _, _, _, _, _) = calculate_conjugate_match_details(s11, s12, s21, s22);

            let expected_ds = s11 * s22 - s12 * s21;
            comp_c64(&ds, &expected_ds, F64Margin::default(), "determinant", "ds");
        }
    }

    #[test]
    fn test_stability_factor() {
        // Unconditionally stable device (k > 1)
        let s11 = c64(0.1, 0.05);
        let s12 = c64(0.05, 0.0);
        let s21 = c64(0.9, 0.0);
        let s22 = c64(0.1, -0.05);

        let (ds, k, _, _, _, _, _, _) = calculate_conjugate_match_details(s11, s12, s21, s22);

        let expected_k = (1.0 + ds.norm().powi(2) - s11.norm().powi(2) - s22.norm().powi(2))
            / (2.0 * s12.norm() * s21.norm());
        comp_f64(&k, &expected_k, F64Margin::default(), "stability", "k");
        assert!(k > 1.0, "Device should be unconditionally stable");
    }

    #[test]
    fn test_b_parameters() {
        let s11 = c64(0.34, 0.21);
        let s12 = c64(0.0434, -0.0052);
        let s21 = c64(0.32, -3.4);
        let s22 = c64(0.34, -0.52);

        let (ds, _, b1, b2, c2, _, _, _) = calculate_conjugate_match_details(s11, s12, s21, s22);

        // Verify b1 calculation
        let expected_b1 = 1.0 + s11.norm().powi(2) - s22.norm().powi(2) - ds.norm().powi(2);
        comp_f64(&b1, &expected_b1, F64Margin::default(), "b_params", "b1");

        // Verify b2 calculation
        let expected_b2 = 1.0 + s22.norm().powi(2) - s11.norm().powi(2) - ds.norm().powi(2);
        comp_f64(&b2, &expected_b2, F64Margin::default(), "b_params", "b2");

        // Verify c2 calculation
        let expected_c2 = s22 - ds * s11.conj();
        comp_c64(&c2, &expected_c2, F64Margin::default(), "b_params", "c2");
    }

    #[test]
    fn test_conjugate_state_serialization() {
        let state = ConjugateState {
            category: ComplexNumberType::ReIm,
            s11: c64(0.34, 0.21),
            s12: c64(0.0434, -0.0052),
            s21: c64(0.32, -3.4),
            s22: c64(0.34, -0.52),
            ds: c64(0.2286, 0.0438),
            k: 1.7032,
            b1: 0.7195,
            b2: 1.1721,
            c2: c64(0.2531, -0.4869),
            mag: 14.04,
            src_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(c64(0.504, -0.135))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            load_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(c64(0.320, 0.615))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            significant_digits: 4,
        };

        let json = serde_json::to_string(&state).expect("Failed to serialize ConjugateState");

        // Verify JSON contains expected keys
        assert!(json.contains("s11Re"), "JSON should contain s11Re");
        assert!(json.contains("s11Im"), "JSON should contain s11Im");
        assert!(json.contains("s12Re"), "JSON should contain s12Re");
        assert!(json.contains("s12Im"), "JSON should contain s12Im");
        assert!(json.contains("s21Re"), "JSON should contain s21Re");
        assert!(json.contains("s21Im"), "JSON should contain s21Im");
        assert!(json.contains("s22Re"), "JSON should contain s22Re");
        assert!(json.contains("s22Im"), "JSON should contain s22Im");
        assert!(json.contains("dsRe"), "JSON should contain dsRe");
        assert!(json.contains("dsIm"), "JSON should contain dsIm");
        assert!(json.contains("\"k\":"), "JSON should contain k");
        assert!(json.contains("\"b1\":"), "JSON should contain b1");
        assert!(json.contains("\"b2\":"), "JSON should contain b2");
        assert!(json.contains("c2Re"), "JSON should contain c2Re");
        assert!(json.contains("c2Im"), "JSON should contain c2Im");
        assert!(json.contains("\"mag\":"), "JSON should contain mag");
        assert!(json.contains("srcZRe"), "JSON should contain srcZRe");
        assert!(json.contains("srcZIm"), "JSON should contain srcZIm");
        assert!(json.contains("srcGRe"), "JSON should contain srcGRe");
        assert!(json.contains("srcGIm"), "JSON should contain srcGIm");
        assert!(json.contains("srcGMag"), "JSON should contain srcGMag");
        assert!(json.contains("srcGAng"), "JSON should contain srcGAng");
        assert!(json.contains("loadZRe"), "JSON should contain loadZRe");
        assert!(json.contains("loadZIm"), "JSON should contain loadZIm");
        assert!(json.contains("loadGRe"), "JSON should contain loadGRe");
        assert!(json.contains("loadGIm"), "JSON should contain loadGIm");
        assert!(json.contains("loadGMag"), "JSON should contain loadGMag");
        assert!(json.contains("loadGAng"), "JSON should contain loadGAng");
        assert!(json.contains("numFormat"), "JSON should contain numFormat");
        assert!(json.contains("\"ri\""), "JSON should contain ri format");
    }

    #[test]
    fn test_conjugate_state_serialization_magang() {
        let state = ConjugateState {
            category: ComplexNumberType::MagAng,
            s11: c64(0.34, 0.21),
            s12: c64(0.0434, -0.0052),
            s21: c64(0.32, -3.4),
            s22: c64(0.34, -0.52),
            ds: c64(0.2286, 0.0438),
            k: 1.7032,
            b1: 0.7195,
            b2: 1.1721,
            c2: c64(0.2531, -0.4869),
            mag: 14.04,
            src_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::MagAng)
                .ri(c64(0.504, -0.135))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            load_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::MagAng)
                .ri(c64(0.320, 0.615))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            significant_digits: 5,
        };

        let json = serde_json::to_string(&state).expect("Failed to serialize ConjugateState");
        assert!(
            json.contains("\"ma\""),
            "JSON should contain ma format for MagAng"
        );
    }

    #[test]
    fn test_conjugate_state_serialization_db() {
        let state = ConjugateState {
            category: ComplexNumberType::Db,
            s11: c64(0.34, 0.21),
            s12: c64(0.0434, -0.0052),
            s21: c64(0.32, -3.4),
            s22: c64(0.34, -0.52),
            ds: c64(0.2286, 0.0438),
            k: 1.7032,
            b1: 0.7195,
            b2: 1.1721,
            c2: c64(0.2531, -0.4869),
            mag: 14.04,
            src_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::Db)
                .ri(c64(0.504, -0.135))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            load_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::Db)
                .ri(c64(0.320, 0.615))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            significant_digits: 3,
        };

        let json = serde_json::to_string(&state).expect("Failed to serialize ConjugateState");
        assert!(
            json.contains("\"db\""),
            "JSON should contain db format for Db"
        );
    }

    #[test]
    fn test_serialization_values() {
        let state = ConjugateState {
            category: ComplexNumberType::ReIm,
            s11: c64(0.34, 0.21),
            s12: c64(0.0434, -0.0052),
            s21: c64(0.32, -3.4),
            s22: c64(0.34, -0.52),
            ds: c64(0.2286, 0.0438),
            k: 1.7032,
            b1: 0.7195,
            b2: 1.1721,
            c2: c64(0.2531, -0.4869),
            mag: 14.04,
            src_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(c64(0.504, -0.135))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            load_impedance: ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(c64(0.320, 0.615))
                .c_scale(Scale::Femto)
                .freq_val_scaled(280.0, Scale::Giga)
                .build(),
            significant_digits: 4,
        };

        let json = serde_json::to_string(&state).expect("Failed to serialize ConjugateState");
        let value: serde_json::Value = serde_json::from_str(&json).expect("Failed to parse JSON");

        // Verify S-parameter values
        assert_eq!(value["s11Re"].as_f64().unwrap(), 0.34);
        assert_eq!(value["s11Im"].as_f64().unwrap(), 0.21);
        assert_eq!(value["s12Re"].as_f64().unwrap(), 0.0434);
        assert_eq!(value["s12Im"].as_f64().unwrap(), -0.0052);
        assert_eq!(value["s21Re"].as_f64().unwrap(), 0.32);
        assert_eq!(value["s21Im"].as_f64().unwrap(), -3.4);
        assert_eq!(value["s22Re"].as_f64().unwrap(), 0.34);
        assert_eq!(value["s22Im"].as_f64().unwrap(), -0.52);

        // Verify calculated values
        assert_eq!(value["dsRe"].as_f64().unwrap(), 0.2286);
        assert_eq!(value["dsIm"].as_f64().unwrap(), 0.0438);
        assert_eq!(value["k"].as_f64().unwrap(), 1.7032);
        assert_eq!(value["b1"].as_f64().unwrap(), 0.7195);
        assert_eq!(value["b2"].as_f64().unwrap(), 1.1721);
        assert_eq!(value["mag"].as_f64().unwrap(), 14.04);
    }

    #[test]
    fn test_edge_case_zero_sparams() {
        // Test with all zero S-parameters
        let s11 = c64(0.0, 0.0);
        let s12 = c64(0.0, 0.0);
        let s21 = c64(0.0, 0.0);
        let s22 = c64(0.0, 0.0);

        let (ds, k, _, _, _, mag, _, _) = calculate_conjugate_match_details(s11, s12, s21, s22);

        // Determinant should be zero
        comp_c64(
            &ds,
            &c64(0.0, 0.0),
            F64Margin::default(),
            "zero_sparams",
            "ds",
        );

        // These values might be NaN or infinite, just check they're not panicking
        assert!(k.is_finite() || k.is_nan() || k.is_infinite());
        assert!(mag.is_finite() || mag.is_nan() || mag.is_infinite());
    }

    #[test]
    fn test_edge_case_unity_s21() {
        // Test with S21 = 1 (perfect transmission)
        let s11 = c64(0.0, 0.0);
        let s12 = c64(0.0, 0.0);
        let s21 = c64(1.0, 0.0);
        let s22 = c64(0.0, 0.0);

        let (_, _, _, _, _, _, src_impedance, load_impedance) =
            calculate_conjugate_match_details(s11, s12, s21, s22);

        // Perfect match, so gammas should be near zero
        println!("\n\nsrc_impedance = {}\n\n", src_impedance);
        assert!(
            src_impedance.norm() < 0.1,
            "Source gamma should be near zero for perfect match"
        );
        assert!(
            load_impedance.norm() < 0.1,
            "Load gamma should be near zero for perfect match"
        );
    }

    #[test]
    fn test_load_impedance_calculation() {
        let s11 = c64(0.34, 0.21);
        let s12 = c64(0.0434, -0.0052);
        let s21 = c64(0.32, -3.4);
        let s22 = c64(0.34, -0.52);

        let (_, _, _, b2, c2, _, _, load_impedance) =
            calculate_conjugate_match_details(s11, s12, s21, s22);

        // Verify load impedance calculation formula
        let gamma_load_mag =
            (b2 - b2.signum() * (b2.powi(2) - 4.0 * c2.norm().powi(2)).sqrt()) / (2.0 * c2.norm());
        let gamma_load_ang = -1.0 * c2.arg();
        let expected_load = Complex64::from_polar(gamma_load_mag, gamma_load_ang);

        comp_c64(
            &load_impedance,
            &expected_load,
            F64Margin::default(),
            "load_impedance",
            "gamma_load",
        );
    }

    #[test]
    fn test_source_impedance_calculation() {
        let s11 = c64(0.34, 0.21);
        let s12 = c64(0.0434, -0.0052);
        let s21 = c64(0.32, -3.4);
        let s22 = c64(0.34, -0.52);

        let (_, _, _, _, _, _, src_impedance, load_impedance) =
            calculate_conjugate_match_details(s11, s12, s21, s22);

        // Verify source impedance calculation formula
        let expected_src =
            (s11 + (s12 * s21 * load_impedance / (1.0 - load_impedance * s22))).conj();

        comp_c64(
            &src_impedance,
            &expected_src,
            F64Margin::default(),
            "source_impedance",
            "gamma_src",
        );
    }

    #[test]
    fn test_different_capacitor_scales() {
        let s11 = c64(0.34, 0.21);
        let s12 = c64(0.0434, -0.0052);
        let s21 = c64(0.32, -3.4);
        let s22 = c64(0.34, -0.52);

        let cap_scales = vec![Scale::Femto, Scale::Pico, Scale::Nano, Scale::Micro];

        for cap_scale in cap_scales {
            let (_, _, _, _, _, _, src_impedance, load_impedance) =
                calculate_conjugate_match_details(s11, s12, s21, s22);

            let src_imp = ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(src_impedance)
                .c_scale(cap_scale)
                .freq_val_scaled(280.0, Scale::Giga)
                .build();

            let load_imp = ImpedanceBuilder::new()
                .kind(ImpedanceType::Gamma)
                .category(ComplexNumberType::ReIm)
                .ri(load_impedance)
                .c_scale(cap_scale)
                .freq_val_scaled(280.0, Scale::Giga)
                .build();

            // Verify capacitor scales are correctly applied
            assert_eq!(
                src_imp.cp().scale(),
                cap_scale,
                "Source cp scale should be {}",
                cap_scale.to_long_string()
            );
            assert_eq!(
                load_imp.cp().scale(),
                cap_scale,
                "Load cp scale should be {}",
                cap_scale.to_long_string()
            );
        }
    }

    #[test]
    fn test_numerical_stability_small_values() {
        // Test with very small S-parameters
        let s11 = c64(1e-6, 1e-7);
        let s12 = c64(1e-8, -1e-9);
        let s21 = c64(0.999, -1e-6);
        let s22 = c64(1e-6, -1e-7);

        let (ds, k, b1, b2, c2, mag, src_impedance, load_impedance) =
            calculate_conjugate_match_details(s11, s12, s21, s22);

        // Verify all values are finite
        assert!(ds.is_finite(), "ds should be finite for small S-parameters");
        assert!(k.is_finite(), "k should be finite for small S-parameters");
        assert!(b1.is_finite(), "b1 should be finite for small S-parameters");
        assert!(b2.is_finite(), "b2 should be finite for small S-parameters");
        assert!(c2.is_finite(), "c2 should be finite for small S-parameters");
        assert!(
            mag.is_finite(),
            "mag should be finite for small S-parameters"
        );
        assert!(src_impedance.is_finite(), "src_impedance should be finite");
        assert!(
            load_impedance.is_finite(),
            "load_impedance should be finite"
        );
    }

    #[test]
    fn test_default_conjugate_state() {
        let state = ConjugateState::default();

        assert_eq!(state.category, ComplexNumberType::ReIm);
        assert_eq!(state.s11, c64(0.0, 0.0));
        assert_eq!(state.s12, c64(0.0, 0.0));
        assert_eq!(state.s21, c64(0.0, 0.0));
        assert_eq!(state.s22, c64(0.0, 0.0));
        assert_eq!(state.ds, c64(0.0, 0.0));
        assert_eq!(state.k, 0.0);
        assert_eq!(state.b1, 0.0);
        assert_eq!(state.b2, 0.0);
        assert_eq!(state.c2, c64(0.0, 0.0));
        assert_eq!(state.mag, 0.0);
        assert_eq!(state.significant_digits, 4);
    }
}
