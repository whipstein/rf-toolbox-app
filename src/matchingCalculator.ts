import { invoke } from '@tauri-apps/api/core';
import { printVal, printCvalRi } from './util';

let result: {
    mode: string;
    zsRe: number;
    zsIm: number;
    zlRe: number;
    zlIm: number;
    freq: number;
    z0: number;
    indQ: number;
    networkQ: number;
    impUnit: string;
    freqScale: string;
    capScale: string;
    indScale: string;
    sd: number;
    ellClHpC: number;
    ellClHpL: number;
    ellClHpQ: number;
    ellLcHpC: number;
    ellLcHpL: number;
    ellLcHpQ: number;
    ellClLpC: number;
    ellClLpL: number;
    ellClLpQ: number;
    ellLcLpC: number;
    ellLcLpL: number;
    ellLcLpQ: number;
    piLpCs: number;
    piLpCl: number;
    piLpL: number;
    piLpQ: number;
    piHpLs: number;
    piHpLl: number;
    piHpC: number;
    piHpQ: number;
    teeHpCs: number;
    teeHpCl: number;
    teeHpL: number;
    teeHpQ: number;
    teeLpLs: number;
    teeLpLl: number;
    teeLpC: number;
    teeLpQ: number;
    lp1Cs: number;
    lp1Cl: number;
    lp1Ls: number;
    lp1Ll: number;
    lp1Q: number;
    lp2Cs: number;
    lp2Cl: number;
    lp2Ls: number;
    lp2Ll: number;
    lp2Q: number;
    hp1Cs: number;
    hp1Cl: number;
    hp1Ls: number;
    hp1Ll: number;
    hp1Q: number;
    hp2Cs: number;
    hp2Cl: number;
    hp2Ls: number;
    hp2Ll: number;
    hp2Q: number;
    bp1Cs: number;
    bp1Cl: number;
    bp1Ls: number;
    bp1Ll: number;
    bp1Q: number;
    bp2Cs: number;
    bp2Cl: number;
    bp2Ls: number;
    bp2Ll: number;
    bp2Q: number;
    bp3Cs: number;
    bp3Cl: number;
    bp3Ls: number;
    bp3Ll: number;
    bp3Q: number;
    bp4Cs: number;
    bp4Cl: number;
    bp4Ls: number;
    bp4Ll: number;
    bp4Q: number;
    xfmrLp: number;
    xfmrLs: number;
    xfmrKm: number;
    xfmrQp: number;
    xfmrQs: number;
};

let impReturn: {
    src: {
        re: number;
        im: number;
    };
    load: {
        re: number;
        im: number;
    };
};

