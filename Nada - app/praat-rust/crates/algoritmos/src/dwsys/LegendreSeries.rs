// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/LegendreSeries.cpp (David Weenink 1993-2024).
use super::FunctionSeries::*;
use super::Polynomial::{Polynomial_create, Polynomial_scaleX, por_recurrencia};
use crate::comun::*;
use praat_objetos::clases::{FunctionSeries, LegendreSeries, Polynomial};

impl Serie for LegendreSeries {
    fn serie(&self) -> &FunctionSeries { self }
    fn v_evaluate(&self, mut x: f64) -> f64 {
        if x < self.xmin || x > self.xmax { return undefined }
        let c = S1(&self.coefficients);
        let mut p = c[1];
        x = (fma(2.0, x, -self.xmin) - self.xmax) / (self.xmax - self.xmin);
        let mut pim1 = x;
        if self.numberOfCoefficients > 1 {
            let twox = 2.0 * x;
            let (mut pim2, mut f2, mut d) = (1.0, x, 1.0);
            p = fma(c[2], pim1, p);
            for i in 3..=self.numberOfCoefficients {
                let f1 = d;
                d += 1.0;
                f2 += twox;
                let pi = fma(f2, pim1, -(f1 * pim2)) / d;
                p = fma(c[i], pi, p);
                pim2 = pim1;
                pim1 = pi;
            }
        }
        p
    }
    fn v_evaluateTerms(&self, mut x: f64) -> VEC {
        let n = self.numberOfCoefficients as usize;
        if x < self.xmin || x > self.xmax { return vec![undefined; n] }
        x = (fma(2.0, x, -self.xmin) - self.xmax) / (self.xmax - self.xmin);
        let mut t = vec![1.0; n];
        if n > 1 {
            let twox = 2.0 * x;
            let (mut f2, mut d) = (x, 1.0);
            t[1] = x;
            for i in 2..n {
                let f1 = d;
                d += 1.0;
                f2 += twox;
                t[i] = fma(f2, t[i - 1], -(f1 * t[i - 2])) / d;
            }
        }
        t
    }
    fn v_getExtrema(&self, x1: f64, x2: f64) -> R<Extremos> { FunctionSeries_getExtrema(&LegendreSeries_to_Polynomial(self), x1, x2) }
}
pub fn LegendreSeries_create(xmin: f64, xmax: f64, numberOfPolynomials: integer) -> LegendreSeries {
    let mut me = LegendreSeries::default();
    FunctionSeries_init(&mut me, xmin, xmax, numberOfPolynomials);
    me
}
pub fn LegendreSeries_createWithCoefficients(xmin: f64, xmax: f64, coefficients: &[f64]) -> LegendreSeries {
    let mut me = LegendreSeries::default();
    FunctionSeries_initWithCoefficients(&mut me, xmin, xmax, coefficients, false);
    me
}
pub fn LegendreSeries_getDerivative(me: &LegendreSeries) -> LegendreSeries {
    let mut thee = LegendreSeries_create(me.xmin, me.xmax, me.numberOfCoefficients - 1);
    for n in 1..me.numberOfCoefficients {
        let (mut k, mut n2) = (0, n - 1);
        while n2 >= 0 {
            let t = &mut thee.coefficients[n2 as usize];
            *t = fma((2 * n - 4 * k - 1) as f64, me.coefficients[n as usize], *t);
            k += 1;
            n2 -= 2;
        }
    }
    thee
}
pub fn LegendreSeries_to_Polynomial(me: &LegendreSeries) -> Polynomial { a_polinomio(me, |n| ((2.0 * n - 1.0) / n, 0.0, -(n - 1.0) / n)) }
pub(super) fn a_polinomio(me: &FunctionSeries, abc: impl Fn(f64) -> (f64, f64, f64)) -> Polynomial {
    let mut thee = Polynomial_create(-1.0, 1.0, me.numberOfCoefficients - 1);
    thee.coefficients[0] = me.coefficients[0];
    if me.numberOfCoefficients == 1 { return thee }
    thee.coefficients[1] = me.coefficients[1];
    let mut pnm1 = vec![0.0; me.coefficients.len()];
    pnm1[1] = 1.0;
    por_recurrencia(me, &mut thee, pnm1, abc);
    if me.xmin != -1.0 || me.xmax != 1.0 { Polynomial_scaleX(&thee, me.xmin, me.xmax) } else { thee }
}
