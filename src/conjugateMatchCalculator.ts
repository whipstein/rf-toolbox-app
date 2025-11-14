import { invoke } from '@tauri-apps/api/core';
import { printVal, printCvalMa, printCvalRi, complexCopy, rcCopy } from './util';

interface Result {
    s11Re: number;
    s11Im: number;
    s12Re: number;
    s12Im: number;
    s21Re: number;
    s21Im: number;
    s22Re: number;
    s22Im: number;
    dsRe: number;
    dsIm: number;
    k: number;
    b1: number;
    b2: number;
    c2Re: number;
    c2Im: number;
    mag: number;
    srcGMag: number;
    srcGAng: number;
    srcGRe: number;
    srcGIm: number;
    srcZRe: number;
    srcZIm: number;
    srcRp: number;
    srcCp: number;
    srcRs: number;
    srcCs: number;
    loadGMag: number;
    loadGAng: number;
    loadGRe: number;
    loadGIm: number;
    loadZRe: number;
    loadZIm: number;
    loadRp: number;
    loadCp: number;
    loadRs: number;
    loadCs: number;
    z0: number;
    freq: number;
    freqScale: string;
    resScale: string;
    capScale: string;
    numFormat: string;
    sd: number;
}

async function calculateConjugateMatch() {
    try {
        result = await invoke('calculate_conjugate_match', {
            s11_re: result.s11Re,
            s11_im: result.s11Im,
            s12_re: result.s12Re,
            s12_im: result.s12Im,
            s21_re: result.s21Re,
            s21_im: result.s21Im,
            s22_re: result.s22Re,
            s22_im: result.s22Im,
            num_format: result.numFormat,
            z0: result.z0,
            freq: result.freq,
            freq_scale: result.freqScale,
            cap_scale: result.capScale,
            sd: result.sd,
        });
        if (result.k != null) {
            if (kEl != null) kEl.innerHTML = '<div class="text_box">' + printVal(result.k, '', ' </div>', result.sd);
            if (b1El != null) b1El.innerHTML = '<div class="text_box">' + printVal(result.b1, '', ' </div>', result.sd);
            if (magEl != null) magEl.innerHTML = '<div class="text_box">' + printVal(result.mag, '', 'dB </div>', result.sd);

            if (srcGammaEl != null)
                srcGammaEl.innerHTML = '<div class="text_box">' + printCvalMa(result.srcGMag, result.srcGAng, '', '&deg; </div>', result.sd);
            if (srcGammaRiEl != null)
                srcGammaRiEl.innerHTML = '<div class="text_box">' + printCvalRi(result.srcGRe, result.srcGIm, '', '</div>', result.sd);
            if (srcZEl != null) srcZEl.innerHTML = '<div class="text_box">' + printCvalRi(result.srcZRe, result.srcZIm, '', '</div>', result.sd);
            if (srcRpEl != null) srcRpEl.innerHTML = '<div class="text_box">' + printVal(result.srcRp, '', 'Ω</div>', result.sd);
            if (srcCpEl != null) srcCpEl.innerHTML = '<div class="text_box">' + printVal(result.srcCp, result.capScale, 'F</div>', result.sd);
            if (srcRsEl != null) srcRsEl.innerHTML = '<div class="text_box">' + printVal(result.srcRs, '', 'Ω</div>', result.sd);
            if (srcCsEl != null) srcCsEl.innerHTML = '<div class="text_box">' + printVal(result.srcCs, result.capScale, 'F</div>', result.sd);

            if (loadGammaEl != null)
                loadGammaEl.innerHTML = '<div class="text_box">' + printCvalMa(result.loadGMag, result.loadGAng, '', '&deg; </div>', result.sd);
            if (loadGammaRiEl != null)
                loadGammaRiEl.innerHTML = '<div class="text_box">' + printCvalRi(result.loadGRe, result.loadGIm, '', '</div>', result.sd);
            if (loadZEl != null) loadZEl.innerHTML = '<div class="text_box">' + printCvalRi(result.loadZRe, result.loadZIm, '', '</div>', result.sd);
            if (loadRpEl != null) loadRpEl.innerHTML = '<div class="text_box">' + printVal(result.loadRp, '', 'Ω</div>', result.sd);
            if (loadCpEl != null) loadCpEl.innerHTML = '<div class="text_box">' + printVal(result.loadCp, result.capScale, 'F</div>', result.sd);
            if (loadRsEl != null) loadRsEl.innerHTML = '<div class="text_box">' + printVal(result.loadRs, '', 'Ω</div>', result.sd);
            if (loadCsEl != null) loadCsEl.innerHTML = '<div class="text_box">' + printVal(result.loadCs, result.capScale, 'F</div>', result.sd);
        } else {
            let txt = '<div class="text_box">---</div>';
            if (kEl != null) kEl.innerHTML = txt;
            if (b1El != null) b1El.innerHTML = txt;
            if (magEl != null) magEl.innerHTML = txt;

            if (srcGammaEl != null) srcGammaEl.innerHTML = txt;
            if (srcGammaRiEl != null) srcGammaRiEl.innerHTML = txt;
            if (srcZEl != null) srcZEl.innerHTML = txt;
            if (srcRpEl != null) srcRpEl.innerHTML = txt;
            if (srcCpEl != null) srcCpEl.innerHTML = txt;
            if (srcRsEl != null) srcRsEl.innerHTML = txt;
            if (srcCsEl != null) srcCsEl.innerHTML = txt;

            if (loadGammaEl != null) loadGammaEl.innerHTML = txt;
            if (loadGammaRiEl != null) loadGammaRiEl.innerHTML = txt;
            if (loadZEl != null) loadZEl.innerHTML = txt;
            if (loadRpEl != null) loadRpEl.innerHTML = txt;
            if (loadCpEl != null) loadCpEl.innerHTML = txt;
            if (loadRsEl != null) loadRsEl.innerHTML = txt;
            if (loadCsEl != null) loadCsEl.innerHTML = txt;
        }
    } catch (err) {
        console.log('ERROR: ' + err);
        let txt = '<div class="text_box" style="color: red;">ERROR</div>';
        if (kEl != null) kEl.innerHTML = txt;
        if (b1El != null) b1El.innerHTML = txt;
        if (magEl != null) magEl.innerHTML = txt;

        if (srcGammaEl != null) srcGammaEl.innerHTML = txt;
        if (srcGammaRiEl != null) srcGammaRiEl.innerHTML = txt;
        if (srcZEl != null) srcZEl.innerHTML = txt;
        if (srcRpEl != null) srcRpEl.innerHTML = txt;
        if (srcCpEl != null) srcCpEl.innerHTML = txt;
        if (srcRsEl != null) srcRsEl.innerHTML = txt;
        if (srcCsEl != null) srcCsEl.innerHTML = txt;

        if (loadGammaEl != null) loadGammaEl.innerHTML = txt;
        if (loadGammaRiEl != null) loadGammaRiEl.innerHTML = txt;
        if (loadZEl != null) loadZEl.innerHTML = txt;
        if (loadRpEl != null) loadRpEl.innerHTML = txt;
        if (loadCpEl != null) loadCpEl.innerHTML = txt;
        if (loadRsEl != null) loadRsEl.innerHTML = txt;
        if (loadCsEl != null) loadCsEl.innerHTML = txt;
    }
}

