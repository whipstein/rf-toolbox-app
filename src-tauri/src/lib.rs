use crate::conjugate_calculator::{
    calculate_conjugate_match, get_conjugate_match_state, start_conjugate_match_calculator,
};
use crate::copy::{copy_complex, copy_rc};
use crate::impedance_calculator::{
    calculate_impedance, get_impedance_state, start_impedance_calculator,
};
use crate::matching_calculator::{
    calculate_matching_networks, get_matching_network_state, start_matching_network_calculator,
};
use crate::states::AppState;
use std::sync::Mutex;
use tauri::Manager;

mod conjugate_calculator;
mod copy;
mod error;
// mod frequency;
mod impedance_calculator;
mod matching_calculator;
// mod returns;
mod rf_utils;
mod states;
mod types;
// mod unit;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(Mutex::new(AppState::default()))
        .setup(|app| {
            #[cfg(debug_assertions)]
            app.get_webview_window("main").unwrap();
            // app.get_webview_window("main").unwrap().open_devtools();
            Ok(())
        })
        // .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            copy_complex,
            copy_rc,
            start_impedance_calculator,
            get_impedance_state,
            calculate_impedance,
            start_conjugate_match_calculator,
            get_conjugate_match_state,
            calculate_conjugate_match,
            start_matching_network_calculator,
            get_matching_network_state,
            calculate_matching_networks,
            // change_impedance,
            // copy_complex_w_unit,
            // copy_complex_ri,
            // copy_scalar,
            // copy_scalar_w_unit,
            // copy_pi_tee,
            // copy_ccll,
            // paste_impedance,
            // start_smith_chart_tool,
            // get_unit_scale,
            // get_c64_inv,
            // arc_smith_points,
            // calc_ri,
            // calc_smith_arc,
            // find_smith_coord_js
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
