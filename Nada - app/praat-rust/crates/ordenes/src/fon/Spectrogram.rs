// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Spectrogram.cpp (Paul Boersma, 2026 yjzxkxdn (colour schemes)), sin los dibujos.
use super::*;
pub fn Spectrogram_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: i64, df: f64, f1: f64) -> R<Spectrogram> {
    (|| -> R<Spectrogram> {
        let mut me = Spectrogram::default();
        Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1)?;
        Ok(me)
    })().context(|| "Spectrogram not created.".into())
}
pub fn Matrix_to_Spectrogram(me: &Matrix) -> R<Spectrogram> {
    (|| -> R<Spectrogram> {
        let mut thee = Spectrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to Spectrogram.", messageName(me)))
}
pub fn Spectrogram_to_Matrix(me: &Spectrogram) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}

