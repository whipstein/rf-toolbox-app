// use crate::types::{MatchingNetwork, ModeType};
use crate::types::{ClclNetwork, EllNetwork, PiTeeNetwork, XfmrNetwork};
use ndarray::prelude::*;
use num::complex::{c64, Complex64};
use rfkit::prelude::*;
use serde::ser::{SerializeStruct, Serializer};
use serde::Serialize;
use std::f64::consts::PI;

#[derive(Serialize, Clone, Debug, Default)]
pub(crate) struct AppState {
    pub impedance_state: ImpedanceState,
    pub conjugate_match: ConjugateState,
    pub matching_network: MatchingState,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ImpedanceState {
    pub kind: ImpedanceType,
    pub category: ComplexNumberType,
    pub re: f64,
    pub im: f64,
    pub impedance: Impedance,
    pub significant_digits: u8,
}

impl Default for ImpedanceState {
    fn default() -> Self {
        Self {
            kind: ImpedanceType::Gamma,
            category: ComplexNumberType::MagAng,
            re: 0.0,
            im: 0.0,
            impedance: Impedance::default(),
            significant_digits: 4,
        }
    }
}

impl Serialize for ImpedanceState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut s = serializer.serialize_struct("ImpedanceState", 16)?;
        s.serialize_field("re", &self.re)?;
        s.serialize_field("im", &self.im)?;
        s.serialize_field("yRe", &self.impedance.y().re)?;
        s.serialize_field("yIm", &self.impedance.y().im)?;
        s.serialize_field("zRe", &self.impedance.z().re)?;
        s.serialize_field("zIm", &self.impedance.z().im)?;
        s.serialize_field("gRe", &self.impedance.gamma().re)?;
        s.serialize_field("gIm", &self.impedance.gamma().im)?;
        s.serialize_field("gMag", &self.impedance.gamma().norm())?;
        s.serialize_field("gAng", &(self.impedance.gamma().arg() * 180.0 / PI))?;
        s.serialize_field("rp", &self.impedance.rp().val_scaled())?;
        s.serialize_field("cp", &self.impedance.cp().val_scaled())?;
        s.serialize_field("rs", &self.impedance.rs().val_scaled())?;
        s.serialize_field("cs", &self.impedance.cs().val_scaled())?;
        s.serialize_field("z0", &self.impedance.z0())?;
        s.serialize_field("freq", &self.impedance.freq().val_scaled())?;
        s.serialize_field("freqScale", &self.impedance.freq().scale().to_long_string())?;
        s.serialize_field("resScale", &self.impedance.rp().scale().to_long_string())?;
        s.serialize_field("capScale", &self.impedance.cp().scale().to_long_string())?;
        match (self.kind, self.category) {
            (ImpedanceType::Gamma, ComplexNumberType::ReIm) => {
                s.serialize_field("numFormat", &String::from("ri"))?
            }
            (ImpedanceType::Gamma, ComplexNumberType::MagAng) => {
                s.serialize_field("numFormat", &String::from("ma"))?
            }
            (ImpedanceType::Gamma, ComplexNumberType::Db) => {
                s.serialize_field("numFormat", &String::from("db"))?
            }
            (ImpedanceType::Y, _) => s.serialize_field("numFormat", &String::from("y"))?,
            (ImpedanceType::Z, _) => s.serialize_field("numFormat", &String::from("z"))?,
            (ImpedanceType::Rpcp, _) => s.serialize_field("numFormat", &String::from("rpcp"))?,
            (ImpedanceType::Rscs, _) => s.serialize_field("numFormat", &String::from("rscs"))?,
        }
        s.serialize_field("sd", &self.significant_digits)?;
        s.end()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ConjugateState {
    pub category: ComplexNumberType,
    pub s11: Complex64,
    pub s12: Complex64,
    pub s21: Complex64,
    pub s22: Complex64,
    pub ds: Complex64,
    pub k: f64,
    pub b1: f64,
    pub b2: f64,
    pub c2: Complex64,
    pub mag: f64,
    pub src_impedance: Impedance,
    pub load_impedance: Impedance,
    pub significant_digits: u8,
}

impl Default for ConjugateState {
    fn default() -> Self {
        Self {
            category: ComplexNumberType::ReIm,
            s11: c64(0.0, 0.0),
            s12: c64(0.0, 0.0),
            s21: c64(0.0, 0.0),
            s22: c64(0.0, 0.0),
            ds: c64(0.0, 0.0),
            k: 0.0,
            b1: 0.0,
            b2: 0.0,
            c2: c64(0.0, 0.0),
            mag: 0.0,
            src_impedance: Impedance::default(),
            load_impedance: Impedance::default(),
            significant_digits: 4,
        }
    }
}

impl Serialize for ConjugateState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut s = serializer.serialize_struct("ConjugateState", 38)?;
        s.serialize_field("s11Re", &self.s11.re)?;
        s.serialize_field("s11Im", &self.s11.im)?;
        s.serialize_field("s12Re", &self.s12.re)?;
        s.serialize_field("s12Im", &self.s12.im)?;
        s.serialize_field("s21Re", &self.s21.re)?;
        s.serialize_field("s21Im", &self.s21.im)?;
        s.serialize_field("s22Re", &self.s22.re)?;
        s.serialize_field("s22Im", &self.s22.im)?;
        s.serialize_field("dsRe", &self.ds.re)?;
        s.serialize_field("dsIm", &self.ds.im)?;
        s.serialize_field("k", &self.k)?;
        s.serialize_field("b1", &self.b1)?;
        s.serialize_field("b2", &self.b2)?;
        s.serialize_field("c2Re", &self.c2.re)?;
        s.serialize_field("c2Im", &self.c2.im)?;
        s.serialize_field("mag", &self.mag)?;
        s.serialize_field("srcZRe", &self.src_impedance.z().re)?;
        s.serialize_field("srcZIm", &self.src_impedance.z().im)?;
        s.serialize_field("srcGRe", &self.src_impedance.gamma().re)?;
        s.serialize_field("srcGIm", &self.src_impedance.gamma().im)?;
        s.serialize_field("srcGMag", &self.src_impedance.gamma().norm())?;
        s.serialize_field("srcGAng", &(self.src_impedance.gamma().arg() * 180.0 / PI))?;
        s.serialize_field("srcRp", &self.src_impedance.rp().val_scaled())?;
        s.serialize_field("srcCp", &self.src_impedance.cp().val_scaled())?;
        s.serialize_field("srcRs", &self.src_impedance.rs().val_scaled())?;
        s.serialize_field("srcCs", &self.src_impedance.cs().val_scaled())?;
        s.serialize_field("loadZRe", &self.load_impedance.z().re)?;
        s.serialize_field("loadZIm", &self.load_impedance.z().im)?;
        s.serialize_field("loadGRe", &self.load_impedance.gamma().re)?;
        s.serialize_field("loadGIm", &self.load_impedance.gamma().im)?;
        s.serialize_field("loadGMag", &self.load_impedance.gamma().norm())?;
        s.serialize_field(
            "loadGAng",
            &(self.load_impedance.gamma().arg() * 180.0 / PI),
        )?;
        s.serialize_field("loadRp", &self.load_impedance.rp().val_scaled())?;
        s.serialize_field("loadCp", &self.load_impedance.cp().val_scaled())?;
        s.serialize_field("loadRs", &self.load_impedance.rs().val_scaled())?;
        s.serialize_field("loadCs", &self.load_impedance.cs().val_scaled())?;
        s.serialize_field("z0", &self.load_impedance.z0())?;
        s.serialize_field("freq", &self.load_impedance.freq().val_scaled())?;
        s.serialize_field(
            "freqScale",
            &self.load_impedance.freq().scale().to_long_string(),
        )?;
        s.serialize_field(
            "resScale",
            &self.load_impedance.rp().scale().to_long_string(),
        )?;
        s.serialize_field(
            "capScale",
            &self.load_impedance.cp().scale().to_long_string(),
        )?;
        match self.category {
            ComplexNumberType::ReIm => s.serialize_field("numFormat", &String::from("ri"))?,
            ComplexNumberType::MagAng => s.serialize_field("numFormat", &String::from("ma"))?,
            ComplexNumberType::Db => s.serialize_field("numFormat", &String::from("db"))?,
        }
        s.serialize_field("sd", &self.significant_digits)?;
        s.end()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct MatchingState {
    pub kind: ImpedanceType,
    pub category: ComplexNumberType,
    pub mode: ImpedanceMode,
    pub rs: f64,
    pub xs: f64,
    pub rl: f64,
    pub xl: f64,
    pub zs: Impedance,
    pub zl: Impedance,
    pub freq: Frequency,
    pub z0: f64,
    pub ind_q: f64,
    pub network_q: f64,
    pub cap_scale: Scale,
    pub ind_scale: Scale,
    pub significant_digits: u8,
    pub ell_highpass_cl: EllNetwork,
    pub ell_highpass_lc: EllNetwork,
    pub ell_lowpass_cl: EllNetwork,
    pub ell_lowpass_lc: EllNetwork,
    pub pi: PiTeeNetwork,
    pub tee: PiTeeNetwork,
    pub lp1: ClclNetwork,
    pub lp2: ClclNetwork,
    pub hp1: ClclNetwork,
    pub hp2: ClclNetwork,
    pub bp1: ClclNetwork,
    pub bp2: ClclNetwork,
    pub bp3: ClclNetwork,
    pub bp4: ClclNetwork,
    pub xfmr: XfmrNetwork,
}

impl Default for MatchingState {
    fn default() -> Self {
        Self {
            kind: ImpedanceType::Z,
            category: ComplexNumberType::ReIm,
            mode: ImpedanceMode::Se,
            rs: 50.0,
            xs: 0.0,
            rl: 50.0,
            xl: 0.0,
            zs: Impedance::default(),
            zl: Impedance::default(),
            freq: FrequencyBuilder::new()
                .freqs_scaled(array![275.0], Scale::Giga)
                .build(),
            z0: 50.0,
            ind_q: 15.0,
            network_q: 2.0,
            cap_scale: Scale::Femto,
            ind_scale: Scale::Pico,
            significant_digits: 2,
            ell_highpass_cl: EllNetwork::default(),
            ell_highpass_lc: EllNetwork::default(),
            ell_lowpass_cl: EllNetwork::default(),
            ell_lowpass_lc: EllNetwork::default(),
            pi: PiTeeNetwork::default(),
            tee: PiTeeNetwork::default(),
            lp1: ClclNetwork::default(),
            lp2: ClclNetwork::default(),
            hp1: ClclNetwork::default(),
            hp2: ClclNetwork::default(),
            bp1: ClclNetwork::default(),
            bp2: ClclNetwork::default(),
            bp3: ClclNetwork::default(),
            bp4: ClclNetwork::default(),
            xfmr: XfmrNetwork::default(),
        }
    }
}

impl Serialize for MatchingState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut s = serializer.serialize_struct("MatchingState", 112)?;
        match (self.kind, self.category) {
            (ImpedanceType::Gamma, ComplexNumberType::ReIm) => {
                s.serialize_field("impUnit", &String::from("gri"))?
            }
            (ImpedanceType::Gamma, ComplexNumberType::MagAng) => {
                s.serialize_field("impUnit", &String::from("gma"))?
            }
            (ImpedanceType::Gamma, ComplexNumberType::Db) => {
                s.serialize_field("impUnit", &String::from("gdb"))?
            }
            (ImpedanceType::Y, _) => s.serialize_field("impUnit", &String::from("yri"))?,
            (ImpedanceType::Z, _) => s.serialize_field("impUnit", &String::from("zri"))?,
            (ImpedanceType::Rpcp, _) => s.serialize_field("impUnit", &String::from("rpcp"))?,
            (ImpedanceType::Rscs, _) => s.serialize_field("impUnit", &String::from("rscs"))?,
        }
        s.serialize_field("mode", &self.mode.to_string())?;
        match (self.kind, self.category) {
            (ImpedanceType::Gamma, ComplexNumberType::ReIm) => {
                s.serialize_field("impUnit", &String::from("gri"))?
            }
            (ImpedanceType::Gamma, ComplexNumberType::MagAng) => {
                s.serialize_field("impUnit", &String::from("gma"))?
            }
            (ImpedanceType::Gamma, ComplexNumberType::Db) => {
                s.serialize_field("impUnit", &String::from("gdb"))?
            }
            (ImpedanceType::Y, _) => s.serialize_field("impUnit", &String::from("yri"))?,
            (ImpedanceType::Z, _) => s.serialize_field("impUnit", &String::from("zri"))?,
            (ImpedanceType::Rpcp, _) => s.serialize_field("impUnit", &String::from("rpcp"))?,
            (ImpedanceType::Rscs, _) => s.serialize_field("impUnit", &String::from("rscs"))?,
        }
        s.serialize_field("zsRe", &self.rs)?;
        s.serialize_field("zsIm", &self.xs)?;
        s.serialize_field("zlRe", &self.rl)?;
        s.serialize_field("zlIm", &self.xl)?;
        s.serialize_field("srcYRe", &self.zs.y().re)?;
        s.serialize_field("srcYIm", &self.zs.y().im)?;
        s.serialize_field("srcZRe", &self.zs.z().re)?;
        s.serialize_field("srcZIm", &self.zs.z().im)?;
        s.serialize_field("srcGRe", &self.zs.gamma().re)?;
        s.serialize_field("srcGIm", &self.zs.gamma().im)?;
        s.serialize_field("srcGMag", &self.zs.gamma().norm())?;
        s.serialize_field("srcGAng", &(self.zs.gamma().arg() * 180.0 / PI))?;
        s.serialize_field("srcRp", &self.zs.rp().val_scaled())?;
        s.serialize_field("srcCp", &self.zs.cp().val_scaled())?;
        s.serialize_field("srcRs", &self.zs.rs().val_scaled())?;
        s.serialize_field("srcCs", &self.zs.cs().val_scaled())?;
        s.serialize_field("loadYRe", &self.zl.y().re)?;
        s.serialize_field("loadYIm", &self.zl.y().im)?;
        s.serialize_field("loadZRe", &self.zl.z().re)?;
        s.serialize_field("loadZIm", &self.zl.z().im)?;
        s.serialize_field("loadGRe", &self.zl.gamma().re)?;
        s.serialize_field("loadGIm", &self.zl.gamma().im)?;
        s.serialize_field("loadGMag", &self.zl.gamma().norm())?;
        s.serialize_field("loadGAng", &(self.zl.gamma().arg() * 180.0 / PI))?;
        s.serialize_field("loadRp", &self.zl.rp().val_scaled())?;
        s.serialize_field("loadCp", &self.zl.cp().val_scaled())?;
        s.serialize_field("loadRs", &self.zl.rs().val_scaled())?;
        s.serialize_field("loadCs", &self.zl.cs().val_scaled())?;
        s.serialize_field("freq", &self.freq.freq_scaled(0))?;
        s.serialize_field("freqScale", &self.freq.scale().to_long_string())?;
        s.serialize_field("z0", &self.z0)?;
        s.serialize_field("indQ", &self.ind_q)?;
        s.serialize_field("networkQ", &self.network_q)?;
        s.serialize_field("capScale", &self.cap_scale.to_long_string())?;
        s.serialize_field("indScale", &self.ind_scale.to_long_string())?;
        s.serialize_field("sd", &self.significant_digits)?;

