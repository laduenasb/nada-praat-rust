// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/Cepstrumc.cpp (David Weenink).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_melder::progreso::{self, Progreso};
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
/// En Praat `c` empieza en 1 y c [0] se lee fuera del vector (la energía está en c0): su valor no es reproducible. Aquí 0.
fn c(f: &Cepstrumc_Frame, k: i64) -> f64 { if k == 0 { 0.0 } else { f.c[u(k)] } }
pub fn regression(r: &mut [f64], me: &Cepstrumc, frameNumber: i64, numberOfRegressionFrames: i64) {
    llena(r, 0.0);
    if frameNumber <= numberOfRegressionFrames / 2 || frameNumber > me.nx - numberOfRegressionFrames / 2 {
        return;
    }
    let mut nc = INTEGER_MAX;
    let mut sumsq = Largo::from(0.0);
    for j in -numberOfRegressionFrames / 2..=numberOfRegressionFrames / 2 {
        let f = &me.frame[u(frameNumber + j)];
        if (f.nCoefficients as i64) < nc {
            nc = f.nCoefficients as i64;
        }
        sumsq += Largo::entero(j * j);
    }
    for i in 0..=nc {
        for j in -numberOfRegressionFrames / 2..=numberOfRegressionFrames / 2 {
            let f = &me.frame[u(frameNumber + j)];
            r[u(i + 1)] += c(f, i) * j as f64 / (sumsq.f64() * me.dx);
        }
    }
}
pub fn Cepstrumc_to_DTW(me: &Cepstrumc, thee: &Cepstrumc, wc: f64, wle: f64, wr: f64, wer: f64, dtr: f64, matchStart: i64, matchEnd: i64, constraint: i64) -> R<DTW> {
    (|| -> R<DTW> {
        let mut numberOfRegressionFrames = Melder_ifloor(dtr / me.dx)?;
        if !(me.maxnCoefficients == thee.maxnCoefficients) { return throw("Cepstrumc orders should be equal."); }
        if (wr != 0.0 && numberOfRegressionFrames < 2) { return throw("Time window for regression coefficients too small."); }
        if numberOfRegressionFrames % 2 == 0 {
            numberOfRegressionFrames += 1;
        }
        if wr != 0.0 {}
        let mut him = alg::DTW_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, thee.xmin, thee.xmax, thee.nx, thee.dx, thee.x1);
        let mut ri = vec![0.0; (me.maxnCoefficients as i64 + 1) as usize];
        let mut rj = vec![0.0; (me.maxnCoefficients as i64 + 1) as usize];
        let _progreso = Progreso::nuevo("")?;
        for iframe in 1..=me.nx {
            let fi = &me.frame[u(iframe)];
            regression(&mut ri, me, iframe, numberOfRegressionFrames);
            for jframe in 1..=thee.nx {
                let fj = &thee.frame[u(jframe)];
                let mut dist = Largo::from(0.0);
                let mut distr = Largo::from(0.0);
                if wc != 0.0 {
                    for k in 1..=fj.nCoefficients as i64 {
                        let dci = c(fi, k) - c(fj, k);
                        dist += Largo::from(dci * dci);
                    }
                    dist *= Largo::from(wc);
                }
                let dc0 = c(fi, 0) - c(fj, 0);
                dist += Largo::from(wle * dc0 * dc0);
                if wr != 0.0 {
                    regression(&mut rj, thee, jframe, numberOfRegressionFrames);
                    for k in 1..=fj.nCoefficients as i64 {
                        let drci = ri[u(k + 1)] - rj[u(k + 1)];
                        distr += Largo::from(drci * drci);
                    }
                    dist += Largo::from(wr) * distr;
                }
                if wer != 0.0 {
                    if wr == 0.0 {
                        regression(&mut rj, thee, jframe, numberOfRegressionFrames);
                    }
                    let drc0 = ri[u(1)] - rj[u(1)];
                    dist += Largo::from(wer * drc0 * drc0);
                }
                dist /= Largo::from(wc + wle + wr + wer);
                him.z[p(iframe, jframe)] = sqrt(dist.f64());
            }
            progreso::avisa(iframe as f64 / me.nx as f64,
                &format!("Calculate distances: frame {iframe} from {}.", me.nx))?;
        }
        alg::DTW_findPath(&mut him, matchStart != 0, matchEnd != 0, constraint)?;
        Ok(him)
    })().context(|| "DTW not created.".into())
}
