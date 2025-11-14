import { invoke } from '@tauri-apps/api/core';

function digits(val: number, sd = 2) {
    return val.toFixed(sd);
}

function precision(val: number, sd = 2) {
    return val.toPrecision(sd);
}

function printUnit(unit: string, parse = false) {
    if (unit == 'milli') {
        return 'm';
    } else if (unit == 'micro') {
        if (parse) {
            return 'u';
        }
        return 'μ';
    } else if (unit == 'nano') {
        return 'n';
    } else if (unit == 'pico') {
        return 'p';
    } else if (unit == 'femto') {
        return 'f';
    } else {
        return '';
    }
}

function printVal(val: number, unit: string, suffix: string, sd: number) {
    if (Number.isFinite(val)) {
        return '' + digits(val, sd) + printUnit(unit) + suffix;
    }
    return '' + val;
}

function printCval(val: { re: number; im: number; mag: number; ang: number }, unit: string, suffix: string, sd: number, form = 'ri') {
    if (Number.isFinite(val.re)) {
        if (form == 'ri') {
            if (val.im < 0) {
                return '' + digits(val.re, sd) + ' - ' + Math.abs(Number(digits(val.im, sd))) + printUnit(unit) + 'j' + suffix;
            }
            return '' + digits(val.re, sd) + ' + ' + digits(val.im, sd) + printUnit(unit) + 'j' + suffix;
        } else if (form == 'ma') {
            return '' + digits(val.mag, sd) + ' &angmsd; ' + digits(val.ang, sd) + printUnit(unit) + suffix;
        }
        return '' + Number.NaN;
    }
    return '' + Number.NaN;
}

function printCvalRi(re: number, im: number, unit: string, suffix: string, sd: number) {
    if (Number.isFinite(re)) {
        if (im < 0) {
            return '' + digits(re, sd) + ' - ' + Math.abs(Number(digits(im, sd))) + printUnit(unit) + 'j' + suffix;
        }
        return '' + digits(re, sd) + ' + ' + digits(im, sd) + printUnit(unit) + 'j' + suffix;
    }
    return '' + Number.NaN;
}

function printCvalMa(mag: number, ang: number, unit: string, suffix: string, sd: number) {
    if (Number.isFinite(mag)) {
        return '' + digits(mag, sd) + ' &angmsd; ' + digits(ang, sd) + printUnit(unit) + suffix;
    }
    return '' + Number.NaN;
}

function scalarCopy(el: HTMLElement, val: number, sd = 2) {
    if (Number.isFinite(val)) {
        invoke('copy_scalar', { x: digits(val, sd) });

        el.innerHTML = '<i class="fa-solid fa-check"></i>';

        setTimeout(() => {
            el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
        }, 700);
    }
}

function scalarCopyWUnit(el: HTMLElement, val: number, unit: string, sd = 2) {
    if (Number.isFinite(val)) {
        invoke('copy_scalar_w_unit', { x: digits(val, sd), unit: unit });

        el.innerHTML = '<i class="fa-solid fa-check"></i>';

        setTimeout(() => {
            el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
        }, 700);
    }
}

function complexCopy(el: HTMLElement, val1: number, val2: number, sd = 2) {
    if (Number.isFinite(val1) && Number.isFinite(val2)) {
        invoke('copy_complex', { re: digits(val1, sd), im: digits(val2, sd) });

        el.innerHTML = '<i class="fa-solid fa-check"></i>';

        setTimeout(() => {
            el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
        }, 700);
    }
}

function complexCopyWUnit(el: HTMLElement, val1: number, unit1: string, val2: number, unit2: string, sd = 2) {
    if (Number.isFinite(val1) && Number.isFinite(val2)) {
        invoke('copy_complex_w_unit', { re: digits(val1, sd), unit_re: unit1, im: digits(val2, sd), unit_im: unit2 });

        el.innerHTML = '<i class="fa-solid fa-check"></i>';

        setTimeout(() => {
            el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
        }, 700);
    }
}

function rcCopy(el: HTMLElement, val1: number, val2: number, unit: string, sd = 2) {
    if (Number.isFinite(val1) && Number.isFinite(val2)) {
        invoke('copy_rc', { r: digits(val1, sd), c: digits(val2, sd), unit: unit });

        el.innerHTML = '<i class="fa-solid fa-check"></i>';

        setTimeout(() => {
            el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
        }, 700);
    }
}

function copyPiTee(el: HTMLElement, val1: number, unit1: string, val2: number, unit2: string, val3: number, unit3: string, sd = 2) {
    if (Number.isFinite(val1) && Number.isFinite(val2) && Number.isFinite(val3)) {
        invoke('copy_pi_tee', { val1: digits(val1, sd), unit1: unit1, val2: digits(val2, sd), unit2: unit2, val3: digits(val3, sd), unit3: unit3 });

        el.innerHTML = '<i class="fa-solid fa-check"></i>';

        setTimeout(() => {
            el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
        }, 700);
    }
}

function copyCCLL(
    el: HTMLElement,
    val1: number,
    unit1: string,
    val2: number,
    unit2: string,
    val3: number,
    unit3: string,
    val4: number,
    unit4: string,
    sd = 2
) {
    if (Number.isFinite(val1) && Number.isFinite(val2) && Number.isFinite(val3) && Number.isFinite(val4)) {
        invoke('copy_ccll', {
            val1: digits(val1, sd),
            unit1: unit1,
            val2: digits(val2, sd),
            unit2: unit2,
            val3: digits(val3, sd),
            unit3: unit3,
            val4: digits(val4, sd),
            unit4: unit4,
        });

        el.innerHTML = '<i class="fa-solid fa-check"></i>';

        setTimeout(() => {
            el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
        }, 700);
    }
}

function pasteImpedance(el: HTMLButtonElement, el1: HTMLInputElement, el2: HTMLInputElement, f: any) {
    invoke('paste_impedance')
        .then((result: any) => {
            let val = result.split(/\s+/);
            if (!/\d/g.test(val[1].charAt(val[1].length - 1))) {
                val[1] = val[1].slice(0, -1);
            }
            if (Number.isFinite(parseFloat(val[0])) && Number.isFinite(parseFloat(val[1]))) {
                el1.value = val[0];
                el2.value = val[1];

                el.innerHTML = '<i class="fa-solid fa-check"></i>';

                setTimeout(() => {
                    el.innerHTML = '<i class="fa-regular fa-clipboard"></i>';
                }, 700);

                f();
            }
        })
        .catch((error) => {
            console.log('ERROR: ' + error);
        });
}

export {
    digits,
    precision,
    printUnit,
    printVal,
    printCval,
    printCvalRi,
    printCvalMa,
    scalarCopy,
    scalarCopyWUnit,
    complexCopy,
    complexCopyWUnit,
    rcCopy,
    copyPiTee,
    copyCCLL,
    pasteImpedance,
};
