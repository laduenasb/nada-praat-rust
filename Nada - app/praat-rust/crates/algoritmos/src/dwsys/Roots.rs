// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/Roots.cpp (David Weenink 1993-2024).
use super::Polynomial::Polynomial_evaluateWithDerivative;
use crate::comun::*;
use praat_numeros::{dcomplex, fabs, hypot, lapack::dhseqr_en, NUMfpp_eps};
use praat_objetos::clases::{Polynomial, Roots};

pub fn Roots_create(numberOfRoots: integer) -> Roots { Roots { numberOfRoots, roots: vec![(0.0, 0.0); numberOfRoots as usize], ..Default::default() } }
pub fn Roots_getNumberOfRoots(me: &Roots) -> integer { me.numberOfRoots }
pub fn Roots_getRoot(me: &Roots, index: integer) -> R<dcomplex> {
    require(index > 0 && index <= me.numberOfRoots, || "Root index out of range.".into())?;
    let r = me.roots[index as usize - 1];
    Ok(dcomplex(r.0, r.1))
}
pub fn Roots_fixIntoUnitCircle(me: &mut Roots) {
    for r in &mut me.roots { if hypot(r.0, r.1) > 1.0 { let z = dcomplex(1.0, 0.0) / dcomplex(r.0, -r.1); *r = (z.re, z.im); } }
}
pub fn Polynomial_to_Roots(me: &Polynomial) -> R<Roots> {
    let r = if me.numberOfCoefficients - 1 <= 0 { throw("Cannot find roots of a constant function.") } else { Polynomial_into_Roots(me) };
    r.context(|| format!("{}: no roots can be calculated.", messageName(me)))
}
/// Praat usa aquí un espacio de trabajo fijo de 11 n; `dhseqr` solo lo nota con más de 75 raíces.
pub fn Polynomial_into_Roots(me: &Polynomial) -> R<Roots> {
    let np1 = me.numberOfCoefficients;
    let n = np1 - 1;
    if n == 0 { return Ok(Roots::default()) }
    let (c, un) = (S1(&me.coefficients), n as usize);
    let mut uh = vec![0.0; un * un];   // por columnas
    for irow in 1..=n {
        uh[(irow - 1) as usize + (un - 1) * un] = -(c[irow] / c[np1]);
        if irow >= 2 { uh[(irow - 1) as usize + (irow - 2) as usize * un] = 1.0 }
    }
    let (mut wr, mut wi) = (vec![0.0; un], vec![0.0; un]);
    let info = dhseqr_en(n, 1, n, &mut uh, n, &mut wr, &mut wi);
    if info > 0 { require(n - info > 0, || "No eigenvalues found.".into())? } else if info < 0 { return throw(format!("NUMlapack_dhseqr_ returns error {info}.")) }
    let mut thee = Roots_create(n - info);
    for (i, r) in thee.roots.iter_mut().enumerate() { *r = (wr[info as usize + i], wi[info as usize + i]) }
    Roots_Polynomial_polish(&mut thee, me);
    Ok(thee)
}
fn Polynomial_evaluateWithDerivative_z(me: &Polynomial, z: dcomplex) -> (dcomplex, dcomplex) {
    let l = |x: f64| Largo::from(x);
    let c = S1(&me.coefficients);
    let (x, y) = (l(z.re), l(z.im));
    let (mut pr, mut pi, mut dpr, mut dpi) = (l(c[me.numberOfCoefficients]), l(0.0), l(0.0), l(0.0));
    for i in (1..me.numberOfCoefficients).rev() {
        let mut tr = dpr;
        dpr = dpr * x - dpi * y + pr;
        dpi = tr * y + dpi * x + pi;
        tr = pr;
        pr = pr * x - pi * y + l(c[i]);
        pi = tr * y + pi * x;
    }
    (dcomplex(pr.into(), pi.into()), dcomplex(dpr.into(), dpi.into()))
}
fn Polynomial_polish_complexroot_nr(me: &Polynomial, mut root: dcomplex, maxit: i32) -> dcomplex {
    let (mut zbest, mut ymin) = (root, 1e308);
    for _ in 1..=maxit {
        let (y, dy) = Polynomial_evaluateWithDerivative_z(me, root);
        let fabsy = hypot(y.re, y.im);
        if fabsy > ymin || fabs(fabsy - ymin) < NUMfpp_eps { return zbest }
        ymin = fabsy;
        zbest = root;
        if hypot(dy.re, dy.im) == 0.0 { return root }
        root = root - y / dy;
    }
    root
}
fn Polynomial_polish_realroot(me: &Polynomial, mut x: f64, maxit: i32) -> f64 {
    let (mut xbest, mut ymin) = (x, 1e308);
    for _ in 1..=maxit {
        let (y, dy) = Polynomial_evaluateWithDerivative(me, x);
        let fabsy = fabs(y);
        if fabsy > ymin || fabs(fabsy - ymin) < NUMfpp_eps { return xbest }
        ymin = fabsy;
        xbest = x;
        if fabs(dy) == 0.0 { return x }
        x -= y / dy;
    }
    x
}
pub fn Roots_Polynomial_polish(me: &mut Roots, thee: &Polynomial) {
    let mut i = 0;
    while i < me.roots.len() {
        let (re, im) = me.roots[i];
        if im != 0.0 {
            let z = Polynomial_polish_complexroot_nr(thee, dcomplex(re, im), 80);
            me.roots[i] = (z.re, z.im);
            if i + 1 < me.roots.len() && im == -me.roots[i + 1].1 && re == me.roots[i + 1].0 { me.roots[i + 1] = (z.re, -z.im); i += 1; }
        } else { me.roots[i].0 = Polynomial_polish_realroot(thee, re, 80) }
        i += 1;
    }
}
/// En Praat tampoco está hecha: siempre da error.
pub fn Roots_to_Polynomial(_me: &Roots, _rootsAreReal: bool) -> R<Polynomial> { throw("Not implemented yet") }
