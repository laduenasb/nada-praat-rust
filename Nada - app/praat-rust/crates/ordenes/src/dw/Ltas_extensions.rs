// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Ltas_extensions.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
pub fn Ltas_fitTrendLine(me: &Ltas, mut fmin: f64, mut fmax: f64, lnf: bool, method: i64, a: &mut f64, b: &mut f64) -> R<()> {
    (|| -> R<()> {
        if fmax <= fmin {
            fmin = me.xmin;
            fmax = me.xmax;
        }
        let mut ifmin = 0;
        let mut ifmax = 0;
        let numberOfSamples = Sampled_getWindowSamples(me, fmin, fmax, &mut ifmin, &mut ifmax);
        if !(numberOfSamples > 1) { return throw("There should be at least two data points to fit *a line."); }
        let mut x = vec![0.0; (numberOfSamples) as usize];
        let mut y = vec![0.0; (numberOfSamples) as usize];
        for i in ifmin..=ifmax {
            let ixy = i - ifmin + 1;
            x[u(ixy)] = fma((i - 1) as f64, me.dx, me.x1);
            if lnf {
                x[u(ixy)] = log10(x[u(ixy)]);
            }
            y[u(ixy)] = me.z[p(1, i)];
        }
        (*a, *b) = NUMlineFit(&x, &y, method)?;
        Ok(())
    })().context(|| "Tilt line not determined.".into())
}