async function calcMatchingNetworks() {
    try {
        result = await invoke('calculate_matching_networks', {
            rs: result.zsRe,
            xs: result.zsIm,
            rl: result.zlRe,
            xl: result.zlIm,
            imp: result.impUnit,
            network_q: result.networkQ,
            ind_q: result.indQ,
            z0: result.z0,
            freq: result.freq,
            f_scale: result.freqScale,
            c_scale: result.capScale,
            l_scale: result.indScale,
            z_scale: result.mode,
            sd: result.sd,
        });
        console.log(result);

        if (zsEl != null) zsEl.innerHTML = 'Z<sub>S</sub> = ' + printCvalRi(result.zsRe, result.zsIm, '', ' Ω', result.sd);
        if (zlEl != null) zlEl.innerHTML = 'Z<sub>L</sub> = ' + printCvalRi(result.zlRe, result.zlIm, '', ' Ω', result.sd);

        if (xfmrLpEl != null) xfmrLpEl.innerHTML = '<div class="text_box">' + printVal(result.xfmrLp, result.indScale, 'H', result.sd) + '</div>';
        if (xfmrLsEl != null) xfmrLsEl.innerHTML = '<div class="text_box">' + printVal(result.xfmrLs, result.indScale, 'H', result.sd) + '</div>';
        if (xfmrKmEl != null) xfmrKmEl.innerHTML = '<div class="text_box">' + printVal(result.xfmrKm, '', '', result.sd) + '</div>';
        if (xfmrQpEl != null) xfmrQpEl.innerHTML = '<div class="text_box">' + printVal(result.xfmrQp, '', '', result.sd) + '</div>';
        if (xfmrQsEl != null) xfmrQsEl.innerHTML = '<div class="text_box">' + printVal(result.xfmrQs, '', '', result.sd) + '</div>';

        if (hp1CsEl != null) hp1CsEl.innerHTML = '<div class="text_box">' + printVal(result.hp1Cs, result.capScale, 'F', result.sd) + '</div>';
        if (hp1ClEl != null) hp1ClEl.innerHTML = '<div class="text_box">' + printVal(result.hp1Cl, result.capScale, 'F', result.sd) + '</div>';
        if (hp1LsEl != null) hp1LsEl.innerHTML = '<div class="text_box">' + printVal(result.hp1Ls, result.indScale, 'H', result.sd) + '</div>';
        if (hp1LlEl != null) hp1LlEl.innerHTML = '<div class="text_box">' + printVal(result.hp1Ll, result.indScale, 'H', result.sd) + '</div>';
        if (hp1QEl != null) hp1QEl.innerHTML = '<div class="text_box">' + printVal(result.hp1Q, '', '', result.sd) + '</div>';

        if (hp2CsEl != null) hp2CsEl.innerHTML = '<div class="text_box">' + printVal(result.hp2Cs, result.capScale, 'F', result.sd) + '</div>';
        if (hp2ClEl != null) hp2ClEl.innerHTML = '<div class="text_box">' + printVal(result.hp2Cl, result.capScale, 'F', result.sd) + '</div>';
        if (hp2LsEl != null) hp2LsEl.innerHTML = '<div class="text_box">' + printVal(result.hp2Ls, result.indScale, 'H', result.sd) + '</div>';
        if (hp2LlEl != null) hp2LlEl.innerHTML = '<div class="text_box">' + printVal(result.hp2Ll, result.indScale, 'H', result.sd) + '</div>';
        if (hp2QEl != null) hp2QEl.innerHTML = '<div class="text_box">' + printVal(result.hp2Q, '', '', result.sd) + '</div>';

        if (lp1CsEl != null) lp1CsEl.innerHTML = '<div class="text_box">' + printVal(result.lp1Cs, result.capScale, 'F', result.sd) + '</div>';
        if (lp1ClEl != null) lp1ClEl.innerHTML = '<div class="text_box">' + printVal(result.lp1Cl, result.capScale, 'F', result.sd) + '</div>';
        if (lp1LsEl != null) lp1LsEl.innerHTML = '<div class="text_box">' + printVal(result.lp1Ls, result.indScale, 'H', result.sd) + '</div>';
        if (lp1LlEl != null) lp1LlEl.innerHTML = '<div class="text_box">' + printVal(result.lp1Ll, result.indScale, 'H', result.sd) + '</div>';
        if (lp1QEl != null) lp1QEl.innerHTML = '<div class="text_box">' + printVal(result.lp1Q, '', '', result.sd) + '</div>';

        if (lp2CsEl != null) lp2CsEl.innerHTML = '<div class="text_box">' + printVal(result.lp2Cs, result.capScale, 'F', result.sd) + '</div>';
        if (lp2ClEl != null) lp2ClEl.innerHTML = '<div class="text_box">' + printVal(result.lp2Cl, result.capScale, 'F', result.sd) + '</div>';
        if (lp2LsEl != null) lp2LsEl.innerHTML = '<div class="text_box">' + printVal(result.lp2Ls, result.indScale, 'H', result.sd) + '</div>';
        if (lp2LlEl != null) lp2LlEl.innerHTML = '<div class="text_box">' + printVal(result.lp2Ll, result.indScale, 'H', result.sd) + '</div>';
        if (lp2QEl != null) lp2QEl.innerHTML = '<div class="text_box">' + printVal(result.lp2Q, '', '', result.sd) + '</div>';

        if (bp1CsEl != null) bp1CsEl.innerHTML = '<div class="text_box">' + printVal(result.bp1Cs, result.capScale, 'F', result.sd) + '</div>';
        if (bp1ClEl != null) bp1ClEl.innerHTML = '<div class="text_box">' + printVal(result.bp1Cl, result.capScale, 'F', result.sd) + '</div>';
        if (bp1LsEl != null) bp1LsEl.innerHTML = '<div class="text_box">' + printVal(result.bp1Ls, result.indScale, 'H', result.sd) + '</div>';
        if (bp1LlEl != null) bp1LlEl.innerHTML = '<div class="text_box">' + printVal(result.bp1Ll, result.indScale, 'H', result.sd) + '</div>';
        if (bp1QEl != null) bp1QEl.innerHTML = '<div class="text_box">' + printVal(result.bp1Q, '', '', result.sd) + '</div>';

        if (bp2CsEl != null) bp2CsEl.innerHTML = '<div class="text_box">' + printVal(result.bp2Cs, result.capScale, 'F', result.sd) + '</div>';
        if (bp2ClEl != null) bp2ClEl.innerHTML = '<div class="text_box">' + printVal(result.bp2Cl, result.capScale, 'F', result.sd) + '</div>';
        if (bp2LsEl != null) bp2LsEl.innerHTML = '<div class="text_box">' + printVal(result.bp2Ls, result.indScale, 'H', result.sd) + '</div>';
        if (bp2LlEl != null) bp2LlEl.innerHTML = '<div class="text_box">' + printVal(result.bp2Ll, result.indScale, 'H', result.sd) + '</div>';
        if (bp2QEl != null) bp2QEl.innerHTML = '<div class="text_box">' + printVal(result.bp2Q, '', '', result.sd) + '</div>';

        if (bp3CsEl != null) bp3CsEl.innerHTML = '<div class="text_box">' + printVal(result.bp3Cs, result.capScale, 'F', result.sd) + '</div>';
        if (bp3ClEl != null) bp3ClEl.innerHTML = '<div class="text_box">' + printVal(result.bp3Cl, result.capScale, 'F', result.sd) + '</div>';
        if (bp3LsEl != null) bp3LsEl.innerHTML = '<div class="text_box">' + printVal(result.bp3Ls, result.indScale, 'H', result.sd) + '</div>';
        if (bp3LlEl != null) bp3LlEl.innerHTML = '<div class="text_box">' + printVal(result.bp3Ll, result.indScale, 'H', result.sd) + '</div>';
        if (bp3QEl != null) bp3QEl.innerHTML = '<div class="text_box">' + printVal(result.bp3Q, '', '', result.sd) + '</div>';

        if (bp4CsEl != null) bp4CsEl.innerHTML = '<div class="text_box">' + printVal(result.bp4Cs, result.capScale, 'F', result.sd) + '</div>';
        if (bp4ClEl != null) bp4ClEl.innerHTML = '<div class="text_box">' + printVal(result.bp4Cl, result.capScale, 'F', result.sd) + '</div>';
        if (bp4LsEl != null) bp4LsEl.innerHTML = '<div class="text_box">' + printVal(result.bp4Ls, result.indScale, 'H', result.sd) + '</div>';
        if (bp4LlEl != null) bp4LlEl.innerHTML = '<div class="text_box">' + printVal(result.bp4Ll, result.indScale, 'H', result.sd) + '</div>';
        if (bp4QEl != null) bp4QEl.innerHTML = '<div class="text_box">' + printVal(result.bp4Q, '', '', result.sd) + '</div>';

        if (piLpCsEl != null) piLpCsEl.innerHTML = '<div class="text_box">' + printVal(result.piLpCs, result.capScale, 'F', result.sd) + '</div>';
        if (piLpClEl != null) piLpClEl.innerHTML = '<div class="text_box">' + printVal(result.piLpCl, result.capScale, 'F', result.sd) + '</div>';
        if (piLpLEl != null) piLpLEl.innerHTML = '<div class="text_box">' + printVal(result.piLpL, result.indScale, 'H', result.sd) + '</div>';
        if (piLpQLEl != null) {
            if (result.piLpL != null) {
                piLpQLEl.innerHTML = '<div class="text_box">' + printVal(result.piHpQ, '', '', result.sd) + '</div>';
            } else {
                piLpQLEl.innerHTML = '<div class="text_box">' + printVal(result.piLpL, '', '', result.sd) + '</div>';
            }
        }

        if (piHpLsEl != null) piHpLsEl.innerHTML = '<div class="text_box">' + printVal(result.piHpLs, result.indScale, 'H', result.sd) + '</div>';
        if (piHpLlEl != null) piHpLlEl.innerHTML = '<div class="text_box">' + printVal(result.piHpLl, result.indScale, 'H', result.sd) + '</div>';
        if (piHpCEl != null) piHpCEl.innerHTML = '<div class="text_box">' + printVal(result.piHpC, result.capScale, 'F', result.sd) + '</div>';
        if (piHpQLEl != null) {
            if (result.piHpC != null) {
                piHpQLEl.innerHTML = '<div class="text_box">' + printVal(result.piHpQ, '', '', result.sd) + '</div>';
            } else {
                piHpQLEl.innerHTML = '<div class="text_box">' + printVal(result.piHpC, '', '', result.sd) + '</div>';
            }
        }

        if (teeHpCsEl != null) teeHpCsEl.innerHTML = '<div class="text_box">' + printVal(result.teeHpCs, result.capScale, 'F', result.sd) + '</div>';
        if (teeHpClEl != null) teeHpClEl.innerHTML = '<div class="text_box">' + printVal(result.teeHpCl, result.capScale, 'F', result.sd) + '</div>';
        if (teeHpLEl != null) teeHpLEl.innerHTML = '<div class="text_box">' + printVal(result.teeHpL, result.indScale, 'H', result.sd) + '</div>';
        if (teeHpQLEl != null) {
            if (result.teeHpL != null) {
                teeHpQLEl.innerHTML = '<div class="text_box">' + printVal(result.teeLpQ, '', '', result.sd) + '</div>';
            } else {
                teeHpQLEl.innerHTML = '<div class="text_box">' + printVal(result.teeHpL, '', '', result.sd) + '</div>';
            }
        }

        if (teeLpLsEl != null) teeLpLsEl.innerHTML = '<div class="text_box">' + printVal(result.teeLpLs, result.indScale, 'H', result.sd) + '</div>';
        if (teeLpLlEl != null) teeLpLlEl.innerHTML = '<div class="text_box">' + printVal(result.teeLpLl, result.indScale, 'H', result.sd) + '</div>';
        if (teeLpCEl != null) teeLpCEl.innerHTML = '<div class="text_box">' + printVal(result.teeLpC, result.capScale, 'F', result.sd) + '</div>';
        if (teeLpQLEl != null) {
            if (result.teeLpC != null) {
                teeLpQLEl.innerHTML = '<div class="text_box">' + printVal(result.teeLpQ, '', '', result.sd) + '</div>';
            } else {
                teeLpQLEl.innerHTML = '<div class="text_box">' + printVal(result.teeLpC, '', '', result.sd) + '</div>';
            }
        }

        if (ellLcHpCEl != null)
            ellLcHpCEl.innerHTML = '<div class="text_box">' + printVal(result.ellLcHpC, result.capScale, 'F', result.sd) + '</div>';
        if (ellLcHpLEl != null)
            ellLcHpLEl.innerHTML = '<div class="text_box">' + printVal(result.ellLcHpL, result.indScale, 'H', result.sd) + '</div>';
        if (ellLcHpQEl != null) ellLcHpQEl.innerHTML = '<div class="text_box">' + printVal(result.ellLcHpQ, '', '', result.sd) + '</div>';

        if (ellClHpCEl != null)
            ellClHpCEl.innerHTML = '<div class="text_box">' + printVal(result.ellClHpC, result.capScale, 'F', result.sd) + '</div>';
        if (ellClHpLEl != null)
            ellClHpLEl.innerHTML = '<div class="text_box">' + printVal(result.ellClHpL, result.indScale, 'H', result.sd) + '</div>';
        if (ellClHpQEl != null) ellClHpQEl.innerHTML = '<div class="text_box">' + printVal(result.ellClHpQ, '', '', result.sd) + '</div>';

        if (ellLcLpCEl != null)
            ellLcLpCEl.innerHTML = '<div class="text_box">' + printVal(result.ellLcLpC, result.capScale, 'F', result.sd) + '</div>';
        if (ellLcLpLEl != null)
            ellLcLpLEl.innerHTML = '<div class="text_box">' + printVal(result.ellLcLpL, result.indScale, 'H', result.sd) + '</div>';
        if (ellLcLpQEl != null) ellLcLpQEl.innerHTML = '<div class="text_box">' + printVal(result.ellLcLpQ, '', '', result.sd) + '</div>';

        if (ellClLpCEl != null)
            ellClLpCEl.innerHTML = '<div class="text_box">' + printVal(result.ellClLpC, result.capScale, 'F', result.sd) + '</div>';
        if (ellClLpLEl != null)
            ellClLpLEl.innerHTML = '<div class="text_box">' + printVal(result.ellClLpL, result.indScale, 'H', result.sd) + '</div>';
        if (ellClLpQEl != null) ellClLpQEl.innerHTML = '<div class="text_box">' + printVal(result.ellClLpQ, '', '', result.sd) + '</div>';
    } catch (err) {
        console.log('ERROR: ' + err);
        var txt = '<div class="text_box" style="color: red;">ERROR</div>';

        if (zsEl != null) zsEl.innerHTML = txt;
        if (zlEl != null) zlEl.innerHTML = txt;

        if (hp1CsEl != null) hp1CsEl.innerHTML = txt;
        if (hp1ClEl != null) hp1ClEl.innerHTML = txt;
        if (hp1LsEl != null) hp1LsEl.innerHTML = txt;
        if (hp1LlEl != null) hp1LlEl.innerHTML = txt;
        if (hp1QEl != null) hp1QEl.innerHTML = txt;

        if (hp2CsEl != null) hp2CsEl.innerHTML = txt;
        if (hp2ClEl != null) hp2ClEl.innerHTML = txt;
        if (hp2LsEl != null) hp2LsEl.innerHTML = txt;
        if (hp2LlEl != null) hp2LlEl.innerHTML = txt;
        if (hp2QEl != null) hp2QEl.innerHTML = txt;

        if (lp1CsEl != null) lp1CsEl.innerHTML = txt;
        if (lp1ClEl != null) lp1ClEl.innerHTML = txt;
        if (lp1LsEl != null) lp1LsEl.innerHTML = txt;
        if (lp1LlEl != null) lp1LlEl.innerHTML = txt;
        if (lp1QEl != null) lp1QEl.innerHTML = txt;

        if (lp2CsEl != null) lp2CsEl.innerHTML = txt;
        if (lp2ClEl != null) lp2ClEl.innerHTML = txt;
        if (lp2LsEl != null) lp2LsEl.innerHTML = txt;
        if (lp2LlEl != null) lp2LlEl.innerHTML = txt;
        if (lp2QEl != null) lp2QEl.innerHTML = txt;

        if (bp1CsEl != null) bp1CsEl.innerHTML = txt;
        if (bp1ClEl != null) bp1ClEl.innerHTML = txt;
        if (bp1LsEl != null) bp1LsEl.innerHTML = txt;
        if (bp1LlEl != null) bp1LlEl.innerHTML = txt;
        if (bp1QEl != null) bp1QEl.innerHTML = txt;

        if (bp2CsEl != null) bp2CsEl.innerHTML = txt;
        if (bp2ClEl != null) bp2ClEl.innerHTML = txt;
        if (bp2LsEl != null) bp2LsEl.innerHTML = txt;
        if (bp2LlEl != null) bp2LlEl.innerHTML = txt;
        if (bp2QEl != null) bp2QEl.innerHTML = txt;

        if (bp3CsEl != null) bp3CsEl.innerHTML = txt;
        if (bp3ClEl != null) bp3ClEl.innerHTML = txt;
        if (bp3LsEl != null) bp3LsEl.innerHTML = txt;
        if (bp3LlEl != null) bp3LlEl.innerHTML = txt;
        if (bp3QEl != null) bp3QEl.innerHTML = txt;

        if (bp4CsEl != null) bp4CsEl.innerHTML = txt;
        if (bp4ClEl != null) bp4ClEl.innerHTML = txt;
        if (bp4LsEl != null) bp4LsEl.innerHTML = txt;
        if (bp4LlEl != null) bp4LlEl.innerHTML = txt;
        if (bp4QEl != null) bp4QEl.innerHTML = txt;

        if (piLpCsEl != null) piLpCsEl.innerHTML = txt;
        if (piLpClEl != null) piLpClEl.innerHTML = txt;
        if (piLpLEl != null) piLpLEl.innerHTML = txt;
        if (piLpQLEl != null) piLpQLEl.innerHTML = txt;

        if (piHpLsEl != null) piHpLsEl.innerHTML = txt;
        if (piHpLlEl != null) piHpLlEl.innerHTML = txt;
        if (piHpCEl != null) piHpCEl.innerHTML = txt;
        if (piHpQLEl != null) piHpQLEl.innerHTML = txt;

        if (teeHpCsEl != null) teeHpCsEl.innerHTML = txt;
        if (teeHpClEl != null) teeHpClEl.innerHTML = txt;
        if (teeHpLEl != null) teeHpLEl.innerHTML = txt;
        if (teeHpQLEl != null) teeHpQLEl.innerHTML = txt;

        if (teeLpLsEl != null) teeLpLsEl.innerHTML = txt;
        if (teeLpLlEl != null) teeLpLlEl.innerHTML = txt;
        if (teeLpCEl != null) teeLpCEl.innerHTML = txt;
        if (teeLpQLEl != null) teeLpQLEl.innerHTML = txt;

        if (ellLcHpCEl != null) ellLcHpCEl.innerHTML = txt;
        if (ellLcHpLEl != null) ellLcHpLEl.innerHTML = txt;
        if (ellLcHpQEl != null) ellLcHpQEl.innerHTML = txt;

        if (ellClHpCEl != null) ellClHpCEl.innerHTML = txt;
        if (ellClHpLEl != null) ellClHpLEl.innerHTML = txt;
        if (ellClHpQEl != null) ellClHpQEl.innerHTML = txt;

        if (ellLcLpCEl != null) ellLcLpCEl.innerHTML = txt;
        if (ellLcLpLEl != null) ellLcLpLEl.innerHTML = txt;
        if (ellLcLpQEl != null) ellLcLpQEl.innerHTML = txt;

        if (ellClLpCEl != null) ellClLpCEl.innerHTML = txt;
        if (ellClLpLEl != null) ellClLpLEl.innerHTML = txt;
        if (ellClLpQEl != null) ellClLpQEl.innerHTML = txt;
    }
}

