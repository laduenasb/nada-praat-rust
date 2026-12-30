// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Intensity.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Intensity_init(me: &mut Intensity, tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64) -> R<()> {
    Matrix_init(me, tmin, tmax, nt, dt, t1, 1.0, 1.0, 1, 1.0, 1.0)
}
pub fn Intensity_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64) -> R<Intensity> {
    (|| -> R<Intensity> {
        let mut me = Intensity::default();
        Intensity_init(&mut me, tmin, tmax, nt, dt, t1)?;
        Ok(me)
    })().context(|| "Intensity not created.".into())
}
pub fn Intensity_to_Matrix(me: &Intensity) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
pub fn Matrix_to_Intensity(me: &Matrix) -> R<Intensity> {
    (|| -> R<Intensity> {
        let mut thee = Intensity::default();
        Matrix::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to Intensity.", messageName(me)))
}
// REVISAR: nombre Intensity_units_DB
pub fn Intensity_getQuantile(me: &Intensity, tmin: f64, tmax: f64, quantile: f64) -> R<f64> {
    Ok(Sampled_getQuantile(me, tmin, tmax, quantile, 0, Intensity_units_DB)?)
}
// REVISAR: nombre Intensity_averaging_MEDIAN
pub fn Intensity_getAverage(me: &Intensity, tmin: f64, tmax: f64, averagingMethod: i64) -> R<f64> {
    Ok(if averagingMethod == Intensity_averaging_MEDIAN { Intensity_getQuantile(me, tmin, tmax, 0.50)? } else { Sampled_getMean_standardUnit(me, tmin, tmax, 0, averagingMethod, true)? })
}

