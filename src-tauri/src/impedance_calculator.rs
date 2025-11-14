#![allow(dead_code)]
use crate::states::AppState;
use crate::error::Error;
use std::sync::Mutex;
use tauri::ipc::Response;
use tauri::{State, AppHandle, WebviewWindowBuilder, Manager, WebviewUrl};
use regex::Regex;
use rfkit::prelude::*;
use std::str::FromStr;

#[tauri::command]
pub async fn start_impedance_calculator(app: AppHandle) -> tauri::Result<()> {
    let re = Regex::new(r"Impedance-Calculator-(?<i>\d+)").unwrap();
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

    let window_title = format!("Impedance-Calculator-{}", i);

    WebviewWindowBuilder::new(
        &app,
        &window_title,
        WebviewUrl::App("src/impedanceCalculator.html".into()),
    )
    .title(&window_title)
    // .parent(&app.get_webview_window("main").unwrap())?
    .inner_size(500.0, 650.0)
    // .inner_size(600.0, 1000.0)
    .build()?;

    // app.get_webview_window(window_title.as_str()).unwrap().open_devtools();

    Ok(())
}

#[tauri::command]
pub fn get_impedance_state(app_state_mutex: State<'_, Mutex<AppState>>) -> Result<Response, Error> {
    let state = app_state_mutex.lock()?;
    let out = state.impedance_state.clone();
    Ok(Response::new(serde_json::to_string(&out).unwrap()))
}

#[tauri::command(rename_all = "snake_case")]
pub fn calculate_impedance(
    re: f64,
    im: f64,
    num_format: &str,
    z0: f64,
    freq: f64,
    freq_scale: &str,
    res_scale: &str,
    cap_scale: &str,
    sd: u8,
    state_mutex: State<'_, Mutex<AppState>>,
) -> Result<Response, Error> {
    let mut state = state_mutex.lock()?;

    let (kind, category) = match num_format {
        "y" => (Some(ImpedanceType::Y), Some(ComplexNumberType::ReIm)),
        "z" => (Some(ImpedanceType::Z), Some(ComplexNumberType::ReIm)),
        "ri" => (Some(ImpedanceType::Gamma), Some(ComplexNumberType::ReIm)),
        "ma" => (Some(ImpedanceType::Gamma), Some(ComplexNumberType::MagAng)),
        "db" => (Some(ImpedanceType::Gamma), Some(ComplexNumberType::Db)),
        "rpcp" => (Some(ImpedanceType::Rpcp), Some(ComplexNumberType::ReIm)),
        "rscs" => (Some(ImpedanceType::Rscs), Some(ComplexNumberType::ReIm)),
        _ => (None, None),
    };
    if kind == None {
        return Err(Error::InvalidValue(format!("Impedance type not recognized: {}", num_format).to_string()));
    }

    state.impedance_state.impedance = ImpedanceBuilder::new().kind(kind.unwrap()).category(category.unwrap()).r_scale_str(res_scale).c_scale_str(cap_scale).x(re).y(im).z0(z0).freq_val_scaled(freq, Scale::from_str(freq_scale).unwrap()).build();
    state.impedance_state.significant_digits = sd;

    Ok(Response::new(
        serde_json::to_string(&state.impedance_state).unwrap(),
    ))
}