async function changeImp() {
    let impOut: string = '';
    if (impUnitEl != null) impOut = impUnitEl.value;
    try {
        impReturn = await invoke('change_impedance', {
            rs: result.zsRe,
            xs: result.zsIm,
            rl: result.zlRe,
            xl: result.zlIm,
            imp_in: result.impUnit,
            imp_out: impOut,
            z0: result.z0,
            freq: result.freq,
            f_scale: result.freqScale,
            c_scale: result.capScale,
        });
        result.impUnit = impOut;
        result.zsRe = impReturn.src.re;
        result.zsIm = impReturn.src.im;
        result.zlRe = impReturn.load.re;
        result.zlIm = impReturn.load.im;

        switch (result.impUnit) {
            case 'zri':
                z_label = 'Z';
                r_label = '+';
                x_label = 'jΩ';
                break;
            case 'yri':
                z_label = 'Y';
                r_label = '+';
                x_label = 'jS';
                break;
            case 'gma':
                z_label = 'Γ';
                r_label = '&ang;';
                x_label = '&deg;';
                break;
            case 'gri':
                z_label = 'Γ';
                r_label = '+';
                x_label = 'j';
                break;
            case 'rc':
                let unit: string = '';
                switch (result.capScale) {
                    case 'milli':
                        unit = 'mF';
                        break;
                    case 'micro':
                        unit = 'uF';
                        break;
                    case 'nano':
                        unit = 'nF';
                        break;
                    case 'pico':
                        unit = 'pF';
                        break;
                    case 'femto':
                        unit = 'fF';
                        break;
                }
                z_label = 'RC';
                r_label = 'Ω';
                x_label = unit;
                break;
        }

        if (zsLabelEl != null) zsLabelEl.innerHTML = z_label;
        if (zlLabelEl != null) zlLabelEl.innerHTML = z_label;
        if (rsLabelEl != null) rsLabelEl.innerHTML = r_label;
        if (xsLabelEl != null) xsLabelEl.innerHTML = x_label;
        if (rlLabelEl != null) rlLabelEl.innerHTML = r_label;
        if (xlLabelEl != null) xlLabelEl.innerHTML = x_label;

        if (rsEl != null) rsEl.value = printVal(result.zsRe, '', '', result.sd);
        if (xsEl != null) xsEl.value = printVal(result.zsIm, '', '', result.sd);
        if (rlEl != null) rlEl.value = printVal(result.zlRe, '', '', result.sd);
        if (xlEl != null) xlEl.value = printVal(result.zlIm, '', '', result.sd);

        console.log(result);

        await calcMatchingNetworks();
    } catch (err) {
        console.log('ERROR: ' + err);
        var txt = '<div class="text_box" style="color: red;">ERROR</div>';
        if (rsEl != null) rsEl.value = txt;
        if (xsEl != null) xsEl.value = txt;
        if (rlEl != null) rlEl.value = txt;
        if (xlEl != null) xlEl.value = txt;
    }
}

function changeUnit() {
    updateImp();
}

function updateImp() {
    getVals();
    calcMatchingNetworks();
}

function getVals() {
    if (sigDigitsEl != null) result.sd = parseInt(sigDigitsEl.value);
    if (modeUnitEl != null) result.mode = modeUnitEl.value;
    if (capScaleEl != null) result.capScale = capScaleEl.value;
    if (indScaleEl != null) result.indScale = indScaleEl.value;
    if (freqScaleEl != null) result.freqScale = freqScaleEl.value;
    if (impUnitEl != null) result.impUnit = impUnitEl.value;
    if (z0El != null) result.z0 = parseFloat(z0El.value);
    if (qNetEl != null) result.networkQ = parseFloat(qNetEl.value);
    if (qEl != null) result.indQ = parseFloat(qEl.value);
    if (freqEl != null) result.freq = parseFloat(freqEl.value);
    if (rsEl != null) result.zsRe = parseFloat(rsEl.value);
    if (xsEl != null) result.zsIm = parseFloat(xsEl.value);
    if (rlEl != null) result.zlRe = parseFloat(rlEl.value);
    if (xlEl != null) result.zlIm = parseFloat(xlEl.value);
}

