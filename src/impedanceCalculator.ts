import { invoke } from "@tauri-apps/api/core";
import { printVal, complexCopy, rcCopy} from "./util";

interface Result {
    re: number,
    im: number,
    yRe: number, 
    yIm: number, 
    zRe: number, 
    zIm: number, 
    gRe: number, 
    gIm: number, 
    gMag: number, 
    gAng: number, 
    rp: number, 
    cp: number, 
    rs: number, 
    cs: number, 
    z0: number, 
    freq: number, 
    freqScale: string, 
    resScale: string, 
    capScale: string, 
    numFormat: string, 
    sd: number
};

async function calculateImpedance() {
    getVals();
    console.log(result);
    try {
        result = await invoke("calculate_impedance", {re: result.re, im: result.im, num_format: result.numFormat, z0: result.z0, freq: result.freq, freq_scale: result.freqScale, res_scale: result.resScale, cap_scale: result.capScale, sd: result.sd});
        var txt = "<div class=\"text_box\">" + printVal(result.yRe, "", "", result.sd);
        if (result.yIm < 0) txt += " - ";
        else txt += " + ";
        txt += printVal(Math.abs(result.yIm), "", "j Ω</div>", result.sd);

        var txt = "<div class=\"text_box\">" + printVal(result.zRe, "", "", result.sd);
        if (result.zIm < 0) txt += " - ";
        else txt += " + ";
        txt += printVal(Math.abs(result.zIm), "", "j Ω</div>", result.sd);
        if (zValEl != null) zValEl.innerHTML = txt;

        var txt = "<div class=\"text_box\">" + printVal(result.yRe, "", "", result.sd);
        if (result.yIm < 0) txt += " - ";
        else txt += " + ";
        txt += printVal(Math.abs(result.yIm), "", "j S</div>", result.sd);
        if (yValEl != null) yValEl.innerHTML = txt;

        var txt = "<div class=\"text_box\">" + printVal(result.gRe, "", "", result.sd);
        if (result.gIm < 0) txt += " - ";
        else txt += " + ";
        txt += printVal(Math.abs(result.gIm), "", "j</div>", result.sd);
        if (gammaRiValEl != null) gammaRiValEl.innerHTML = txt;

        var txt = "<div class=\"text_box\">" + printVal(result.gMag, "", " &angmsd; ", result.sd);
        txt += printVal(result.gAng, "", "&deg; </div>", result.sd);
        if (gammaMaValEl != null) gammaMaValEl.innerHTML = txt;

        var txt = "<div class=\"text_box\">" + printVal(result.rp, result.resScale, " Ω</div>", result.sd);
        if (rpValEl != null) rpValEl.innerHTML = txt;
        var txt = "<div class=\"text_box\">" + printVal(result.cp, result.capScale, "F</div>", result.sd);
        if (cpValEl != null) cpValEl.innerHTML = txt;

        var txt = "<div class=\"text_box\">" + printVal(result.rs, result.resScale, " Ω</div>", result.sd);
        if (rsValEl != null) rsValEl.innerHTML = txt;
        var txt = "<div class=\"text_box\">" + printVal(result.cs, result.capScale, "F</div>", result.sd);
        if (csValEl != null) csValEl.innerHTML = txt;
    } catch (err) {
        console.log("ERROR: " + err);
        var txt = "<div class=\"text_box\" style=\"color: red;\">ERROR";
        if (zValEl != null) zValEl.innerHTML = txt;
        if (yValEl != null) yValEl.innerHTML = txt;
        if (gammaRiValEl != null) gammaRiValEl.innerHTML = txt;
        if (gammaMaValEl != null) gammaMaValEl.innerHTML = txt;
        if (rpValEl != null) rpValEl.innerHTML = txt;
        if (cpValEl != null) cpValEl.innerHTML = txt;
        if (rsValEl != null) rsValEl.innerHTML = txt;
        if (csValEl != null) csValEl.innerHTML = txt;
    }
}

