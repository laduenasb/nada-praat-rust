// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Polynomial.cpp (David Weenink 1993-2026).
use super::FunctionSeries::*;
use super::Roots::Polynomial_to_Roots;
use crate::comun::*;
use praat_numeros::{dcomplex, NUMnrbis, NUMpolynomial_recurrence, NUMridders};
use praat_objetos::clases::{FunctionSeries, Polynomial, Roots};

fn l(x: f64) -> Largo { Largo::from(x) }
/// (valor, derivada)
pub fn Polynomial_evaluateWithDerivative(me: &Polynomial, x: f64) -> (f64, f64) {
    let (c, x) = (S1(&me.coefficients), l(x));
    let (mut p, mut dp) = (l(c[me.numberOfCoefficients]), l(0.0));
    for i in (1..me.numberOfCoefficients).rev() { dp = dp * x + p; p = p * x + l(c[i]); }
    (p.into(), dp.into())
}
pub fn Polynomial_evaluateDerivatives(me: &Polynomial, x: f64, mut numberOfDerivatives: integer) -> VEC {
    let c = S1(&me.coefficients);
    let degree = me.numberOfCoefficients - 1;
    let mut d = V1::zero(numberOfDerivatives + 1);
    numberOfDerivatives = numberOfDerivatives.min(degree);
    d[1] = c[me.numberOfCoefficients];
    for i in (0..degree).rev() {
        for j in (1..=numberOfDerivatives.min(degree - i)).rev() { d[j + 1] = fma(d[j + 1], x, d[j]) }
        d[1] = fma(d[1], x, c[i + 1]);
    }
    let mut fact = 1.0;
    for j in 2..=numberOfDerivatives { fact *= j as f64; d[j + 1] *= fact; }
    d.0
}
impl Serie for Polynomial {
    fn serie(&self) -> &FunctionSeries { self }
    fn v_evaluate(&self, x: f64) -> f64 {
        let (c, x) = (S1(&self.coefficients), l(x));
        let mut p = l(c[self.numberOfCoefficients]);
        for i in (1..self.numberOfCoefficients).rev() { p = p * x + l(c[i]) }
        p.into()
    }
    fn v_evaluate_z(&self, z: dcomplex) -> dcomplex {
        let (c, x, y) = (S1(&self.coefficients), l(z.re), l(z.im));
        let (mut pr, mut pi) = (l(c[self.numberOfCoefficients]), l(0.0));
        for i in (1..self.numberOfCoefficients).rev() {
            let prtmp = pr;
            pr = pr * x - pi * y + l(c[i]);
            pi = prtmp * y + pi * x;
        }
        dcomplex(pr.into(), pi.into())
    }
    fn v_evaluateTerms(&self, x: f64) -> VEC {
        let mut t = vec![1.0; self.numberOfCoefficients as usize];
        for i in 1..t.len() { t[i] = t[i - 1] * x }
        t
    }
    /// Con grado menor que 2 Praat no escribe los resultados (quedan sin inicializar); aquí, indefinidos.
    fn v_getExtrema(&self, x1: f64, x2: f64) -> R<Extremos> {
        let degree = self.numberOfCoefficients - 1;
        let (mut xmn, mut ymn, mut xmx, mut ymx) = (x1, self.v_evaluate(x1), x2, self.v_evaluate(x2));
        if ymn > ymx { std::mem::swap(&mut ymn, &mut ymx); std::mem::swap(&mut xmn, &mut xmx); }
        if degree < 2 { return Ok((undefined, undefined, undefined, undefined)) }
        let Ok(r) = Polynomial_to_Roots(&Polynomial_getDerivative(self)) else { return Ok(extremos_en_rejilla(self, x1, x2)) };
        for i in 0..(degree - 1) as usize {
            let x = r.roots[i].0;
            if x > x1 && x < x2 {
                let y = self.v_evaluate(x);
                if y > ymx { ymx = y; xmx = x; } else if y < ymn { ymn = y; xmn = x; }
            }
        }
        Ok((xmn, ymn, xmx, ymx))
    }
}
pub fn Polynomial_create(xmin: f64, xmax: f64, degree: integer) -> Polynomial {
    let mut me = Polynomial::default();
    FunctionSeries_init(&mut me, xmin, xmax, degree + 1);
    me
}
pub fn Polynomial_createWithCoefficients(xmin: f64, xmax: f64, coefficients: &[f64]) -> Polynomial {
    let mut me = Polynomial::default();
    FunctionSeries_initWithCoefficients(&mut me, xmin, xmax, coefficients, false);
    me
}
pub fn Polynomial_scaleCoefficients_monic(me: &mut Polynomial) {
    let cn = me.coefficients[me.numberOfCoefficients as usize - 1];
    if cn == 1.0 || me.numberOfCoefficients <= 1 { return }
    me.coefficients.iter_mut().for_each(|c| *c /= cn);
    *me.coefficients.last_mut().unwrap() = 1.0;
}
/// Bucle común a las conversiones por recurrencia; `abc` da a, b, c para cada grado.
pub(super) fn por_recurrencia(me: &FunctionSeries, thee: &mut Polynomial, mut pnm1: VEC, abc: impl Fn(f64) -> (f64, f64, f64)) {
    let k = me.numberOfCoefficients as usize;
    let (mut pn, mut pnm2) = (vec![0.0; k], vec![0.0; k]);
    pnm2[0] = 1.0;
    for n in 2..k {
        let (a, b, c) = abc(n as f64);
        NUMpolynomial_recurrence(&mut pn[..n + 1], a, b, c, &pnm1, &pnm2);
        let cn = me.coefficients[n];
        if cn != 0.0 { for j in 0..=n { thee.coefficients[j] = fma(cn, pn[j], thee.coefficients[j]) } }
        let pn_old = std::mem::take(&mut pn);
        pn = std::mem::replace(&mut pnm2, std::mem::replace(&mut pnm1, pn_old));
    }
}
pub fn Polynomial_scaleX(me: &Polynomial, xmin: f64, xmax: f64) -> Polynomial {
    let mut thee = Polynomial_create(xmin, xmax, me.numberOfCoefficients - 1);
    let c = &me.coefficients;
    thee.coefficients[0] = c[0];
    if me.numberOfCoefficients == 1 { return thee }
    let a = (me.xmin - me.xmax) / (xmin - xmax);
    let b = fma(-a, xmin, me.xmin);
    thee.coefficients[1] = c[1] * a;
    thee.coefficients[0] = fma(c[1], b, thee.coefficients[0]);
    if me.numberOfCoefficients == 2 { return thee }
    let mut pnm1 = vec![0.0; c.len()];
    pnm1[1] = a;
    pnm1[0] = b;
    por_recurrencia(me, &mut thee, pnm1, |_| (a, b, 0.0));
    thee
}
pub fn Polynomial_evaluate(me: &Polynomial, x: f64) -> f64 { me.v_evaluate(x) }
pub fn Polynomial_evaluate_z(me: &Polynomial, z: dcomplex) -> dcomplex { me.v_evaluate_z(z) }
pub fn Polynomial_getDerivative(me: &Polynomial) -> Polynomial {
    if me.numberOfCoefficients == 1 { return Polynomial_create(me.xmin, me.xmax, 0) }
    let mut thee = Polynomial_create(me.xmin, me.xmax, me.numberOfCoefficients - 2);
    for i in 1..me.coefficients.len() { thee.coefficients[i - 1] = i as f64 * me.coefficients[i] }
    thee
}
pub fn Polynomial_getPrimitive(me: &Polynomial, constant: f64) -> Polynomial {
    let mut thee = Polynomial_create(me.xmin, me.xmax, me.numberOfCoefficients);
    for i in 1..=me.coefficients.len() { thee.coefficients[i] = me.coefficients[i - 1] / i as f64 }
    thee.coefficients[0] = constant;
    thee
}
pub fn Polynomial_initFromRealRoots(me: &mut Polynomial, roots: &[f64]) {
    resize(me, roots.len() as integer + 1);
    let (r, mut c) = (S1(roots), M1(&mut me.coefficients));
    let mut n = 1;
    c[1] = -r[1];
    c[2] = 1.0;
    for iroot in 2..=roots.len() as integer {
        c[n + 2] = c[n + 1];
        for j in (1..=n).rev() { c[j + 1] = fma(-c[j + 1], r[iroot], c[j]) }
        c[1] *= -r[iroot];
        n += 1;
    }
}
pub fn Polynomial_createFromRealRoots(xmin: f64, xmax: f64, roots: &[f64]) -> Polynomial {
    let mut me = Polynomial_create(xmin, xmax, roots.len() as integer);
    Polynomial_initFromRealRoots(&mut me, roots);
    me
}
pub fn Polynomial_initFromProductOfSecondOrderTerms(me: &mut Polynomial, a: &[f64]) {
    resize(me, 2 * a.len() as integer + 1);
    let (a, n, mut c) = (S1(a), a.len() as integer, M1(&mut me.coefficients));
    c[1] = 1.0;
    // Con cero factores el producto vale 1. C++ accede fuera del vector
    // en la rama antisimétrica de un cuadro de una sola frecuencia.
    if n == 0 { return }
    c[3] = 1.0;
    c[2] = a[1];
    let mut ncoef = 3;
    for i in 2..=n {
        c[ncoef + 1] = fma(a[i], c[ncoef], c[ncoef - 1]);
        c[ncoef + 2] = c[ncoef];
        for j in (3..=ncoef).rev() { c[j] += fma(a[i], c[j - 1], c[j - 2]) }
        c[2] += a[i];
        ncoef += 2;
    }
}
pub fn Polynomial_createFromProductOfSecondOrderTerms(xmin: f64, xmax: f64, a: &[f64]) -> Polynomial {
    let mut me = Polynomial_create(xmin, xmax, 2 * a.len() as integer);
    Polynomial_initFromProductOfSecondOrderTerms(&mut me, a);
    me
}
/// Como en Praat: con xmax >= xmin se usa siempre todo el dominio.
pub fn Polynomial_getArea(me: &Polynomial, mut xmin: f64, mut xmax: f64) -> f64 {
    if xmax >= xmin { xmin = me.xmin; xmax = me.xmax; }
    let p = Polynomial_getPrimitive(me, 0.0);
    p.v_evaluate(xmax) - p.v_evaluate(xmin)
}
pub fn Polynomial_multiply_firstOrderFactor(me: &mut Polynomial, factor: f64) {
    let n = me.numberOfCoefficients;
    resize(me, n + 1);
    let mut c = M1(&mut me.coefficients);
    c[n + 1] = c[n];
    for j in (2..=n).rev() { c[j] = fma(-c[j], factor, c[j - 1]) }
    c[1] *= -factor;
}
pub fn Polynomial_multiply_secondOrderFactor(me: &mut Polynomial, factor: f64) {
    let n = me.numberOfCoefficients;
    resize(me, n + 2);
    let mut c = M1(&mut me.coefficients);
    c[n + 2] = c[n];
    if n == 1 {
        c[2] = 0.0;
        c[1] *= -factor;
        return
    }
    c[n + 1] = c[n - 1];
    for j in (3..=n).rev() { c[j] = fma(-factor, c[j], c[j - 2]) }
    c[2] *= -factor;
    c[1] *= -factor;
}
pub fn Polynomials_multiply(me: &Polynomial, thee: &Polynomial) -> R<Polynomial> {
    require(me.xmax > thee.xmin && me.xmin < thee.xmax, || "Domains should overlap.".into()).context(|| "Polynomials not multiplied.".into())?;
    let (xmin, xmax) = (max(thee.xmin, me.xmin), min(thee.xmax, me.xmax));
    let mut him = Polynomial_create(xmin, xmax, me.numberOfCoefficients + thee.numberOfCoefficients - 2);
    for (i, a) in me.coefficients.iter().enumerate() { for (j, b) in thee.coefficients.iter().enumerate() { him.coefficients[i + j] = fma(*a, *b, him.coefficients[i + j]) } }
    Ok(him)
}
/// (cociente, resto)
pub fn Polynomials_divide(me: &Polynomial, thee: &Polynomial) -> (Polynomial, Polynomial) {
    let (nu, nv) = (me.numberOfCoefficients, thee.numberOfCoefficients);
    let (mut q, mut r, v) = (V1::zero(nu), V1(me.coefficients.clone()), S1(&thee.coefficients));
    for k in (1..=nu - nv + 1).rev() {
        q[k] = r[nv + k - 1] / v[nv];
        for j in (k..nv + k).rev() { r[j] = fma(-q[k], v[j - k + 1], r[j]) }
    }
    let mut aq = Polynomial_create(me.xmin, me.xmax, (nu - nv).max(0));
    let n = aq.coefficients.len();
    aq.coefficients.copy_from_slice(&q.0[..n]);
    let mut degree = nv - 2;
    if nu >= nv { degree -= 1 }
    // Con un divisor mucho más largo Praat se sale del vector y se detiene; aquí el resto es el dividendo entero.
    degree = degree.clamp(0, nu - 1);
    while degree > 1 && r[degree] == 0.0 { degree -= 1 }
    let mut ar = Polynomial_create(me.xmin, me.xmax, degree);
    let n = ar.coefficients.len();
    ar.coefficients.copy_from_slice(&r.0[..n]);
    (aq, ar)
}
pub fn Polynomial_findOneSimpleRealRoot_nr(me: &Polynomial, xmin: f64, xmax: f64) -> f64 { NUMnrbis(|x| Polynomial_evaluateWithDerivative(me, x), xmin, xmax) }
pub fn Polynomial_findOneSimpleRealRoot_ridders(me: &Polynomial, xmin: f64, xmax: f64) -> R<f64> { NUMridders(|x| Ok(me.v_evaluate(x)), xmin, xmax) }
/// Devuelve el resto. Como en Praat, no recorta el vector de coeficientes: solo cambia su número.
pub fn Polynomial_divide_firstOrderFactor(me: &mut Polynomial, factor: f64) -> f64 {
    let n = me.numberOfCoefficients;
    let mut c = M1(&mut me.coefficients);
    let mut remainder = undefined;
    if n > 1 {
        remainder = c[n];
        for j in (1..n).rev() {
            let tmp = c[j];
            c[j] = remainder;
            remainder = fma(remainder, factor, tmp);
        }
        me.numberOfCoefficients -= 1;
    } else { c[1] = 0.0 }
    remainder
}
pub fn Polynomial_divide_secondOrderFactor(me: &mut Polynomial, factor: f64) {
    let n = me.numberOfCoefficients;
    let mut c = M1(&mut me.coefficients);
    if n > 2 {
        let (mut cjp2, mut cjp1) = (c[n], c[n - 1]);
        c[n] = 0.0;
        c[n - 1] = 0.0;
        for j in (1..=n - 2).rev() {
            let cj = c[j];
            c[j] = fma(factor, c[j + 2], cjp2);
            cjp2 = cjp1;
            cjp1 = cj;
        }
        me.numberOfCoefficients -= 2;
    } else { c[1] = 0.0; me.numberOfCoefficients = 1; }
}
pub fn Roots_setRoot(me: &mut Roots, index: integer, re: f64, im: f64) -> R<()> {
    require(index >= 1 && index <= me.numberOfRoots, || format!("Index should be in interval [1, {}].", me.numberOfRoots))?;
    me.roots[index as usize - 1] = (re, im);
    Ok(())
}
pub fn Roots_evaluate_z(me: &Roots, z: dcomplex) -> dcomplex { me.roots.iter().fold(dcomplex(1.0, 0.0), |r, x| dcomplex_mul(r, z - dcomplex(x.0, x.1))) }