async function setVals() {
    try {
        result = await invoke('get_matching_network_state');
        console.log(result);
        if (sigDigitsEl != null) sigDigitsEl.value = result.sd.toString();
        if (modeUnitEl != null) modeUnitEl.value = result.mode;
        if (capScaleEl != null) capScaleEl.value = result.capScale;
        if (indScaleEl != null) indScaleEl.value = result.indScale;
        if (freqScaleEl != null) freqScaleEl.value = result.freqScale;
        if (impUnitEl != null) impUnitEl.value = result.impUnit;
        if (z0El != null) z0El.value = result.z0.toString();
        if (qNetEl != null) qNetEl.value = result.networkQ.toString();
        if (qEl != null) qEl.value = result.indQ.toString();
        if (freqEl != null) freqEl.value = result.freq.toString();
        if (rsEl != null) rsEl.value = result.zsRe.toString();
        if (xsEl != null) xsEl.value = result.zsIm.toString();
        if (rlEl != null) rlEl.value = result.zlRe.toString();
        if (xlEl != null) xlEl.value = result.zlIm.toString();
    } catch (err) {
        console.log('ERROR: ' + err);
    }
}

let sigDigitsEl: HTMLInputElement | null,
    modeUnitEl: HTMLInputElement | null,
    capScaleEl: HTMLInputElement | null,
    indScaleEl: HTMLInputElement | null,
    freqScaleEl: HTMLInputElement | null,
    impUnitEl: HTMLInputElement | null,
    z0El: HTMLInputElement | null,
    qNetEl: HTMLInputElement | null,
    qEl: HTMLInputElement | null,
    freqEl: HTMLInputElement | null,
    rsLabelEl: HTMLInputElement | null,
    rsEl: HTMLInputElement | null,
    xsLabelEl: HTMLInputElement | null,
    xsEl: HTMLInputElement | null,
    rlLabelEl: HTMLInputElement | null,
    rlEl: HTMLInputElement | null,
    xlLabelEl: HTMLInputElement | null,
    xlEl: HTMLInputElement | null,
    calcEl: HTMLButtonElement | null,
    zsLabelEl: HTMLInputElement | null,
    zsEl: HTMLInputElement | null,
    zlLabelEl: HTMLInputElement | null,
    zlEl: HTMLInputElement | null;
let z_label: string, r_label: string, x_label: string;
// let rs: number, xs: number, rl: number, xl: number;
// let ellClHpCCopy: HTMLButtonElement | null, ellClHpLCopy: HTMLButtonElement | null, ellClHpAllCopy: HTMLButtonElement | null, ellLcHpCCopy: HTMLButtonElement | null, ellLcHpLCopy: HTMLButtonElement | null, ellLcHpAllCopy: HTMLButtonElement | null, ellClLpCCopy: HTMLButtonElement | null, ellClLpLCopy: HTMLButtonElement | null, ellClLpAllCopy: HTMLButtonElement | null, ellLcLpCCopy: HTMLButtonElement | null, ellLcLpLCopy: HTMLButtonElement | null, ellLcLpAllCopy: HTMLButtonElement | null;
// let ellClHpqCCopy: HTMLButtonElement | null, ellClHpqLCopy: HTMLButtonElement | null, ellClHpqAllCopy: HTMLButtonElement | null, ellLcHpqCCopy: HTMLButtonElement | null, ellLcHpqLCopy: HTMLButtonElement | null, ellLcHpqAllCopy: HTMLButtonElement | null, ellClLpqCCopy: HTMLButtonElement | null, ellClLpqLCopy: HTMLButtonElement | null, ellClLpqAllCopy: HTMLButtonElement | null, ellLcLpqCCopy: HTMLButtonElement | null, ellLcLpqLCopy: HTMLButtonElement | null, ellLcLpqAllCopy: HTMLButtonElement | null;
// let piHpCCopyEl: HTMLButtonElement | null, piLpCsCopyEl: HTMLButtonElement | null, piLpClCopyEl: HTMLButtonElement | null, piLpLCopyEl: HTMLButtonElement | null, piHpLsCopyEl: HTMLButtonElement | null, piHpLlCopyEl: HTMLButtonElement | null, piHpAllCopyEl: HTMLButtonElement | null, piLpAllCopyEl;
// let teeLpCCopyEl: HTMLButtonElement | null, teeHpCsCopyEl: HTMLButtonElement | null, teeHpClCopyEl: HTMLButtonElement | null, teeHpLCopyEl: HTMLButtonElement | null, teeLpLsCopyEl: HTMLButtonElement | null, teeLpLlCopyEl: HTMLButtonElement | null, teeHpAllCopyEl: HTMLButtonElement | null, teeLpAllCopyEl;
// let hp1CsCopyEl: HTMLButtonElement | null, hp1ClCopyEl: HTMLButtonElement | null, hp1LsCopyEl: HTMLButtonElement | null, hp1LlCopyEl: HTMLButtonElement | null, hp1AllCopyEl: HTMLButtonElement | null, hp2CsCopyEl: HTMLButtonElement | null, hp2ClCopyEl: HTMLButtonElement | null, hp2LsCopyEl: HTMLButtonElement | null, hp2LlCopyEl: HTMLButtonElement | null, hp2AllCopyEl;
// let lp1CsCopyEl: HTMLButtonElement | null, lp1ClCopyEl: HTMLButtonElement | null, lp1LsCopyEl: HTMLButtonElement | null, lp1LlCopyEl: HTMLButtonElement | null, lp1AllCopyEl: HTMLButtonElement | null, lp2CsCopyEl: HTMLButtonElement | null, lp2ClCopyEl: HTMLButtonElement | null, lp2LsCopyEl: HTMLButtonElement | null, lp2LlCopyEl: HTMLButtonElement | null, lp2AllCopyEl;
// let bp1CsCopyEl: HTMLButtonElement | null, bp1ClCopyEl: HTMLButtonElement | null, bp1LsCopyEl: HTMLButtonElement | null, bp1LlCopyEl: HTMLButtonElement | null, bp1AllCopyEl: HTMLButtonElement | null, bp2CsCopyEl: HTMLButtonElement | null, bp2ClCopyEl: HTMLButtonElement | null, bp2LsCopyEl: HTMLButtonElement | null, bp2LlCopyEl: HTMLButtonElement | null, bp2AllCopyEl;
// let bp3CsCopyEl: HTMLButtonElement | null, bp3ClCopyEl: HTMLButtonElement | null, bp3LsCopyEl: HTMLButtonElement | null, bp3LlCopyEl: HTMLButtonElement | null, bp3AllCopyEl: HTMLButtonElement | null, bp4CsCopyEl: HTMLButtonElement | null, bp4ClCopyEl: HTMLButtonElement | null, bp4LsCopyEl: HTMLButtonElement | null, bp4LlCopyEl: HTMLButtonElement | null, bp4AllCopyEl;
let ellClHpCEl: HTMLOutputElement | null,
    ellClHpLEl: HTMLOutputElement | null,
    ellClHpQEl: HTMLOutputElement | null,
    ellLcHpCEl: HTMLOutputElement | null,
    ellLcHpLEl: HTMLOutputElement | null,
    ellLcHpQEl: HTMLOutputElement | null,
    ellClLpCEl: HTMLOutputElement | null,
    ellClLpLEl: HTMLOutputElement | null,
    ellClLpQEl: HTMLOutputElement | null,
    ellLcLpCEl: HTMLOutputElement | null,
    ellLcLpLEl: HTMLOutputElement | null,
    ellLcLpQEl: HTMLOutputElement | null;
let piLpCsEl: HTMLOutputElement | null, piLpClEl: HTMLOutputElement | null, piLpLEl: HTMLOutputElement | null, piLpQLEl: HTMLOutputElement | null;
let piHpLsEl: HTMLOutputElement | null, piHpLlEl: HTMLOutputElement | null, piHpCEl: HTMLOutputElement | null, piHpQLEl: HTMLOutputElement | null;
let teeLpLsEl: HTMLOutputElement | null, teeLpLlEl: HTMLOutputElement | null, teeLpCEl: HTMLOutputElement | null, teeLpQLEl: HTMLOutputElement | null;
let teeHpCsEl: HTMLOutputElement | null, teeHpClEl: HTMLOutputElement | null, teeHpLEl: HTMLOutputElement | null, teeHpQLEl: HTMLOutputElement | null;
let lp1CsEl: HTMLOutputElement | null,
    lp1ClEl: HTMLOutputElement | null,
    lp1LsEl: HTMLOutputElement | null,
    lp1LlEl: HTMLOutputElement | null,
    lp1QEl: HTMLOutputElement | null,
    lp2CsEl: HTMLOutputElement | null,
    lp2ClEl: HTMLOutputElement | null,
    lp2LsEl: HTMLOutputElement | null,
    lp2LlEl: HTMLOutputElement | null,
    lp2QEl: HTMLOutputElement | null;
