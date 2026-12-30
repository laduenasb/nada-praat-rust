// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/CCs_to_DTW.cpp y Sounds_to_DTW.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwtools::{CC::*, DTW::*, MFCC::*};
use praat_melder::progreso::{self, Progreso};
use praat_numeros::*;
use praat_objetos::clases::{Sound, CC, DTW};

/// En los cuadros de los bordes no hay regresión y `r` conserva lo que tuviera.
/// Praat empieza con memoria sin inicializar; aquí, con ceros.
fn regression(r: &mut [f64], me: &CC, frameNumber: integer, numberOfCoefficients: integer) {
    let medio = numberOfCoefficients / 2;
    let (m, n) = (medio as f64, numberOfCoefficients as f64);
    let sumsq = m * fma(m, n / 3.0 + 1.0, 1.0 / 3.0);
    if frameNumber <= medio || frameNumber >= me.nx - medio { return }
    r.fill(0.0);
    let nmin = CC_getMinimumNumberOfCoefficients(me, frameNumber - medio, frameNumber + medio);
    for i in 1..=nmin + 1 {
        let mut ri = Largo::from(0.0);
        for j in -medio..=medio {
            let cf = &me.frame[(frameNumber + j) as usize - 1];
            if i <= cf.c.len() as integer { ri += Largo::from(if i == 1 { cf.c0 } else { cf.c[i as usize - 1] } * j as f64) }
        }
        r[i as usize - 1] = ri.f64() / sumsq / me.dx;
    }
}
pub fn CCs_to_DTW(me: &CC, thee: &CC, coefficientWeight: f64, logEnergyWeight: f64, coefficientRegressionWeight: f64, logEnergyRegressionWeight: f64, regressionWindowLength: f64) -> R<DTW> {
    (|| {
        let mut n = ifloor(regressionWindowLength / me.dx)?;
        require(me.maximumNumberOfCoefficients == thee.maximumNumberOfCoefficients, || "The maximum number of coefficients should be equal.".into())?;
        require(!(coefficientRegressionWeight != 0.0 && n < 2), || "Time window for regression is too small.".into())?;
        if n % 2 == 0 { n += 1 }
        let mut him = DTW_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, thee.xmin, thee.xmax, thee.nx, thee.dx, thee.x1);
        let mut ri = vec![0.0; me.maximumNumberOfCoefficients as usize + 1];
        let mut rj = ri.clone();
        let L = |x: f64| Largo::from(x);
        let _progreso = Progreso::nuevo("CCs to DTW")?;
        for i in 1..=me.nx {
            let fi = &me.frame[i as usize - 1];
            if coefficientRegressionWeight != 0.0 || logEnergyRegressionWeight != 0.0 { regression(&mut ri, me, i, n) }
            for j in 1..=thee.nx {
                let fj = &thee.frame[j as usize - 1];
                let nc = fj.numberOfCoefficients as usize;
                let mut dist = L(0.0);
                if coefficientWeight != 0.0 {
                    require(fi.c.len() >= nc, || "Unequal numbers of coefficients.".into())?;   // Praat leería fuera del cuadro
                    for k in 0..nc { let d = fi.c[k] - fj.c[k]; dist += L(d * d) }
                    dist = dist * L(coefficientWeight);
                }
                if logEnergyWeight != 0.0 { let d = fi.c0 - fj.c0; dist += L(logEnergyWeight * d * d) }
                if coefficientRegressionWeight != 0.0 {
                    let mut distr = L(0.0);
                    regression(&mut rj, thee, j, n);
                    for k in 1..=nc { let d = ri[k] - rj[k]; distr += L(d * d) }
                    dist += L(coefficientRegressionWeight) * distr;
                }
                if logEnergyRegressionWeight != 0.0 {
                    if coefficientRegressionWeight == 0.0 { regression(&mut rj, thee, j, n) }
                    let d = ri[0] - rj[0];
                    dist += L(logEnergyRegressionWeight * d * d);
                }
                dist /= L(coefficientWeight + logEnergyWeight + coefficientRegressionWeight + logEnergyRegressionWeight);
                him.z[(i as usize, j as usize)] = sqrt(dist.f64());
            }
            if i % 10 == 1 {
                progreso::avisa(0.999 * i as f64 / me.nx as f64,
                    &format!("Calculate distances: frame {i} from {}.", me.nx))?;
            }
        }
        Ok(him)
    })().context(|| "DTW not created from CCs.".into())
}
pub fn Sounds_to_DTW(me: &Sound, thee: &Sound, analysisWidth: f64, dt: f64, band: f64, slope: integer) -> R<DTW> {
    (|| {
        let mfcc = |s: &Sound| Sound_to_MFCC(s, 12, analysisWidth, dt, 100.0, 0.0, 100.0);
        let (a, b) = (mfcc(me)?, mfcc(thee)?);
        let mut him = CCs_to_DTW(&a, &b, 1.0, 0.0, 0.0, 0.0, 0.0)?;
        let p = DTW_to_Polygon(&him, band, slope)?;
        DTW_Polygon_findPathInside(&mut him, &p, slope)?;
        Ok(him)
    })().context(|| format!("{}: no DTW created.", messageName(me)))
}
