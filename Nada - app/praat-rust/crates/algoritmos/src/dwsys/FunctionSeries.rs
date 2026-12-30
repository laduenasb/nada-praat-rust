// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/FunctionSeries.cpp (David Weenink 1993-2024). Los métodos virtuales están en el rasgo `Serie`.
use crate::comun::*;
use praat_numeros::dcomplex;
use praat_objetos::clases::{ChebyshevSeries, FunctionSeries, LegendreSeries, Polynomial};

/// (xmin, ymin, xmax, ymax)
pub type Extremos = (f64, f64, f64, f64);
pub trait Serie: Sync {
    fn serie(&self) -> &FunctionSeries;
    fn v_evaluate(&self, x: f64) -> f64;
    fn v_evaluate_z(&self, _z: dcomplex) -> dcomplex { dcomplex(undefined, undefined) }
    fn v_evaluateTerms(&self, x: f64) -> VEC;
    fn v_getExtrema(&self, x1: f64, x2: f64) -> R<Extremos> { Ok(extremos_en_rejilla(self, x1, x2)) }
}
pub fn extremos_en_rejilla<S: Serie + ?Sized>(me: &S, x1: f64, x2: f64) -> Extremos {
    let numberOfPoints = 1000;
    let dx = (x2 - x1) / (numberOfPoints - 1) as f64;
    let mut x = x1;
    let (mut xmn, mut xmx, mut ymn) = (x, x, me.v_evaluate(x));
    let mut ymx = ymn;
    for _ in 2..=numberOfPoints {
        x += dx;
        let y = me.v_evaluate(x);
        if y > ymx { ymx = y; xmx = x; } else if y < ymn { ymn = y; xmn = x; }
    }
    (xmn, ymn, xmx, ymx)
}
pub fn FunctionSeries_init(me: &mut FunctionSeries, xmin: f64, xmax: f64, numberOfCoefficients: integer) {
    me.coefficients = vec![0.0; numberOfCoefficients.max(0) as usize];
    me.numberOfCoefficients = numberOfCoefficients;
    me.xmin = xmin;
    me.xmax = xmax;
}
pub fn FunctionSeries_create(xmin: f64, xmax: f64, numberOfCoefficients: integer) -> FunctionSeries {
    let mut me = FunctionSeries::default();
    FunctionSeries_init(&mut me, xmin, xmax, numberOfCoefficients);
    me
}
pub fn FunctionSeries_initWithCoefficients(me: &mut FunctionSeries, xmin: f64, xmax: f64, coefficients: &[f64], allowTrailingZeros: bool) {
    let mut n = coefficients.len();
    if !allowTrailingZeros { while n > 1 && coefficients[n - 1] == 0.0 { n -= 1 } }
    FunctionSeries_init(me, xmin, xmax, n as integer);
    me.coefficients.copy_from_slice(&coefficients[..n]);
}
/// `resize` de FunctionSeries_def.h
pub fn resize(me: &mut FunctionSeries, n: integer) { me.coefficients.resize(n as usize, 0.0); me.numberOfCoefficients = n; }
pub fn FunctionSeries_getDegree(me: &FunctionSeries) -> integer { me.numberOfCoefficients - 1 }
pub fn FunctionSeries_setDomain(me: &mut FunctionSeries, xmin: f64, xmax: f64) { me.xmin = xmin; me.xmax = xmax; }
pub fn FunctionSeries_evaluate(me: &impl Serie, x: f64) -> f64 { me.v_evaluate(x) }
pub fn FunctionSeries_evaluate_z(me: &impl Serie, z: dcomplex) -> dcomplex { me.v_evaluate_z(z) }
pub fn FunctionSeries_evaluateTerms(me: &impl Serie, x: f64) -> VEC { me.v_evaluateTerms(x) }
pub fn FunctionSeries_getExtrema(me: &impl Serie, mut x1: f64, mut x2: f64) -> R<Extremos> {
    if x2 <= x1 { x1 = me.serie().xmin; x2 = me.serie().xmax; }
    me.v_getExtrema(x1, x2)
}
pub fn FunctionSeries_getMinimum(me: &impl Serie, x1: f64, x2: f64) -> R<f64> { Ok(FunctionSeries_getExtrema(me, x1, x2)?.1) }
pub fn FunctionSeries_getXOfMinimum(me: &impl Serie, x1: f64, x2: f64) -> R<f64> { Ok(FunctionSeries_getExtrema(me, x1, x2)?.0) }
pub fn FunctionSeries_getMaximum(me: &impl Serie, x1: f64, x2: f64) -> R<f64> { Ok(FunctionSeries_getExtrema(me, x1, x2)?.3) }
pub fn FunctionSeries_getXOfMaximum(me: &impl Serie, x1: f64, x2: f64) -> R<f64> { Ok(FunctionSeries_getExtrema(me, x1, x2)?.2) }
pub fn FunctionSeries_setCoefficient(me: &mut FunctionSeries, index: integer, value: f64) -> R<()> {
    require(index > 0 && index <= me.numberOfCoefficients, || format!("Index out of range [1, {}].", me.numberOfCoefficients))?;
    require(value == 0.0 && index < me.numberOfCoefficients, || "You should not remove the highest degree term.".into())?;
    me.coefficients[index as usize - 1] = value;
    Ok(())
}
/// La serie de cualquiera de las tres clases, para las órdenes comunes.
pub fn como_serie(x: &dyn praat_objetos::thing::Data) -> Option<&dyn Serie> {
    let a = x.as_any();
    a.downcast_ref::<Polynomial>().map(|p| p as &dyn Serie).or_else(|| a.downcast_ref::<LegendreSeries>().map(|p| p as &dyn Serie))
        .or_else(|| a.downcast_ref::<ChebyshevSeries>().map(|p| p as &dyn Serie))
        .or_else(|| a.downcast_ref::<praat_objetos::clases::MSpline>().map(|p| p as &dyn Serie)).or_else(|| a.downcast_ref::<praat_objetos::clases::ISpline>().map(|p| p as &dyn Serie))
}
