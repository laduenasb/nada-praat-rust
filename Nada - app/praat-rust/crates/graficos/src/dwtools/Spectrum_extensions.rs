// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Spectrum_extensions.cpp. Copyright (C) 1993-2021 David Weenink
use crate::comun::*;

pub fn Spectrum_drawPhases(me: &Spectrum, g: &mut Graphics, fmin: f64, fmax: f64, phase_min: f64, phase_max: f64, unwrap: i64, _nada: bool) -> R<()> {
    let mut thee: Matrix = Default::default();
    let reverse_sign = me.z[p(1, 1)] < 0.0;
    if unwrap != 0 {
        let (m, n, iphase) = alg::Spectrum_unwrap(me)?;
        MelderInfo_writeLine(&format!("Number of spectral values: {n}"));   // Praat los dice con Melder_information
        MelderInfo_writeLine(&format!(" iphase = {iphase}"));
        thee = m;
    } else {
        thee = alg::Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, 1.0, 2.0, 2, 1.0, 1.0);
        for i in 1..=me.nx {
            thee.z[p(2, i)] = if reverse_sign { atan2(-me.z[p(2, i)], -me.z[p(1, i)]) } else { atan2(me.z[p(2, i)], me.z[p(1, i)]) };
        }
    }
    Matrix_drawRows(&thee, g, fmin, fmax, 1.9, 2.1, phase_min, phase_max)?;
    Ok(())
}
