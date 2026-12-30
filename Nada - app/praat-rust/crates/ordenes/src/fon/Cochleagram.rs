// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Cochleagram.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Cochleagram_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, df: f64, nf: i64) -> R<Cochleagram> {
    (|| -> R<Cochleagram> {
        let mut me = Cochleagram::default();
        Matrix_init(&mut me, tmin, tmax, nt, dt, t1, 0.0, nf as f64 * df, nf, df, 0.5 * df)?;
        Ok(me)
    })().context(|| format!("Cochleagram with {} times and {} frequencies not created.", nt, nf))
}
pub fn Cochleagram_difference(me: &Cochleagram, thee: &Cochleagram, mut tmin: f64, mut tmax: f64) -> R<f64> {
    (|| -> R<f64> {
        if me.nx != thee.nx || me.dx != thee.dx || me.x1 != thee.x1 {
            return throw("Unequal time samplings.");
        }
        if !(me.ny == thee.ny) { return throw("Unequal numbers of frequencies."); }
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        let mut itmin = 0;
        let mut itmax = 0;
        let nt = Matrix_getWindowSamplesX(me, tmin, tmax, &mut itmin, &mut itmax)?;
        if !(nt > 0) { return throw("Window too short."); }
        let mut diff = Largo::from(0.0);
        for itime in itmin..=itmax {
            for ifreq in 1..=me.ny {
                let d = me.z[p(ifreq, itime)] - thee.z[p(ifreq, itime)];
                diff += Largo::from(d * d);
            }
        }
        diff /= Largo::entero(nt * me.ny);
        Ok(sqrt(diff.f64()))
    })().context(|| format!("{} & {}: difference not computed.", messageName(me), messageName(thee)))
}
pub fn Matrix_to_Cochleagram(me: &Matrix) -> R<Cochleagram> {
    (|| -> R<Cochleagram> {
        let mut thee = Cochleagram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.dy, me.ny)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to Cochleagram.", messageName(me)))
}
pub fn Cochleagram_to_Matrix(me: &Cochleagram) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}