async function updateVals() {
    if (sigDigitsEl != null) result.sd = parseInt(sigDigitsEl.value);
    if (capScaleEl != null) result.capScale = capScaleEl.value;
    if (freqScaleEl != null) result.freqScale = freqScaleEl.value;
    if (impUnitEl != null) result.numFormat = impUnitEl.value;
    if (z0El != null) result.z0 = parseFloat(z0El.value);
    if (freqEl != null) result.freq = parseFloat(freqEl.value);
    if (s11reEl != null) result.s11Re = parseFloat(s11reEl.value);
    if (s11imEl != null) result.s11Im = parseFloat(s11imEl.value);
    if (s12reEl != null) result.s12Re = parseFloat(s12reEl.value);
    if (s12imEl != null) result.s12Im = parseFloat(s12imEl.value);
    if (s21reEl != null) result.s21Re = parseFloat(s21reEl.value);
    if (s21imEl != null) result.s21Im = parseFloat(s21imEl.value);
    if (s22reEl != null) result.s22Re = parseFloat(s22reEl.value);
    if (s22imEl != null) result.s22Im = parseFloat(s22imEl.value);

    await calculateConjugateMatch();
}

function updateLabels() {
    if (impUnitEl != null) result.numFormat = impUnitEl.value;

    let reLabel, imLabel;

    if (result.numFormat == 'ma' || result.numFormat == 'db') {
        reLabel = '&ang;';
        imLabel = '&deg;';
    } else {
        reLabel = '+';
        imLabel = 'j';
    }

    if (s11reLabelEl != null) s11reLabelEl.innerHTML = reLabel;
    if (s12reLabelEl != null) s12reLabelEl.innerHTML = reLabel;
    if (s21reLabelEl != null) s21reLabelEl.innerHTML = reLabel;
    if (s22reLabelEl != null) s22reLabelEl.innerHTML = reLabel;

    if (s11imLabelEl != null) s11imLabelEl.innerHTML = imLabel;
    if (s12imLabelEl != null) s12imLabelEl.innerHTML = imLabel;
    if (s21imLabelEl != null) s21imLabelEl.innerHTML = imLabel;
    if (s22imLabelEl != null) s22imLabelEl.innerHTML = imLabel;

    updateVals();
}