let hp1CsEl: HTMLOutputElement | null,
    hp1ClEl: HTMLOutputElement | null,
    hp1LsEl: HTMLOutputElement | null,
    hp1LlEl: HTMLOutputElement | null,
    hp1QEl: HTMLOutputElement | null,
    hp2CsEl: HTMLOutputElement | null,
    hp2ClEl: HTMLOutputElement | null,
    hp2LsEl: HTMLOutputElement | null,
    hp2LlEl: HTMLOutputElement | null,
    hp2QEl: HTMLOutputElement | null;
let bp1CsEl: HTMLOutputElement | null,
    bp1ClEl: HTMLOutputElement | null,
    bp1LsEl: HTMLOutputElement | null,
    bp1LlEl: HTMLOutputElement | null,
    bp1QEl: HTMLOutputElement | null,
    bp2CsEl: HTMLOutputElement | null,
    bp2ClEl: HTMLOutputElement | null,
    bp2LsEl: HTMLOutputElement | null,
    bp2LlEl: HTMLOutputElement | null,
    bp2QEl: HTMLOutputElement | null;
let bp3CsEl: HTMLOutputElement | null,
    bp3ClEl: HTMLOutputElement | null,
    bp3LsEl: HTMLOutputElement | null,
    bp3LlEl: HTMLOutputElement | null,
    bp3QEl: HTMLOutputElement | null,
    bp4CsEl: HTMLOutputElement | null,
    bp4ClEl: HTMLOutputElement | null,
    bp4LsEl: HTMLOutputElement | null,
    bp4LlEl: HTMLOutputElement | null,
    bp4QEl: HTMLOutputElement | null;
let xfmrLpEl: HTMLOutputElement | null,
    xfmrLsEl: HTMLOutputElement | null,
    xfmrKmEl: HTMLOutputElement | null,
    xfmrQpEl: HTMLOutputElement | null,
    xfmrQsEl: HTMLOutputElement | null;

