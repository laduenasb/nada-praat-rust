// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Harmonicity.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Harmonicity_getSoundingValues(me: &Harmonicity, mut tmin: f64, mut tmax: f64) -> Vec<f64> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut imin = 0;
    let mut imax = 0;
    let numberOfFrames = Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax);
    if numberOfFrames < 1 {
        return Default::default();
    }
    let mut soundingValues = vec![0.0; (numberOfFrames) as usize];
    let mut numberOfSoundingFrames = 0;
    for iframe in imin..=imax {
        if me.z[p(1, iframe)] != -200.0 {
            numberOfSoundingFrames += 1;
            soundingValues[u(numberOfSoundingFrames)] = me.z[p(1, iframe)];
        }
    }
    if numberOfSoundingFrames < 1 {
        return Default::default();
    }
    soundingValues.truncate(numberOfSoundingFrames as usize);
    soundingValues
}
pub fn Harmonicity_getMean(me: &Harmonicity, tmin: f64, tmax: f64) -> f64 {
    let soundingValues = Harmonicity_getSoundingValues(me, tmin, tmax);
    NUMmean(&soundingValues)
}
pub fn Harmonicity_getStandardDeviation(me: &Harmonicity, tmin: f64, tmax: f64) -> f64 {
    let soundingValues = Harmonicity_getSoundingValues(me, tmin, tmax);
    NUMstdev(&soundingValues)
}
pub fn Harmonicity_getQuantile(me: &Harmonicity, quantile: f64) -> f64 {
    let mut soundingValues = Harmonicity_getSoundingValues(me, 0.0, 0.0);
    sort_e_VEC_inout(&mut soundingValues);
    NUMquantile(&soundingValues, quantile)
}
pub fn Harmonicity_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64) -> R<Harmonicity> {
    (|| -> R<Harmonicity> {
        let mut me = Harmonicity::default();
        Matrix_init(&mut me, tmin, tmax, nt, dt, t1, 1.0, 1.0, 1, 1.0, 1.0)?;
        Ok(me)
    })().context(|| "Harmonicity not created.".into())
}
pub fn Harmonicity_to_Matrix(me: &Harmonicity) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}not converted to Matrix.", messageName(me)))
}
pub fn Matrix_to_Harmonicity(me: &Matrix) -> R<Harmonicity> {
    (|| -> R<Harmonicity> {
        let mut thee = Harmonicity_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        asigna(&mut thee.z.cells, me.z.row(1));
        Ok(thee)
    })().context(|| format!("{}not converted to Harmonicity.", messageName(me)))
}