function changeImpedance() {
    getVals();

    let reTxt, imTxt;

    switch (result.numFormat) {
        case "y":
            reTxt = "Y Real";
            imTxt = "Y Imag";
            break;
        case "z":
            reTxt = "Z Real";
            imTxt = "Z Imag";
            break;
        case "ri":
            reTxt = "Γ Real";
            imTxt = "Γ Imag";
            break;
        case "ma":
            reTxt = "Γ Mag";
            imTxt = "Γ Angle (&deg;)";
            break;
        case "db":
            reTxt = "Γ Mag (dB)";
            imTxt = "Γ Angle (&deg;)";
            break;
        case "rpcp":
            reTxt = "Resistance";
            imTxt = "Capacitance";
            break;
        case "rscs":
            reTxt = "Resistance";
            imTxt = "Capacitance";
            break;
        default:
            reTxt = "ERROR";
            imTxt = "ERROR";
    }

    if (s11ReLabelEl != null) s11ReLabelEl.innerHTML = "<div>" + reTxt + "</div>";
    if (s11ImLabelEl != null) s11ImLabelEl.innerHTML = "<div>" + imTxt + "</div>";

    calculateImpedance();
}

function getVals() {
    if (sigDigitsEl != null) result.sd = parseInt(sigDigitsEl.value);
    if (numFormatEl != null) result.numFormat = numFormatEl.value;
    if (freqUnitEl != null) result.freqScale = freqUnitEl.value;
    if (capUnitEl != null) result.capScale = capUnitEl.value;
    if (z0El != null) result.z0 = parseFloat(z0El.value);
    if (freqEl != null) result.freq = parseFloat(freqEl.value);
    if (s11ReEl != null) result.re = parseFloat(s11ReEl.value);
    if (s11ImEl != null) result.im = parseFloat(s11ImEl.value);
}

async function setVals() {
    result = await invoke("get_impedance_state");

    if (sigDigitsEl != null) sigDigitsEl.value = result.sd.toString();
    if (numFormatEl != null) numFormatEl.value = result.numFormat;
    if (freqUnitEl != null) freqUnitEl.value = result.freqScale;
    if (capUnitEl != null) capUnitEl.value = result.capScale;
    if (z0El != null) z0El.value = result.z0.toString();
    if (freqEl != null) freqEl.value = result.freq.toString();
    if (s11ReEl != null) s11ReEl.value = result.re.toString();
    if (s11ImEl != null) s11ImEl.value = result.im.toString();
}

let result: Result;
let numFormatEl: HTMLInputElement | null, capUnitEl: HTMLInputElement | null, freqUnitEl: HTMLInputElement | null, freqEl: HTMLInputElement | null, z0El: HTMLInputElement | null, sigDigitsEl: HTMLInputElement | null, s11ReLabelEl: HTMLInputElement | null, s11ReEl: HTMLInputElement | null, s11ImLabelEl: HTMLInputElement | null, s11ImEl: HTMLInputElement | null;
let zValEl: HTMLOutputElement | null, yValEl: HTMLOutputElement | null, gammaRiValEl: HTMLOutputElement | null, gammaMaValEl: HTMLOutputElement | null, rpValEl: HTMLOutputElement | null, cpValEl: HTMLOutputElement | null, rsValEl: HTMLOutputElement | null, csValEl: HTMLOutputElement | null;
let gCopyEl: HTMLButtonElement | null, gMaCopyEl: HTMLButtonElement | null, zCopyEl: HTMLButtonElement | null, yCopyEl: HTMLButtonElement | null, rpcpCopyEl: HTMLButtonElement | null, rscsCopyEl: HTMLButtonElement | null;