window.addEventListener('DOMContentLoaded', () => {
    z_label = 'Z';
    r_label = '+';
    x_label = 'jΩ';
    // zsRe = 100;
    // xs = 0;
    // rl = 100;
    // xl = 0;

    sigDigitsEl = document.getElementById('sigDigits') as HTMLInputElement;
    modeUnitEl = document.getElementById('modeUnit') as HTMLInputElement;
    capScaleEl = document.getElementById('capScale') as HTMLInputElement;
    indScaleEl = document.getElementById('indScale') as HTMLInputElement;
    freqScaleEl = document.getElementById('freqScale') as HTMLInputElement;
    impUnitEl = document.getElementById('impUnit') as HTMLInputElement;
    z0El = document.getElementById('z0') as HTMLInputElement;
    qNetEl = document.getElementById('networkQ') as HTMLInputElement;
    qEl = document.getElementById('indQ') as HTMLInputElement;
    freqEl = document.getElementById('freq') as HTMLInputElement;
    rsLabelEl = document.getElementById('rsLabel') as HTMLInputElement;
    rsEl = document.getElementById('rs') as HTMLInputElement;
    xsLabelEl = document.getElementById('xsLabel') as HTMLInputElement;
    xsEl = document.getElementById('xs') as HTMLInputElement;
    rlLabelEl = document.getElementById('rlLabel') as HTMLInputElement;
    rlEl = document.getElementById('rl') as HTMLInputElement;
    xlLabelEl = document.getElementById('xlLabel') as HTMLInputElement;
    xlEl = document.getElementById('xl') as HTMLInputElement;
    calcEl = document.getElementById('calc') as HTMLButtonElement;
    zsLabelEl = document.getElementById('zsLabel') as HTMLInputElement;
    zsEl = document.getElementById('zs') as HTMLInputElement;
    // zsPasteEl = document.getElementById("zsPaste") as HTMLButtonElement;
    zlLabelEl = document.getElementById('zlLabel') as HTMLInputElement;
    zlEl = document.getElementById('zl') as HTMLInputElement;
    // zlPasteEl = document.getElementById("zlPaste") as HTMLButtonElement;

    ellClHpCEl = document.getElementById('ellClHpCVal') as HTMLOutputElement;
    ellClHpLEl = document.getElementById('ellClHpLVal') as HTMLOutputElement;
    ellClHpQEl = document.getElementById('ellClHpQVal') as HTMLOutputElement;
    // ellClHpCCopy = document.getElementById("ellClHpCCopy") as HTMLButtonElement;
    // ellClHpLCopy = document.getElementById("ellClHpLCopy") as HTMLButtonElement;
    // ellClHpAllCopy = document.getElementById("ellClHpAllCopy") as HTMLButtonElement;

    ellLcHpCEl = document.getElementById('ellLcHpCVal') as HTMLOutputElement;
    ellLcHpLEl = document.getElementById('ellLcHpLVal') as HTMLOutputElement;
    ellLcHpQEl = document.getElementById('ellLcHpQVal') as HTMLOutputElement;
    // ellLcHpCCopy = document.getElementById("ellLcHpCCopy") as HTMLButtonElement;
    // ellLcHpLCopy = document.getElementById("ellLcHpLCopy") as HTMLButtonElement;
    // ellLcHpAllCopy = document.getElementById("ellLcHpAllCopy") as HTMLButtonElement;

    ellClLpCEl = document.getElementById('ellClLpCVal') as HTMLOutputElement;
    ellClLpLEl = document.getElementById('ellClLpLVal') as HTMLOutputElement;
    ellClLpQEl = document.getElementById('ellClLpQVal') as HTMLOutputElement;
    // ellClLpCCopy = document.getElementById("ellClLpCCopy") as HTMLButtonElement;
    // ellClLpLCopy = document.getElementById("ellClLpLCopy") as HTMLButtonElement;
    // ellClLpAllCopy = document.getElementById("ellClLpAllCopy") as HTMLButtonElement;

    ellLcLpCEl = document.getElementById('ellLcLpCVal') as HTMLOutputElement;
    ellLcLpLEl = document.getElementById('ellLcLpLVal') as HTMLOutputElement;
    ellLcLpQEl = document.getElementById('ellLcLpQVal') as HTMLOutputElement;
    // ellLcLpCCopy = document.getElementById("ellLcLpCCopy") as HTMLButtonElement;
    // ellLcLpLCopy = document.getElementById("ellLcLpLCopy") as HTMLButtonElement;
    // ellLcLpAllCopy = document.getElementById("ellLcLpAllCopy") as HTMLButtonElement;

    // ellClHpqCCopy = document.getElementById("ellClqHpCCopy") as HTMLButtonElement;
    // ellClHpqLCopy = document.getElementById("ellClqHpLCopy") as HTMLButtonElement;
    // ellClHpqAllCopy = document.getElementById("ellClqHpAllCopy") as HTMLButtonElement;

    // ellLcHpqCCopy = document.getElementById("ellLcqHpCCopy") as HTMLButtonElement;
    // ellLcHpqLCopy = document.getElementById("ellLcqHpLCopy") as HTMLButtonElement;
    // ellLcHpqAllCopy = document.getElementById("ellLcqHpAllCopy") as HTMLButtonElement;

    // ellClLpqCCopy = document.getElementById("ellClqLpCCopy") as HTMLButtonElement;
    // ellClLpqLCopy = document.getElementById("ellClqLpLCopy") as HTMLButtonElement;
    // ellClLpqAllCopy = document.getElementById("ellClqLpAllCopy") as HTMLButtonElement;

    // ellLcLpqCCopy = document.getElementById("ellLcqLpCCopy") as HTMLButtonElement;
    // ellLcLpqLCopy = document.getElementById("ellLcqLpLCopy") as HTMLButtonElement;
    // ellLcLpqAllCopy = document.getElementById("ellLcqLpAllCopy") as HTMLButtonElement;

    piLpCsEl = document.getElementById('piLpCsVal') as HTMLOutputElement;
    piLpClEl = document.getElementById('piLpClVal') as HTMLOutputElement;
    piLpLEl = document.getElementById('piLpLVal') as HTMLOutputElement;
    piLpQLEl = document.getElementById('piLpQVal') as HTMLOutputElement;
    // piLpCsCopyEl = document.getElementById("piLpCsCopy") as HTMLButtonElement;
    // piLpClCopyEl = document.getElementById("piLpClCopy") as HTMLButtonElement;
    // piLpLCopyEl = document.getElementById("piLpLCopy") as HTMLButtonElement;
    // piLpAllCopyEl = document.getElementById("piLpAllCopy") as HTMLButtonElement;

    piHpLsEl = document.getElementById('piHpLsVal') as HTMLOutputElement;
    piHpLlEl = document.getElementById('piHpLlVal') as HTMLOutputElement;
    piHpCEl = document.getElementById('piHpCVal') as HTMLOutputElement;
    piHpQLEl = document.getElementById('piHpQVal') as HTMLOutputElement;
    // piHpCCopyEl = document.getElementById("piHpCCopy") as HTMLButtonElement;
    // piHpLsCopyEl = document.getElementById("piHpLsCopy") as HTMLButtonElement;
    // piHpLlCopyEl = document.getElementById("piHpLlCopy") as HTMLButtonElement;
    // piHpAllCopyEl = document.getElementById("piHpAllCopy") as HTMLButtonElement;

    teeLpLsEl = document.getElementById('teeLpLsVal') as HTMLOutputElement;
    teeLpLlEl = document.getElementById('teeLpLlVal') as HTMLOutputElement;
    teeLpCEl = document.getElementById('teeLpCVal') as HTMLOutputElement;
    teeLpQLEl = document.getElementById('teeLpQVal') as HTMLOutputElement;
    // teeLpLsCopyEl = document.getElementById("teeLpLsCopy") as HTMLButtonElement;
    // teeLpLlCopyEl = document.getElementById("teeLpLlCopy") as HTMLButtonElement;
    // teeLpCCopyEl = document.getElementById("teeLpCCopy") as HTMLButtonElement;
    // teeLpAllCopyEl = document.getElementById("teeLpAllCopy") as HTMLButtonElement;

    teeHpCsEl = document.getElementById('teeHpCsVal') as HTMLOutputElement;
    teeHpClEl = document.getElementById('teeHpClVal') as HTMLOutputElement;
    teeHpLEl = document.getElementById('teeHpLVal') as HTMLOutputElement;
    teeHpQLEl = document.getElementById('teeHpQVal') as HTMLOutputElement;
    // teeHpCsCopyEl = document.getElementById("teeHpCsCopy") as HTMLButtonElement;
    // teeHpClCopyEl = document.getElementById("teeHpClCopy") as HTMLButtonElement;
    // teeHpLCopyEl = document.getElementById("teeHpLCopy") as HTMLButtonElement;
    // teeHpAllCopyEl = document.getElementById("teeHpAllCopy") as HTMLButtonElement;

    hp1CsEl = document.getElementById('hp1CsVal') as HTMLOutputElement;
    hp1ClEl = document.getElementById('hp1ClVal') as HTMLOutputElement;
    hp1LsEl = document.getElementById('hp1LsVal') as HTMLOutputElement;
    hp1LlEl = document.getElementById('hp1LlVal') as HTMLOutputElement;
    hp1QEl = document.getElementById('hp1QVal') as HTMLOutputElement;
    // hp1CsCopyEl = document.getElementById("hp1CsCopy") as HTMLButtonElement;
    // hp1ClCopyEl = document.getElementById("hp1ClCopy") as HTMLButtonElement;
    // hp1LsCopyEl = document.getElementById("hp1LsCopy") as HTMLButtonElement;
    // hp1LlCopyEl = document.getElementById("hp1LlCopy") as HTMLButtonElement;
    // hp1AllCopyEl = document.getElementById("hp1AllCopy") as HTMLButtonElement;

    hp2CsEl = document.getElementById('hp2CsVal') as HTMLOutputElement;
    hp2ClEl = document.getElementById('hp2ClVal') as HTMLOutputElement;
    hp2LsEl = document.getElementById('hp2LsVal') as HTMLOutputElement;
    hp2LlEl = document.getElementById('hp2LlVal') as HTMLOutputElement;
    hp2QEl = document.getElementById('hp2QVal') as HTMLOutputElement;
    // hp2CsCopyEl = document.getElementById("hp2CsCopy") as HTMLButtonElement;
    // hp2ClCopyEl = document.getElementById("hp2ClCopy") as HTMLButtonElement;
    // hp2LsCopyEl = document.getElementById("hp2LsCopy") as HTMLButtonElement;
    // hp2LlCopyEl = document.getElementById("hp2LlCopy") as HTMLButtonElement;
    // hp2AllCopyEl = document.getElementById("hp2AllCopy") as HTMLButtonElement;

    lp1CsEl = document.getElementById('lp1CsVal') as HTMLOutputElement;
    lp1ClEl = document.getElementById('lp1ClVal') as HTMLOutputElement;
    lp1LsEl = document.getElementById('lp1LsVal') as HTMLOutputElement;
    lp1LlEl = document.getElementById('lp1LlVal') as HTMLOutputElement;
    lp1QEl = document.getElementById('lp1QVal') as HTMLOutputElement;
    // lp1CsCopyEl = document.getElementById("lp1CsCopy") as HTMLButtonElement;
    // lp1ClCopyEl = document.getElementById("lp1ClCopy") as HTMLButtonElement;
    // lp1LsCopyEl = document.getElementById("lp1LsCopy") as HTMLButtonElement;
    // lp1LlCopyEl = document.getElementById("lp1LlCopy") as HTMLButtonElement;
    // lp1AllCopyEl = document.getElementById("lp1AllCopy") as HTMLButtonElement;

    lp2CsEl = document.getElementById('lp2CsVal') as HTMLOutputElement;
    lp2ClEl = document.getElementById('lp2ClVal') as HTMLOutputElement;
    lp2LsEl = document.getElementById('lp2LsVal') as HTMLOutputElement;
    lp2LlEl = document.getElementById('lp2LlVal') as HTMLOutputElement;
    lp2QEl = document.getElementById('lp2QVal') as HTMLOutputElement;
    // lp2CsCopyEl = document.getElementById("lp2CsCopy") as HTMLButtonElement;
    // lp2ClCopyEl = document.getElementById("lp2ClCopy") as HTMLButtonElement;
    // lp2LsCopyEl = document.getElementById("lp2LsCopy") as HTMLButtonElement;
    // lp2LlCopyEl = document.getElementById("lp2LlCopy") as HTMLButtonElement;
    // lp2AllCopyEl = document.getElementById("lp2AllCopy") as HTMLButtonElement;

    bp1CsEl = document.getElementById('bp1CsVal') as HTMLOutputElement;
    bp1ClEl = document.getElementById('bp1ClVal') as HTMLOutputElement;
    bp1LsEl = document.getElementById('bp1LsVal') as HTMLOutputElement;
    bp1LlEl = document.getElementById('bp1LlVal') as HTMLOutputElement;
    bp1QEl = document.getElementById('bp1QVal') as HTMLOutputElement;
    // bp1CsCopyEl = document.getElementById("bp1CsCopy") as HTMLButtonElement;
    // bp1ClCopyEl = document.getElementById("bp1ClCopy") as HTMLButtonElement;
    // bp1LsCopyEl = document.getElementById("bp1LsCopy") as HTMLButtonElement;
    // bp1LlCopyEl = document.getElementById("bp1LlCopy") as HTMLButtonElement;
    // bp1AllCopyEl = document.getElementById("bp1AllCopy") as HTMLButtonElement;

    bp2CsEl = document.getElementById('bp2CsVal') as HTMLOutputElement;
    bp2ClEl = document.getElementById('bp2ClVal') as HTMLOutputElement;
    bp2LsEl = document.getElementById('bp2LsVal') as HTMLOutputElement;
    bp2LlEl = document.getElementById('bp2LlVal') as HTMLOutputElement;
    bp2QEl = document.getElementById('bp2QVal') as HTMLOutputElement;
    // bp2CsCopyEl = document.getElementById("bp2CsCopy") as HTMLButtonElement;
    // bp2ClCopyEl = document.getElementById("bp2ClCopy") as HTMLButtonElement;
    // bp2LsCopyEl = document.getElementById("bp2LsCopy") as HTMLButtonElement;
    // bp2LlCopyEl = document.getElementById("bp2LlCopy") as HTMLButtonElement;
    // bp2AllCopyEl = document.getElementById("bp2AllCopy") as HTMLButtonElement;

    bp3CsEl = document.getElementById('bp3CsVal') as HTMLOutputElement;
    bp3ClEl = document.getElementById('bp3ClVal') as HTMLOutputElement;
    bp3LsEl = document.getElementById('bp3LsVal') as HTMLOutputElement;
    bp3LlEl = document.getElementById('bp3LlVal') as HTMLOutputElement;
    bp3QEl = document.getElementById('bp3QVal') as HTMLOutputElement;
    // bp3CsCopyEl = document.getElementById("bp3CsCopy") as HTMLButtonElement;
    // bp3ClCopyEl = document.getElementById("bp3ClCopy") as HTMLButtonElement;
    // bp3LsCopyEl = document.getElementById("bp3LsCopy") as HTMLButtonElement;
    // bp3LlCopyEl = document.getElementById("bp3LlCopy") as HTMLButtonElement;
    // bp3AllCopyEl = document.getElementById("bp3AllCopy") as HTMLButtonElement;

    bp4CsEl = document.getElementById('bp4CsVal') as HTMLOutputElement;
    bp4ClEl = document.getElementById('bp4ClVal') as HTMLOutputElement;
    bp4LsEl = document.getElementById('bp4LsVal') as HTMLOutputElement;
    bp4LlEl = document.getElementById('bp4LlVal') as HTMLOutputElement;
    bp4QEl = document.getElementById('bp4QVal') as HTMLOutputElement;
    // bp4CsCopyEl = document.getElementById("bp4CsCopy") as HTMLButtonElement;
    // bp4ClCopyEl = document.getElementById("bp4ClCopy") as HTMLButtonElement;
    // bp4LsCopyEl = document.getElementById("bp4LsCopy") as HTMLButtonElement;
    // bp4LlCopyEl = document.getElementById("bp4LlCopy") as HTMLButtonElement;
    // bp4AllCopyEl = document.getElementById("bp4AllCopy") as HTMLButtonElement;

    xfmrLpEl = document.getElementById('xfmrLpVal') as HTMLOutputElement;
    xfmrLsEl = document.getElementById('xfmrLsVal') as HTMLOutputElement;
    xfmrKmEl = document.getElementById('xfmrKmVal') as HTMLOutputElement;
    xfmrQpEl = document.getElementById('xfmrQpVal') as HTMLOutputElement;
    xfmrQsEl = document.getElementById('xfmrQsVal') as HTMLOutputElement;

    sigDigitsEl.addEventListener('change', (e) => {
        e.preventDefault();
        if (sigDigitsEl != null) result.sd = parseInt(sigDigitsEl.value, 10);
        updateImp();
    });

    modeUnitEl.addEventListener('change', (e) => {
        e.preventDefault();
        changeUnit();
    });

    capScaleEl.addEventListener('change', (e) => {
        e.preventDefault();
        changeUnit();
    });

    indScaleEl.addEventListener('change', (e) => {
        e.preventDefault();
        changeUnit();
    });

    freqScaleEl.addEventListener('change', (e) => {
        e.preventDefault();
        changeUnit();
    });

    impUnitEl.addEventListener('change', (e) => {
        e.preventDefault();
        changeImp();
    });

    z0El.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    qNetEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    qEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    freqEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    rsEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    xsEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    // zsPasteEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (zsPasteEl != null && rsEl != null && xsEl != null) pasteImpedance(zsPasteEl, rsEl, xsEl, updateImp);
    // });

    rlEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    xlEl.addEventListener('change', (e) => {
        e.preventDefault();
        updateImp();
    });

    // zlPasteEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (zlPasteEl != null && rlEl != null && xlEl != null) pasteImpedance(zlPasteEl, rlEl, xlEl, updateImp);
    // });

    calcEl.addEventListener('click', (e) => {
        e.preventDefault();
        updateImp();
        if (calcEl != null) calcEl.innerHTML = 'Calculating...';

        setTimeout(() => {
            if (calcEl != null) calcEl.innerHTML = 'Calculate';
        }, 700);
    });

    // ellClHpCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClHpCCopy != null) scalarCopyWUnit(ellClHpCCopy, result.hp_ell_cl.c, result.hp_ell_cl.c_scale, sd);
    // });
    // ellClHpLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClHpLCopy != null) scalarCopyWUnit(ellClHpLCopy, result.hp_ell_cl.l, result.hp_ell_cl.l_scale, sd);
    // });
    // ellClHpAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.hp_ell_cl;
    //     if (ellClHpAllCopy != null) complexCopyWUnit(ellClHpAllCopy, net.c, net.c_scale, net.l, net.l_scale, sd);
    // });

    // ellLcHpCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcHpCCopy != null) scalarCopyWUnit(ellLcHpCCopy, result.hp_ell_lc.c, result.hp_ell_lc.c_scale, sd);
    // });
    // ellLcHpLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcHpLCopy != null) scalarCopyWUnit(ellLcHpLCopy, result.hp_ell_lc.l, result.hp_ell_lc.l_scale, sd);
    // });
    // ellLcHpAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.hp_ell_lc;
    //     if (ellLcHpAllCopy != null) complexCopyWUnit(ellLcHpAllCopy, net.l, net.l_scale, net.c, net.c_scale, sd);
    // });

    // ellClLpCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClLpCCopy != null) scalarCopyWUnit(ellClLpCCopy, result.lp_ell_cl.c, result.lp_ell_cl.c_scale, sd);
    // });
    // ellClLpLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClLpLCopy != null) scalarCopyWUnit(ellClLpLCopy, result.lp_ell_cl.l, result.lp_ell_cl.l_scale, sd);
    // });
    // ellClLpAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.lp_ell_cl;
    //     if (ellClLpAllCopy != null) complexCopyWUnit(ellClLpAllCopy, net.c, net.c_scale, net.l, net.l_scale, sd);
    // });

    // ellLcLpCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcLpCCopy != null) scalarCopyWUnit(ellLcLpCCopy, result.lp_ell_lc.c, result.lp_ell_lc.c_scale, sd);
    // });
    // ellLcLpLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcLpLCopy != null) scalarCopyWUnit(ellLcLpLCopy, result.lp_ell_lc.l, result.lp_ell_lc.l_scale, sd);
    // });
    // ellLcLpAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.lp_ell_lc;
    //     if (ellLcLpAllCopy != null) complexCopyWUnit(ellLcLpAllCopy, net.l, net.l_scale, net.c, net.c_scale, sd);
    // });

    // ellClHpqCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClHpqCCopy != null) scalarCopyWUnit(ellClHpqCCopy, result.hp_ell_cl_w_q.c, result.hp_ell_cl_w_q.c_scale, sd);
    // });
    // ellClHpqLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClHpqLCopy != null) scalarCopyWUnit(ellClHpqLCopy, result.hp_ell_cl_w_q.l, result.hp_ell_cl_w_q.l_scale, sd);
    // });
    // ellClHpqAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.hp_ell_cl_w_q;
    //     if (ellClHpqAllCopy != null) complexCopyWUnit(ellClHpqAllCopy, net.c, net.c_scale, net.l, net.l_scale, sd);
    // });

    // ellLcHpqCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcHpqCCopy != null) scalarCopyWUnit(ellLcHpqCCopy, result.hp_ell_lc_w_q.c, result.hp_ell_lc_w_q.c_scale, sd);
    // });
    // ellLcHpqLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcHpqLCopy != null) scalarCopyWUnit(ellLcHpqLCopy, result.hp_ell_lc_w_q.l, result.hp_ell_lc_w_q.l_scale, sd);
    // });
    // ellLcHpqAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.hp_ell_lc_w_q;
    //     if (ellLcHpqAllCopy != null) complexCopyWUnit(ellLcHpqAllCopy, net.l, net.l_scale, net.c, net.c_scale, sd);
    // });

    // ellClLpqCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClLpqCCopy != null) scalarCopyWUnit(ellClLpqCCopy, result.lp_ell_cl_w_q.c, result.lp_ell_cl_w_q.c_scale, sd);
    // });
    // ellClLpqLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellClLpqLCopy != null) scalarCopyWUnit(ellClLpqLCopy, result.lp_ell_cl_w_q.l, result.lp_ell_cl_w_q.l_scale, sd);
    // });
    // ellClLpqAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.lp_ell_cl_w_q;
    //     if (ellClLpqAllCopy != null) complexCopyWUnit(ellClLpqAllCopy, net.c, net.c_scale, net.l, net.l_scale, sd);
    // });

    // ellLcLpqCCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcLpqCCopy != null) scalarCopyWUnit(ellLcLpqCCopy, result.lp_ell_lc_w_q.c, result.lp_ell_lc_w_q.c_scale, sd);
    // });
    // ellLcLpqLCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (ellLcLpqLCopy != null) scalarCopyWUnit(ellLcLpqLCopy, result.lp_ell_lc_w_q.l, result.lp_ell_lc_w_q.l_scale, sd);
    // });
    // ellLcLpqAllCopy.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.lp_ell_lc_w_q;
    //     if (ellLcLpqAllCopy != null) complexCopyWUnit(ellLcLpqAllCopy, net.l, net.l_scale, net.c, net.c_scale, sd);
    // });

    // piHpCCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (piHpCCopyEl != null) scalarCopyWUnit(piHpCCopyEl, result.pi.c, result.pi.c_scale, sd);
    // });
    // piLpCsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (piLpCsCopyEl != null) scalarCopyWUnit(piLpCsCopyEl, result.pi.cs, result.pi.c_scale, sd);
    // });
    // piLpClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (piLpClCopyEl != null) scalarCopyWUnit(piLpClCopyEl, result.pi.cl, result.pi.c_scale, sd);
    // });
    // piLpLCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (piLpLCopyEl != null) scalarCopyWUnit(piLpLCopyEl, result.pi.l, result.pi.l_scale, sd);
    // });
    // piHpLsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (piHpLsCopyEl != null) scalarCopyWUnit(piHpLsCopyEl, result.pi.ls, result.pi.l_scale, sd);
    // });
    // piHpLlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (piHpLlCopyEl != null) scalarCopyWUnit(piHpLlCopyEl, result.pi.ll, result.pi.l_scale, sd);
    // });
    // piHpAllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.pi;
    //     copyPiTee(piHpAllCopyEl, net.ls, net.l_scale, net.c, net.c_scale, net.ll, net.l_scale, sd);
    // });
    // piLpAllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.pi;
    //     copyPiTee(piLpAllCopyEl, net.cs, net.c_scale, net.l, net.l_scale, net.cl, net.c_scale, sd);
    // });

    // teeLpCCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (teeLpCCopyEl != null) scalarCopyWUnit(teeLpCCopyEl, result.tee.c, result.tee.c_scale, sd);
    // });
    // teeHpCsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (teeHpCsCopyEl != null) scalarCopyWUnit(teeHpCsCopyEl, result.tee.cs, result.tee.c_scale, sd);
    // });
    // teeHpClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (teeHpClCopyEl != null) scalarCopyWUnit(teeHpClCopyEl, result.tee.cl, result.tee.c_scale, sd);
    // });
    // teeHpLCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (teeHpLCopyEl != null) scalarCopyWUnit(teeHpLCopyEl, result.tee.l, result.tee.l_scale, sd);
    // });
    // teeLpLsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (teeLpLsCopyEl != null) scalarCopyWUnit(teeLpLsCopyEl, result.tee.ls, result.tee.l_scale, sd);
    // });
    // teeLpLlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (teeLpLlCopyEl != null) scalarCopyWUnit(teeLpLlCopyEl, result.tee.ll, result.tee.l_scale, sd);
    // });
    // teeHpAllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.tee;
    //     copyPiTee(teeHpAllCopyEl, net.cs, net.c_scale, net.l, net.l_scale, net.cl, net.c_scale, sd);
    // });
    // teeLpAllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.tee;
    //     copyPiTee(teeLpAllCopyEl, net.ls, net.l_scale, net.c, net.c_scale, net.ll, net.l_scale, sd);
    // });

    // hp1CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp1CsCopyEl != null) scalarCopyWUnit(hp1CsCopyEl, result.hp1.cs, result.hp1.c_scale, sd);
    // });
    // hp1ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp1ClCopyEl != null) scalarCopyWUnit(hp1ClCopyEl, result.hp1.cl, result.hp1.c_scale, sd);
    // });
    // hp1LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp1LsCopyEl != null) scalarCopyWUnit(hp1LsCopyEl, result.hp1.ls, result.hp1.l_scale, sd);
    // });
    // hp1LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp1LlCopyEl != null) scalarCopyWUnit(hp1LlCopyEl, result.hp1.ll, result.hp1.l_scale, sd);
    // });
    // hp1AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.hp1;
    //     copyCCLL(hp1AllCopyEl, net.ls, net.l_scale, net.cs, net.c_scale, net.ll, net.l_scale, net.cl, net.c_scale, sd);
    // });

    // hp2CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp2CsCopyEl != null) scalarCopyWUnit(hp2CsCopyEl, result.hp2.cs, result.hp2.c_scale, sd);
    // });
    // hp2ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp2ClCopyEl != null) scalarCopyWUnit(hp2ClCopyEl, result.hp2.cl, result.hp2.c_scale, sd);
    // });
    // hp2LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp2LsCopyEl != null) scalarCopyWUnit(hp2LsCopyEl, result.hp2.ls, result.hp2.l_scale, sd);
    // });
    // hp2LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (hp2LlCopyEl != null) scalarCopyWUnit(hp2LlCopyEl, result.hp2.ll, result.hp2.l_scale, sd);
    // });
    // hp2AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.hp2;
    //     copyCCLL(hp2AllCopyEl, net.cs, net.c_scale, net.ls, net.l_scale, net.cl, net.c_scale, net.ll, net.l_scale, sd);
    // });

    // lp1CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp1CsCopyEl != null) scalarCopyWUnit(lp1CsCopyEl, result.lp1.cs, result.lp1.c_scale, sd);
    // });
    // lp1ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp1ClCopyEl != null) scalarCopyWUnit(lp1ClCopyEl, result.lp1.cl, result.lp1.c_scale, sd);
    // });
    // lp1LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp1LsCopyEl != null) scalarCopyWUnit(lp1LsCopyEl, result.lp1.ls, result.lp1.l_scale, sd);
    // });
    // lp1LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp1LlCopyEl != null) scalarCopyWUnit(lp1LlCopyEl, result.lp1.ll, result.lp1.l_scale, sd);
    // });
    // lp1AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.lp1;
    //     copyCCLL(lp1AllCopyEl, net.cs, net.c_scale, net.ls, net.l_scale, net.cl, net.c_scale, net.ll, net.l_scale, sd);
    // });

    // lp2CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp2CsCopyEl != null) scalarCopyWUnit(lp2CsCopyEl, result.lp2.cs, result.lp2.c_scale, sd);
    // });
    // lp2ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp2ClCopyEl != null) scalarCopyWUnit(lp2ClCopyEl, result.lp2.cl, result.lp2.c_scale, sd);
    // });
    // lp2LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp2LsCopyEl != null) scalarCopyWUnit(lp2LsCopyEl, result.lp2.ls, result.lp2.l_scale, sd);
    // });
    // lp2LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (lp2LlCopyEl != null) scalarCopyWUnit(lp2LlCopyEl, result.lp2.ll, result.lp2.l_scale, sd);
    // });
    // lp2AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.lp2;
    //     copyCCLL(lp2AllCopyEl, net.ls, net.l_scale, net.cs, net.c_scale, net.ll, net.l_scale, net.cl, net.c_scale, sd);
    // });

    // bp1CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp1CsCopyEl != null) scalarCopyWUnit(bp1CsCopyEl, result.bp1.cs, result.bp1.c_scale, sd);
    // });
    // bp1ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp1ClCopyEl != null) scalarCopyWUnit(bp1ClCopyEl, result.bp1.cl, result.bp1.c_scale, sd);
    // });
    // bp1LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp1LsCopyEl != null) scalarCopyWUnit(bp1LsCopyEl, result.bp1.ls, result.bp1.l_scale, sd);
    // });
    // bp1LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp1LlCopyEl != null) scalarCopyWUnit(bp1LlCopyEl, result.bp1.ll, result.bp1.l_scale, sd);
    // });
    // bp1AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.bp1;
    //     copyCCLL(bp1AllCopyEl, net.ls, net.l_scale, net.cs, net.c_scale, net.cl, net.c_scale, net.ll, net.l_scale, sd);
    // });

    // bp2CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp2CsCopyEl != null) scalarCopyWUnit(bp2CsCopyEl, result.bp2.cs, result.bp2.c_scale, sd);
    // });
    // bp2ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp2ClCopyEl != null) scalarCopyWUnit(bp2ClCopyEl, result.bp2.cl, result.bp2.c_scale, sd);
    // });
    // bp2LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp2LsCopyEl != null) scalarCopyWUnit(bp2LsCopyEl, result.bp2.ls, result.bp2.l_scale, sd);
    // });
    // bp2LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp2LlCopyEl != null) scalarCopyWUnit(bp2LlCopyEl, result.bp2.ll, result.bp2.l_scale, sd);
    // });
    // bp2AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.bp2;
    //     copyCCLL(bp2AllCopyEl, net.ls, net.l_scale, net.cs, net.c_scale, net.cl, net.c_scale, net.ll, net.l_scale, sd);
    // });

    // bp3CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp3CsCopyEl != null) scalarCopyWUnit(bp3CsCopyEl, result.bp3.cs, result.bp3.c_scale, sd);
    // });
    // bp3ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp3ClCopyEl != null) scalarCopyWUnit(bp3ClCopyEl, result.bp3.cl, result.bp3.c_scale, sd);
    // });
    // bp3LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp3LsCopyEl != null) scalarCopyWUnit(bp3LsCopyEl, result.bp3.ls, result.bp3.l_scale, sd);
    // });
    // bp3LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp3LlCopyEl != null) scalarCopyWUnit(bp3LlCopyEl, result.bp3.ll, result.bp3.l_scale, sd);
    // });
    // bp3AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.bp3;
    //     copyCCLL(bp3AllCopyEl, net.cs, net.c_scale, net.ls, net.l_scale, net.ll, net.l_scale, net.cl, net.c_scale, sd);
    // });

    // bp4CsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp4CsCopyEl != null) scalarCopyWUnit(bp4CsCopyEl, result.bp4.cs, result.bp4.c_scale, sd);
    // });
    // bp4ClCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp4ClCopyEl != null) scalarCopyWUnit(bp4ClCopyEl, result.bp4.cl, result.bp4.c_scale, sd);
    // });
    // bp4LsCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp4LsCopyEl != null) scalarCopyWUnit(bp4LsCopyEl, result.bp4.ls, result.bp4.l_scale, sd);
    // });
    // bp4LlCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     if (bp4LlCopyEl != null) scalarCopyWUnit(bp4LlCopyEl, result.bp4.ll, result.bp4.l_scale, sd);
    // });
    // bp4AllCopyEl.addEventListener("click", (e) => {
    //     e.preventDefault();
    //     let net = result.bp4;
    //     copyCCLL(bp4AllCopyEl, net.cs, net.c_scale, net.ls, net.l_scale, net.ll, net.l_scale, net.cl, net.c_scale, sd);
    // });

    setVals();
});
