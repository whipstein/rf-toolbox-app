import { invoke } from "@tauri-apps/api/core";

let impCalcEl: HTMLButtonElement | null;
let matchCalcEl: HTMLButtonElement | null;
let conjCalcEl: HTMLButtonElement | null;
let smithChartEl: HTMLButtonElement | null;

window.addEventListener("DOMContentLoaded", () => {
    impCalcEl = document.getElementById("impCalc") as HTMLButtonElement;
    matchCalcEl = document.getElementById("matchCalc") as HTMLButtonElement;
    conjCalcEl = document.getElementById("conjCalc") as HTMLButtonElement;
    smithChartEl = document.getElementById("smithChart") as HTMLButtonElement;

    impCalcEl.addEventListener("click", (e) => {
        e.preventDefault();
        invoke("start_impedance_calculator");
    });

    matchCalcEl.addEventListener("click", (e) => {
        e.preventDefault();
        invoke("start_matching_network_calculator");
    });

    conjCalcEl.addEventListener("click", (e) => {
        e.preventDefault();
        invoke("start_conjugate_match_calculator");
    });

    // smithChartEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     invoke("start_smith_chart_tool");
    // });
});