window.addEventListener("DOMContentLoaded", () => {
    numFormatEl = document.getElementById("numFormat") as HTMLInputElement;
    capUnitEl = document.getElementById("capScale") as HTMLInputElement;
    freqUnitEl = document.getElementById("freqScale") as HTMLInputElement;
    freqEl = document.getElementById("freq") as HTMLInputElement;
    z0El = document.getElementById("z0") as HTMLInputElement;
    sigDigitsEl = document.getElementById("sigDigits") as HTMLInputElement;
    s11ReLabelEl = document.getElementById("s11ReLabel") as HTMLInputElement;
    s11ImLabelEl = document.getElementById("s11ImLabel") as HTMLInputElement;
    s11ReEl = document.getElementById("s11Re") as HTMLInputElement;
    s11ImEl = document.getElementById("s11Im") as HTMLInputElement;
    zValEl = document.getElementById("zVal") as HTMLOutputElement;
    yValEl = document.getElementById("yVal") as HTMLOutputElement;
    gammaRiValEl = document.getElementById("gammaRiVal") as HTMLOutputElement;
    gammaMaValEl = document.getElementById("gammaMaVal") as HTMLOutputElement;
    rpValEl = document.getElementById("rpVal") as HTMLOutputElement;
    cpValEl = document.getElementById("cpVal") as HTMLOutputElement;
    rsValEl = document.getElementById("rsVal") as HTMLOutputElement;
    csValEl = document.getElementById("csVal") as HTMLOutputElement;
    gCopyEl = document.getElementById("gCopy") as HTMLButtonElement;
    gMaCopyEl = document.getElementById("gMaCopy") as HTMLButtonElement;
    zCopyEl = document.getElementById("zCopy") as HTMLButtonElement;
    yCopyEl = document.getElementById("yCopy") as HTMLButtonElement;
    rpcpCopyEl = document.getElementById("rpcpCopy") as HTMLButtonElement;
    rscsCopyEl = document.getElementById("rscsCopy") as HTMLButtonElement;

    numFormatEl.addEventListener("change", (e) => {
        e.preventDefault();
        changeImpedance();
    });

    capUnitEl.addEventListener("change", (e) => {
        e.preventDefault();
        calculateImpedance();
    });

    freqUnitEl.addEventListener("change", (e) => {
        e.preventDefault();
        calculateImpedance();
    });

    freqEl.addEventListener("change", (e) => {
        e.preventDefault();
        calculateImpedance();
    });

    z0El.addEventListener("change", (e) => {
        e.preventDefault();
        calculateImpedance();
    });

    sigDigitsEl.addEventListener("change", (e) => {
        e.preventDefault();
        result.sd = parseInt(sigDigitsEl?.value!, 10);
        calculateImpedance();
    });

    s11ReEl.addEventListener("change", (e) => {
        e.preventDefault();
        calculateImpedance();
    });

    s11ImEl.addEventListener("change", (e) => {
        e.preventDefault();
        calculateImpedance();
    });

    gCopyEl.addEventListener("click", (e) => {
        e.preventDefault();
        if (gCopyEl != null) complexCopy(gCopyEl, result.gRe, result.gIm, result.sd);
    });

    gMaCopyEl.addEventListener("click", (e) => {
        e.preventDefault();
        if (gMaCopyEl != null) complexCopy(gMaCopyEl, result.gMag, result.gAng, result.sd);
    });

    zCopyEl.addEventListener("click", (e) => {
        e.preventDefault();
        if (zCopyEl != null) complexCopy(zCopyEl, result.zRe, result.zIm, result.sd);
    });

    yCopyEl.addEventListener("click", (e) => {
        e.preventDefault();
        if (yCopyEl != null) complexCopy(yCopyEl, result.yRe, result.yIm, result.sd);
    });

    rpcpCopyEl.addEventListener("click", (e) => {
        e.preventDefault();
        if (rpcpCopyEl != null) rcCopy(rpcpCopyEl, result.rp, result.cp, result.capScale, result.sd);
    });

    rscsCopyEl.addEventListener("click", (e) => {
        e.preventDefault();
        if (rscsCopyEl != null) rcCopy(rscsCopyEl, result.rs, result.cs, result.capScale, result.sd);
    });

    setVals();
});