async function setVals() {
    try {
        result = await invoke('get_conjugate_match_state');

        if (sigDigitsEl != null) sigDigitsEl.value = result.sd.toString();
        if (capScaleEl != null) capScaleEl.value = result.capScale;
        if (freqScaleEl != null) freqScaleEl.value = result.freqScale;
        if (impUnitEl != null) impUnitEl.value = result.numFormat;
        if (z0El != null) z0El.value = result.z0.toString();
        if (freqEl != null) freqEl.value = result.freq.toString();
        if (s11reEl != null) s11reEl.value = result.s11Re.toString();
        if (s11imEl != null) s11imEl.value = result.s11Im.toString();
        if (s12reEl != null) s12reEl.value = result.s12Re.toString();
        if (s12imEl != null) s12imEl.value = result.s12Im.toString();
        if (s21reEl != null) s21reEl.value = result.s21Re.toString();
        if (s21imEl != null) s21imEl.value = result.s21Im.toString();
        if (s22reEl != null) s22reEl.value = result.s22Re.toString();
        if (s22imEl != null) s22imEl.value = result.s22Im.toString();

        await calculateConjugateMatch();
    } catch (err) {
        console.log('ERROR: ' + err);
    }
}

let result: Result;
let sigDigitsEl: HTMLInputElement | null,
    capScaleEl: HTMLInputElement | null,
    freqScaleEl: HTMLInputElement | null,
    impUnitEl: HTMLInputElement | null,
    z0El: HTMLInputElement | null,
    freqEl: HTMLInputElement | null;
let s11reLabelEl: HTMLLabelElement | null,
    s11imLabelEl: HTMLLabelElement | null,
    s12reLabelEl: HTMLLabelElement | null,
    s12imLabelEl: HTMLLabelElement | null,
    s21reLabelEl: HTMLLabelElement | null,
    s21imLabelEl: HTMLLabelElement | null,
    s22reLabelEl: HTMLLabelElement | null,
    s22imLabelEl: HTMLLabelElement | null;
let s11reEl: HTMLInputElement | null,
    s11imEl: HTMLInputElement | null,
    s12reEl: HTMLInputElement | null,
    s12imEl: HTMLInputElement | null,
    s21reEl: HTMLInputElement | null,
    s21imEl: HTMLInputElement | null,
    s22reEl: HTMLInputElement | null,
    s22imEl: HTMLInputElement | null,
    calcEl: HTMLButtonElement | null;
