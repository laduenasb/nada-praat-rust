// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Sound_to_CPP.cpp (David Weenink 2024-2026).
use super::PowerCepstrogram::*;
use super::Sound_to_PowerCepstrogram::Sound_to_PowerCepstrogram;
use crate::comun::*;
use crate::fon::kVector_peakInterpolation;
use praat_objetos::clases::{Sound, CPP};

pub fn Sound_to_CPP(me: &Sound, pitchFloor: f64, pitchCeiling: f64, dt: f64, maximumFrequency: f64, preEmphasisFrequency: f64, subtractTrendBeforeSmoothing: bool,
    timeAveragingWindow: f64, quefrencyAveragingWindow: f64, t: kVector_peakInterpolation, ajuste: Ajuste) -> R<CPP> {
    (|| {
        let mut ps = Sound_to_PowerCepstrogram(me, pitchFloor, dt, maximumFrequency, preEmphasisFrequency)?;
        if subtractTrendBeforeSmoothing { ps = PowerCepstrogram_subtractTrend(&ps, ajuste)? }
        PowerCepstrogram_to_CPP(&PowerCepstrogram_smooth(&ps, timeAveragingWindow, quefrencyAveragingWindow)?, pitchFloor, pitchCeiling, t, ajuste)
    })().context(|| format!("{}: canot create CPP.", messageName(me)))
}
