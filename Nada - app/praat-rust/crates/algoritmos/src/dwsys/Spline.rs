// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Spline.cpp (David Weenink 1993-2024). Sin las órdenes de dibujo.
use super::FunctionSeries::*;
use crate::comun::*;
use praat_numeros::largo::Largo;
use praat_objetos::clases::{FunctionSeries, ISpline, MSpline, Spline};

const Spline_MAXIMUM_DEGREE: integer = 20;
fn NUMmspline2(points: S1, np: integer, order: integer, index: integer, x: f64) -> f64 {
    let mut m = [0.0; Spline_MAXIMUM_DEGREE as usize + 3];
    if index > np + order - 2 { return undefined }
    let index_b = (index - order + 1).max(1);
    if x < points[index_b] { return 0.0 }
    let index_e = (index_b + index.min(order)).min(np);
    if x > points[index_e] { return 0.0 }
    for k in 1..=order {
        let k1 = index - order + k;
        let k2 = k1 + 1;
        if k1 > 0 && k2 <= np && x >= points[k1] && x < points[k2] { m[k as usize] = 1.0 / (points[k2] - points[k1]) }
    }
    for k in 2..=order {
        for j in 1..=order - k + 1 {
            let mut k1 = index - order + j;
            let mut k2 = k1 + k;
            if k2 > 1 && k1 < 1 { k1 = 1 } else if k2 > np && k1 < np { k2 = np }
            if k1 > 0 && k2 <= np {
                let (p1, p2, j) = (points[k1], points[k2], j as usize);
                m[j] = k as f64 * fma(x - p1, m[j], (p2 - x) * m[j + 1]) / ((k - 1) as f64 * (p2 - p1));
            }
        }
    }
    m[1]
}
fn NUMispline2(points: S1, np: integer, order: integer, index: integer, x: f64) -> f64 {
    let index_b = (index - order + 1).max(1);
    if x < points[index_b] { return 0.0 }
    let index_e = (index_b + index.min(order)).min(np);
    if x > points[index_e] { return 1.0 }
    let mut j = index_e - 1;
    while j >= index_b && !(x > points[j]) { j -= 1 }
    let mut y = Largo::from(0.0);
    for m in index + 1..=j + order {
        let km = m - order;
        let kmp = (km + order + 1).min(np);
        y = y + Largo::from((points[kmp] - points[km.max(1)]) * NUMmspline2(points, np, order + 1, m, x));
    }
    (y / Largo::from((order + 1) as f64)).into()
}
fn suma(me: &Spline, x: f64, base: impl Fn(integer) -> f64) -> f64 {
    let mut result = 0.0;
    if x < me.xmin || x > me.xmax { return result }
    for (i, c) in me.coefficients.iter().enumerate() { if *c != 0.0 { result = fma(*c, base(i as integer + 1), result) } }
    result
}
impl Serie for MSpline {
    fn serie(&self) -> &FunctionSeries { self }
    fn v_evaluate(&self, x: f64) -> f64 { suma(self, x, |i| NUMmspline2(S1(&self.knots), self.numberOfKnots, self.degree + 1, i, x)) }
    /// Fuera del dominio Praat no toca `terms`; aquí quedan en cero.
    fn v_evaluateTerms(&self, x: f64) -> VEC {
        if x < self.xmin || x > self.xmax { return vec![0.0; self.numberOfCoefficients as usize] }
        (1..=self.numberOfCoefficients).map(|i| NUMmspline2(S1(&self.knots), self.numberOfKnots, self.degree + 1, i, x)).collect()
    }
}
impl Serie for ISpline {
    fn serie(&self) -> &FunctionSeries { self }
    fn v_evaluate(&self, x: f64) -> f64 { suma(self, x, |i| NUMispline2(S1(&self.knots), self.numberOfKnots, self.degree, i, x)) }
    fn v_evaluateTerms(&self, x: f64) -> VEC { (1..=self.numberOfCoefficients).map(|i| NUMispline2(S1(&self.knots), self.numberOfKnots, self.degree, i, x)).collect() }
}
fn grado(degree: integer) -> R<()> { require(degree <= Spline_MAXIMUM_DEGREE, || format!("Degree should be <= {Spline_MAXIMUM_DEGREE}.")) }
fn Spline_initKnots(me: &mut Spline, degree: integer, order: integer, interiorKnots: &[f64]) -> R<()> {
    grado(degree)?;
    let mut k = interiorKnots.to_vec();
    k.sort_by(f64::total_cmp);
    require(!k.is_empty() && k[0] > me.xmin && k[k.len() - 1] <= me.xmax, || "Knots should be inside domain.".into())?;
    me.degree = degree;
    let n = k.len() as integer + order;
    require(me.numberOfCoefficients == n, || format!("Number of coefficients should equal {n}."))?;
    me.numberOfKnots = k.len() as integer + 2;
    me.knots = [me.xmin].into_iter().chain(k).chain([me.xmax]).collect();
    Ok(())
}
pub fn Spline_init(me: &mut Spline, xmin: f64, xmax: f64, degree: integer, numberOfCoefficients: integer, numberOfKnots: integer) -> R<()> {
    grado(degree)?;
    FunctionSeries_init(me, xmin, xmax, numberOfCoefficients);
    me.knots = vec![0.0; numberOfKnots as usize];
    me.degree = degree;
    me.numberOfKnots = numberOfKnots;
    me.knots[0] = xmin;
    me.knots[numberOfKnots as usize - 1] = xmax;
    Ok(())
}
/// `Spline_getOrder` depende de la clase: grado + 1 en MSpline y grado en ISpline.
pub fn MSpline_getOrder(me: &MSpline) -> integer { me.degree + 1 }
pub fn ISpline_getOrder(me: &ISpline) -> integer { me.degree }
/// Vale para las dos clases: se le pasa la parte Spline de una copia.
pub fn Spline_scaleX(me: &mut Spline, xmin: f64, xmax: f64) {
    let a = (xmin - xmax) / (me.xmin - me.xmax);
    let b = fma(-a, me.xmin, xmin);
    for k in &mut me.knots { *k = fma(a, *k, b) }
    me.xmin = xmin;
    me.xmax = xmax;
}
pub fn MSpline_create(xmin: f64, xmax: f64, degree: integer, numberOfInteriorKnots: integer) -> R<MSpline> {
    let mut me = MSpline::default();
    let n = numberOfInteriorKnots + degree + 1;
    Spline_init(&mut me, xmin, xmax, degree, n, n + degree + 1).context(|| "MSpline not created.".into())?;
    Ok(me)
}
pub fn MSpline_createWithCoefficients(xmin: f64, xmax: f64, degree: integer, coefficients: &[f64], interiorKnots: &[f64]) -> R<MSpline> {
    let mut me = MSpline::default();
    (|| {
        grado(degree)?;
        FunctionSeries_initWithCoefficients(&mut me, xmin, xmax, coefficients, true);
        Spline_initKnots(&mut me, degree, degree + 1, interiorKnots)
    })().context(|| "MSpline not created from strings.".into())?;
    Ok(me)
}
pub fn ISpline_create(xmin: f64, xmax: f64, degree: integer, numberOfInteriorKnots: integer) -> R<ISpline> {
    let mut me = ISpline::default();
    let n = numberOfInteriorKnots + degree;
    Spline_init(&mut me, xmin, xmax, degree, n, n + degree).context(|| "ISpline not created.".into())?;
    Ok(me)
}
pub fn ISpline_createWithCoefficients(xmin: f64, xmax: f64, degree: integer, coefficients: &[f64], interiorKnots: &[f64]) -> R<ISpline> {
    let mut me = ISpline::default();
    (|| {
        require(degree <= Spline_MAXIMUM_DEGREE, || format!("Degree should should not exceed {Spline_MAXIMUM_DEGREE}"))?;
        FunctionSeries_initWithCoefficients(&mut me, xmin, xmax, coefficients, true);
        Spline_initKnots(&mut me, degree, degree, interiorKnots)
    })().context(|| "ISpline not created from strings.".into())?;
    Ok(me)
}