let kEl: HTMLOutputElement | null, b1El: HTMLOutputElement | null, magEl: HTMLOutputElement | null;
let srcGammaEl: HTMLOutputElement | null,
    srcGammaRiEl: HTMLOutputElement | null,
    srcZEl: HTMLOutputElement | null,
    srcRpEl: HTMLOutputElement | null,
    srcCpEl: HTMLOutputElement | null,
    srcRsEl: HTMLOutputElement | null,
    srcCsEl: HTMLOutputElement | null;
let loadGammaEl: HTMLOutputElement | null,
    loadGammaRiEl: HTMLOutputElement | null,
    loadZEl: HTMLOutputElement | null,
    loadRpEl: HTMLOutputElement | null,
    loadCpEl: HTMLOutputElement | null,
    loadRsEl: HTMLOutputElement | null,
    loadCsEl: HTMLOutputElement | null;
let srcGammaCopyEl: HTMLButtonElement | null,
    srcGammaRiCopyEl: HTMLButtonElement | null,
    srcZCopyEl: HTMLButtonElement | null,
    srcRpcpCopyEl: HTMLButtonElement | null,
    srcRscsCopyEl: HTMLButtonElement | null;
let loadGammaCopyEl: HTMLButtonElement | null,
    loadGammaRiCopyEl: HTMLButtonElement | null,
    loadZCopyEl: HTMLButtonElement | null,
    loadRpcpCopyEl: HTMLButtonElement | null,
    loadRscsCopyEl: HTMLButtonElement | null;