        match self.ell_highpass_cl.c {
            None => s.serialize_field("ellClHpC", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellClHpC", &x.val_scaled())?,
        }
        match self.ell_highpass_cl.l {
            None => s.serialize_field("ellClHpL", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellClHpL", &x.val_scaled())?,
        }
        s.serialize_field("ellClHpQ", &self.ell_highpass_cl.q)?;
        match self.ell_highpass_lc.c {
            None => s.serialize_field("ellLcHpC", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellLcHpC", &x.val_scaled())?,
        }
        match self.ell_highpass_lc.l {
            None => s.serialize_field("ellLcHpL", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellLcHpL", &x.val_scaled())?,
        }
        s.serialize_field("ellLcHpQ", &self.ell_lowpass_lc.q)?;
        match self.ell_lowpass_cl.c {
            None => s.serialize_field("ellClLpC", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellClLpC", &x.val_scaled())?,
        }
        match self.ell_lowpass_cl.l {
            None => s.serialize_field("ellClLpL", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellClLpL", &x.val_scaled())?,
        }
        s.serialize_field("ellClLpQ", &self.ell_lowpass_cl.q)?;
        match self.ell_lowpass_lc.c {
            None => s.serialize_field("ellLcLpC", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellLcLpC", &x.val_scaled())?,
        }
        match self.ell_lowpass_lc.l {
            None => s.serialize_field("ellLcLpL", &std::f64::NAN)?,
            Some(x) => s.serialize_field("ellLcLpL", &x.val_scaled())?,
        }
        s.serialize_field("ellLcLpQ", &self.ell_lowpass_lc.q)?;

        match self.pi.c_src {
            None => s.serialize_field("piLpCs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("piLpCs", &x.val_scaled())?,
        }
        match self.pi.c_load {
            None => s.serialize_field("piLpCl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("piLpCl", &x.val_scaled())?,
        }
        match self.pi.l {
            None => s.serialize_field("piLpL", &std::f64::NAN)?,
            Some(x) => s.serialize_field("piLpL", &x.val_scaled())?,
        }
        s.serialize_field("piLpQ", &self.pi.q)?;
        match self.pi.l_src {
            None => s.serialize_field("piHpLs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("piHpLs", &x.val_scaled())?,
        }
        match self.pi.l_load {
            None => s.serialize_field("piHpLl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("piHpLl", &x.val_scaled())?,
        }
        match self.pi.c {
            None => s.serialize_field("piHpC", &std::f64::NAN)?,
            Some(x) => s.serialize_field("piHpC", &x.val_scaled())?,
        }
        s.serialize_field("piHpQ", &self.pi.q)?;

        match self.tee.c_src {
            None => s.serialize_field("teeHpCs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("teeHpCs", &x.val_scaled())?,
        }
        match self.tee.c_load {
            None => s.serialize_field("teeHpCl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("teeHpCl", &x.val_scaled())?,
        }
        match self.tee.l {
            None => s.serialize_field("teeHpL", &std::f64::NAN)?,
            Some(x) => s.serialize_field("teeHpL", &x.val_scaled())?,
        }
        s.serialize_field("teeHpQ", &self.tee.q)?;
        match self.tee.l_src {
            None => s.serialize_field("teeLpLs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("teeLpLs", &x.val_scaled())?,
        }
        match self.tee.l_load {
            None => s.serialize_field("teeLpLl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("teeLpLl", &x.val_scaled())?,
        }
        match self.tee.c {
            None => s.serialize_field("teeLpC", &std::f64::NAN)?,
            Some(x) => s.serialize_field("teeLpC", &x.val_scaled())?,
        }
        s.serialize_field("teeLpQ", &self.tee.q)?;

        match self.lp1.c_src {
            None => s.serialize_field("lp1Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp1Cs", &x.val_scaled())?,
        }
        match self.lp1.c_load {
            None => s.serialize_field("lp1Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp1Cl", &x.val_scaled())?,
        }
        match self.lp1.l_src {
            None => s.serialize_field("lp1Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp1Ls", &x.val_scaled())?,
        }
        match self.lp1.l_load {
            None => s.serialize_field("lp1Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp1Ll", &x.val_scaled())?,
        }
        s.serialize_field("lp1Q", &self.lp1.q)?;
        match self.lp2.c_src {
            None => s.serialize_field("lp2Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp2Cs", &x.val_scaled())?,
        }
        match self.lp2.c_load {
            None => s.serialize_field("lp2Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp2Cl", &x.val_scaled())?,
        }
        match self.lp2.l_src {
            None => s.serialize_field("lp2Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp2Ls", &x.val_scaled())?,
        }
        match self.lp2.l_load {
            None => s.serialize_field("lp2Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("lp2Ll", &x.val_scaled())?,
        }
        s.serialize_field("lp2Q", &self.lp2.q)?;

        match self.hp1.c_src {
            None => s.serialize_field("hp1Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp1Cs", &x.val_scaled())?,
        }
        match self.hp1.c_load {
            None => s.serialize_field("hp1Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp1Cl", &x.val_scaled())?,
        }
        match self.hp1.l_src {
            None => s.serialize_field("hp1Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp1Ls", &x.val_scaled())?,
        }
        match self.hp1.l_load {
            None => s.serialize_field("hp1Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp1Ll", &x.val_scaled())?,
        }
        s.serialize_field("hp1Q", &self.hp1.q)?;
        match self.hp2.c_src {
            None => s.serialize_field("hp2Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp2Cs", &x.val_scaled())?,
        }
        match self.hp2.c_load {
            None => s.serialize_field("hp2Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp2Cl", &x.val_scaled())?,
        }
        match self.hp2.l_src {
            None => s.serialize_field("hp2Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp2Ls", &x.val_scaled())?,
        }
        match self.hp2.l_load {
            None => s.serialize_field("hp2Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("hp2Ll", &x.val_scaled())?,
        }
        s.serialize_field("hp2Q", &self.hp2.q)?;

        match self.bp1.c_src {
            None => s.serialize_field("bp1Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp1Cs", &x.val_scaled())?,
        }
        match self.bp1.c_load {
            None => s.serialize_field("bp1Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp1Cl", &x.val_scaled())?,
        }
        match self.bp1.l_src {
            None => s.serialize_field("bp1Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp1Ls", &x.val_scaled())?,
        }
        match self.bp1.l_load {
            None => s.serialize_field("bp1Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp1Ll", &x.val_scaled())?,
        }
        s.serialize_field("bp1Q", &self.bp1.q)?;
        match self.bp2.c_src {
            None => s.serialize_field("bp2Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp2Cs", &x.val_scaled())?,
        }
        match self.bp2.c_load {
            None => s.serialize_field("bp2Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp2Cl", &x.val_scaled())?,
        }
        match self.bp2.l_src {
            None => s.serialize_field("bp2Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp2Ls", &x.val_scaled())?,
        }
        match self.bp2.l_load {
            None => s.serialize_field("bp2Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp2Ll", &x.val_scaled())?,
        }
        s.serialize_field("bp2Q", &self.bp2.q)?;
        match self.bp3.c_src {
            None => s.serialize_field("bp3Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp3Cs", &x.val_scaled())?,
        }
        match self.bp3.c_load {
            None => s.serialize_field("bp3Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp3Cl", &x.val_scaled())?,
        }
        match self.bp3.l_src {
            None => s.serialize_field("bp3Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp3Ls", &x.val_scaled())?,
        }
        match self.bp3.l_load {
            None => s.serialize_field("bp3Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp3Ll", &x.val_scaled())?,
        }
        s.serialize_field("bp3Q", &self.bp3.q)?;
        match self.bp4.c_src {
            None => s.serialize_field("bp4Cs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp4Cs", &x.val_scaled())?,
        }
        match self.bp4.c_load {
            None => s.serialize_field("bp4Cl", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp4Cl", &x.val_scaled())?,
        }
        match self.bp4.l_src {
            None => s.serialize_field("bp4Ls", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp4Ls", &x.val_scaled())?,
        }
        match self.bp4.l_load {
            None => s.serialize_field("bp4Ll", &std::f64::NAN)?,
            Some(x) => s.serialize_field("bp4Ll", &x.val_scaled())?,
        }
        s.serialize_field("bp4Q", &self.bp4.q)?;

        match self.xfmr.lp {
            None => s.serialize_field("xfmrLp", &std::f64::NAN)?,
            Some(x) => s.serialize_field("xfmrLp", &x.val_scaled())?,
        }
        match self.xfmr.ls {
            None => s.serialize_field("xfmrLs", &std::f64::NAN)?,
            Some(x) => s.serialize_field("xfmrLs", &x.val_scaled())?,
        }
        s.serialize_field("xfmrKm", &self.xfmr.km)?;
        s.serialize_field("xfmrQp", &self.xfmr.qp)?;
        s.serialize_field("xfmrQs", &self.xfmr.qs)?;
        s.end()
    }
}
