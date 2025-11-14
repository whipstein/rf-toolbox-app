#![allow(unused)]
use rfkit::prelude::*;
use serde::ser::{SerializeStruct, Serializer};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct PiTeeNetwork {
    pub c_src: Option<UnitVal>,
    pub c_load: Option<UnitVal>,
    pub l: Option<UnitVal>,
    pub l_src: Option<UnitVal>,
    pub l_load: Option<UnitVal>,
    pub c: Option<UnitVal>,
    pub q: f64,
}

impl PiTeeNetwork {
    pub fn new() -> Self {
        PiTeeNetwork::default()
    }
}

impl Default for PiTeeNetwork {
    fn default() -> Self {
        Self {
            c_src: None,
            c_load: None,
            l: None,
            l_src: None,
            l_load: None,
            c: None,
            q: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct EllNetwork {
    pub c: Option<UnitVal>,
    pub l: Option<UnitVal>,
    pub q: f64,
}

impl EllNetwork {
    pub fn new() -> Self {
        EllNetwork::default()
    }
}

impl Default for EllNetwork {
    fn default() -> Self {
        Self {
            c: None,
            l: None,
            q: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct ClclNetwork {
    pub c_src: Option<UnitVal>,
    pub c_load: Option<UnitVal>,
    pub l_src: Option<UnitVal>,
    pub l_load: Option<UnitVal>,
    pub q: f64,
}

impl ClclNetwork {
    pub fn new() -> Self {
        ClclNetwork::default()
    }
}

impl Default for ClclNetwork {
    fn default() -> Self {
        Self {
            c_src: None,
            c_load: None,
            l_src: None,
            l_load: None,
            q: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct XfmrNetwork {
    pub lp: Option<UnitVal>,
    pub ls: Option<UnitVal>,
    pub km: f64,
    pub qp: f64,
    pub qs: f64,
}

impl XfmrNetwork {
    pub fn new() -> Self {
        XfmrNetwork::default()
    }
}

impl Default for XfmrNetwork {
    fn default() -> Self {
        Self {
            lp: None,
            ls: None,
            km: 0.0,
            qp: 0.0,
            qs: 0.0,
        }
    }
}