window.addEventListener('DOMContentLoaded', () => {
    sigDigitsEl = document.getElementById('sigDigits') as HTMLInputElement;
    capScaleEl = document.getElementById('capScale') as HTMLInputElement;
    freqScaleEl = document.getElementById('freqScale') as HTMLInputElement;
    impUnitEl = document.getElementById('numFormat') as HTMLInputElement;
    z0El = document.getElementById('z0') as HTMLInputElement;
    freqEl = document.getElementById('freq') as HTMLInputElement;
    s11reLabelEl = document.getElementById('s11ReLabel') as HTMLLabelElement;
    s11imLabelEl = document.getElementById('s11ImLabel') as HTMLLabelElement;
    s12reLabelEl = document.getElementById('s12ReLabel') as HTMLLabelElement;
    s12imLabelEl = document.getElementById('s12ImLabel') as HTMLLabelElement;
    s21reLabelEl = document.getElementById('s21ReLabel') as HTMLLabelElement;
    s21imLabelEl = document.getElementById('s21ImLabel') as HTMLLabelElement;
    s22reLabelEl = document.getElementById('s22ReLabel') as HTMLLabelElement;
    s22imLabelEl = document.getElementById('s22ImLabel') as HTMLLabelElement;
    s11reEl = document.getElementById('s11Re') as HTMLInputElement;
    s11imEl = document.getElementById('s11Im') as HTMLInputElement;
    s12reEl = document.getElementById('s12Re') as HTMLInputElement;
    s12imEl = document.getElementById('s12Im') as HTMLInputElement;
    s21reEl = document.getElementById('s21Re') as HTMLInputElement;
    s21imEl = document.getElementById('s21Im') as HTMLInputElement;
    s22reEl = document.getElementById('s22Re') as HTMLInputElement;
    s22imEl = document.getElementById('s22Im') as HTMLInputElement;
    calcEl = document.getElementById('calc') as HTMLButtonElement;

    srcGammaCopyEl = document.getElementById('srcGammaCopy') as HTMLButtonElement;
    srcGammaRiCopyEl = document.getElementById('srcGammaRiCopy') as HTMLButtonElement;
    srcZCopyEl = document.getElementById('srcZCopy') as HTMLButtonElement;
    srcRpcpCopyEl = document.getElementById('srcRpCpCopy') as HTMLButtonElement;
    srcRscsCopyEl = document.getElementById('srcRsCsCopy') as HTMLButtonElement;

    loadGammaCopyEl = document.getElementById('loadGammaCopy') as HTMLButtonElement;
    loadGammaRiCopyEl = document.getElementById('loadGammaRiCopy') as HTMLButtonElement;
    loadZCopyEl = document.getElementById('loadZCopy') as HTMLButtonElement;
    loadRpcpCopyEl = document.getElementById('loadRpCpCopy') as HTMLButtonElement;
    loadRscsCopyEl = document.getElementById('loadRsCsCopy') as HTMLButtonElement;

    kEl = document.getElementById('kVal') as HTMLOutputElement;
    b1El = document.getElementById('b1Val') as HTMLOutputElement;
    magEl = document.getElementById('magVal') as HTMLOutputElement;

    srcGammaEl = document.getElementById('srcGammaVal') as HTMLOutputElement;
    srcGammaRiEl = document.getElementById('srcGammaRiVal') as HTMLOutputElement;
    srcZEl = document.getElementById('srcZVal') as HTMLOutputElement;
    srcRpEl = document.getElementById('srcRpVal') as HTMLOutputElement;
    srcCpEl = document.getElementById('srcCpVal') as HTMLOutputElement;
    srcRsEl = document.getElementById('srcRsVal') as HTMLOutputElement;
    srcCsEl = document.getElementById('srcCsVal') as HTMLOutputElement;

    loadGammaEl = document.getElementById('loadGammaVal') as HTMLOutputElement;
    loadGammaRiEl = document.getElementById('loadGammaRiVal') as HTMLOutputElement;
    loadZEl = document.getElementById('loadZVal') as HTMLOutputElement;
    loadRpEl = document.getElementById('loadRpVal') as HTMLOutputElement;
    loadCpEl = document.getElementById('loadCpVal') as HTMLOutputElement;
    loadRsEl = document.getElementById('loadRsVal') as HTMLOutputElement;
    loadCsEl = document.getElementById('loadCsVal') as HTMLOutputElement;

    sigDigitsEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    capScaleEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    freqScaleEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    impUnitEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateLabels();
    });

    z0El.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    freqEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    s11reEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });
    s11imEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    s12reEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });
    s12imEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    s21reEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });
    s21imEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    s22reEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });
    s22imEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateVals();
    });

    calcEl.addEventListener('click', (e) => {
        e.preventDefault();
        updateVals();
        if (calcEl != null) calcEl.innerHTML = 'Calculating...';

        setTimeout(() => {
            if (calcEl != null) calcEl.innerHTML = 'Calculate';
        }, 700);
    });

    srcGammaCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        complexCopy(srcGammaCopyEl as HTMLButtonElement, result.srcGMag, result.srcGAng, result.sd);
    });

    srcGammaRiCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        complexCopy(srcGammaRiCopyEl as HTMLButtonElement, result.srcGRe, result.srcGIm, result.sd);
    });

    srcZCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        complexCopy(srcZCopyEl as HTMLButtonElement, result.srcZRe, result.srcZIm, result.sd);
    });

    srcRpcpCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        rcCopy(srcRpcpCopyEl as HTMLButtonElement, result.srcRp, result.srcCp, result.capScale, result.sd);
    });

    srcRscsCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        rcCopy(srcRscsCopyEl as HTMLButtonElement, result.srcRs, result.srcCs, result.capScale, result.sd);
    });

    loadGammaCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        complexCopy(loadGammaCopyEl as HTMLButtonElement, result.loadGMag, result.loadGAng, result.sd);
    });

    loadGammaRiCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        complexCopy(loadGammaRiCopyEl as HTMLButtonElement, result.loadGRe, result.loadGIm, result.sd);
    });

    loadZCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        complexCopy(loadZCopyEl as HTMLButtonElement, result.loadZRe, result.loadZIm, result.sd);
    });

    loadRpcpCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        rcCopy(loadRpcpCopyEl as HTMLButtonElement, result.loadRp, result.loadCp, result.capScale, result.sd);
    });

    loadRscsCopyEl.addEventListener('click', (e) => {
        e.preventDefault();
        rcCopy(loadRscsCopyEl as HTMLButtonElement, result.loadRs, result.loadCs, result.capScale, result.sd);
    });

    setVals();
});
