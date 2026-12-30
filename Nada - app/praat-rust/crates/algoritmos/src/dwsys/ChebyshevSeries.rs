// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/ChebyshevSeries.cpp (David Weenink 1993-2024).
use super::FunctionSeries::*;
use super::LegendreSeries::a_polinomio;
use crate::comun::*;
use praat_objetos::clases::{ChebyshevSeries, FunctionSeries, Polynomial};

impl Serie for ChebyshevSeries {
    fn serie(&self) -> &FunctionSeries { self }
    fn v_evaluate(&self, mut x: f64) -> f64 {
        if x < self.xmin || x > self.xmax { return undefined }
        let c = S1(&self.coefficients);
        let (mut d1, mut d2) = (0.0, 0.0);
        if self.numberOfCoefficients > 1 {
            x = (fma(2.0, x, -self.xmin) - self.xmax) / (self.xmax - self.xmin);
            let twox = 2.0 * x;
            for i in (2..=self.numberOfCoefficients).rev() {
                let tmp = d1;
                d1 = fma(twox, d1, -d2) + c[i];
                d2 = tmp;
            }
        }
        fma(x, d1, -d2) + c[1]
    }
    fn v_evaluateTerms(&self, x: f64) -> VEC {
        let n = self.numberOfCoefficients as usize;
        if x < self.xmin || x > self.xmax { return vec![undefined; n] }
        let mut t = vec![1.0; n];
        if n > 1 {
            let x = (fma(2.0, x, -self.xmin) - self.xmax) / (self.xmax - self.xmin);
            t[1] = x;
            for i in 2..n { t[i] = fma(2.0 * x, t[i - 1], -t[i - 2]) }
        }
        t
    }
    fn v_getExtrema(&self, x1: f64, x2: f64) -> R<Extremos> { FunctionSeries_getExtrema(&ChebyshevSeries_to_Polynomial(self), x1, x2) }
}
pub fn ChebyshevSeries_create(xmin: f64, xmax: f64, numberOfPolynomials: integer) -> ChebyshevSeries {
    let mut me = ChebyshevSeries::default();
    FunctionSeries_init(&mut me, xmin, xmax, numberOfPolynomials);
    me
}
pub fn ChebyshevSeries_createWithCoefficients(xmin: f64, xmax: f64, coefficients: &[f64]) -> ChebyshevSeries {
    let mut me = ChebyshevSeries::default();
    FunctionSeries_initWithCoefficients(&mut me, xmin, xmax, coefficients, false);
    me
}
pub fn ChebyshevSeries_to_Polynomial(me: &ChebyshevSeries) -> Polynomial { a_polinomio(me, |_| (2.0, 0.0, -1.0)) }
