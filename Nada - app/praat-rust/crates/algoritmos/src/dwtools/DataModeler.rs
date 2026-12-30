// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/DataModeler.cpp (David Weenink 2014-2025). Sin el dibujo.
//! Los punteros `f_evaluate` y `f_evaluateBasisFunctions` de Praat son aquí el tipo `Funciones`.
use crate::comun::*;
use crate::dwtools::Covariance::Covariance_create;
use crate::tabla::*;
use praat_numeros::largo::Largo;
use praat_numeros::*;
use praat_objetos::clases::{Covariance, DataModeler, DataModelerData, DataModelerParameter, Table};
use praat_objetos::enums::{kDataModelerData, kDataModelerFunction, kDataModelerParameterStatus, kDataModelerWeights};

type P = [DataModelerParameter];
type Tipo = kDataModelerFunction;
type Estado = kDataModelerParameterStatus;
const FIJO: Estado = Estado::FIXED_;
fn L(x: f64) -> Largo { Largo::from(x) }
fn D(x: Largo) -> f64 { x.into() }

/// Qué función se ajusta: la del tipo del objeto o una de las dos especiales que usa exponential_plus_constant_fit.
#[derive(Clone, Copy, PartialEq)]
enum Funciones { DelTipo, Constante, ConExponencial }

pub fn getAutoNaturalNumbersWithinRange(from: &mut integer, to: &mut integer, maximum: integer, text: &str) -> R<()> {
    if *from <= 0 { *from = 1 }
    if *to == 0 { *to = maximum }
    if *to < *from { *from = 1; *to = maximum }
    *to = (*to).min(maximum);
    require(*from <= maximum, || format!("The start index of the {text} range should not be larger than {maximum}."))
}
fn scaleX(me: &DataModeler, x: f64) -> f64 {
    match me.r#type { Tipo::POLYNOME => x, Tipo::LEGENDRE => (2.0 * x - me.xmin - me.xmax) / (me.xmax - me.xmin), _ => x - 0.5 * (me.xmin + me.xmax) }
}
fn evalua(me: &DataModeler, f: Funciones, x: f64, p: &P) -> f64 {
    match f {
        Funciones::Constante => return p[0].value,
        Funciones::ConExponencial => return fma(p[1].value, exp(p[2].value * (x - 0.5 * (me.xmin + me.xmax))), p[0].value),
        Funciones::DelTipo => (),
    }
    match me.r#type {
        Tipo::POLYNOME => {
            let xs = L(scaleX(me, x));
            let (mut xpi, mut result) = (L(1.0), L(p[0].value));
            for p in &p[1..] { xpi = xpi * xs; result = result + L(p.value) * xpi; }
            D(result)
        }
        Tipo::LEGENDRE => {
            let xs = L(scaleX(me, x));
            let mut result = L(p[0].value);
            if p.len() > 1 {
                let twox = L(2.0) * xs;
                let (mut ptim1, mut ptim2, mut f2, mut d) = (xs, L(1.0), xs, L(1.0));
                result = result + L(p[1].value) * ptim1;
                for p in &p[2..] {
                    let f1 = d;
                    d = d + L(1.0);
                    f2 = f2 + twox;
                    let pti = (f2 * ptim1 - f1 * ptim2) / d;
                    result = result + L(p.value) * pti;
                    ptim2 = ptim1;
                    ptim1 = pti;
                }
            }
            D(result)
        }
        Tipo::SIGMOID => p[0].value / (1.0 + exp(-(x - p[1].value) / p[2].value)),
        Tipo::SIGMOID_PLUS_CONSTANT => D(L(p[0].value) + L(p[1].value / (1.0 + exp(-(x - p[2].value) / p[3].value)))),
        Tipo::EXPONENTIAL => p[0].value * exp(p[1].value * scaleX(me, x)),
        Tipo::EXPONENTIAL_PLUS_CONSTANT => fma(p[1].value, exp(p[2].value * scaleX(me, x)), p[0].value),
        _ => undefined,
    }
}
pub fn f_evaluate(me: &DataModeler, x: f64, p: &P) -> f64 { evalua(me, Funciones::DelTipo, x, p) }
pub fn f_evaluateBasisFunctions(me: &DataModeler, x: f64) -> VEC { base(me, Funciones::DelTipo, x) }
fn base(me: &DataModeler, f: Funciones, x: f64) -> VEC {
    let n = me.numberOfParameters as usize;
    match f {
        Funciones::Constante => return vec![1.0; n],
        Funciones::ConExponencial => return vec![1.0, exp(me.parameters[2].value * (x - 0.5 * (me.xmin + me.xmax)))],
        Funciones::DelTipo => (),
    }
    let mut term = vec![undefined; n];
    let xs = L(scaleX(me, x));
    if me.r#type == Tipo::POLYNOME {
        let mut termp = L(1.0);
        term[0] = 1.0;
        for t in &mut term[1..] { termp = termp * xs; *t = D(termp) }
    } else if me.r#type == Tipo::LEGENDRE {
        term[0] = 1.0;
        if n > 1 {
            term[1] = D(xs);
            let (twox, mut f2, mut d) = (L(2.0) * xs, L(term[1]), L(1.0));
            for i in 2..n {
                let f1 = d;
                d = d + L(1.0);
                f2 = f2 + twox;
                term[i] = D((f2 * L(term[i - 1]) - f1 * L(term[i - 2])) / d);
            }
        }
    }
    term
}
fn evaluateDerivative(me: &DataModeler, x: f64) -> VEC {
    let v = |i: usize| me.parameters[i - 1].value;
    let sigmoide = |a: f64, mu: f64, s: f64| {
        let z = (x - mu) / s;
        let expz = exp(-z);
        let denom = 1.0 + expz;
        let sigmoid = a / denom;
        let d = -sigmoid / denom * expz / s;
        [1.0 / denom, d, d * z]
    };
    match me.r#type {
        Tipo::SIGMOID => sigmoide(v(1), v(2), v(3)).to_vec(),
        Tipo::SIGMOID_PLUS_CONSTANT => { let s = sigmoide(v(2), v(3), v(4)); vec![1.0, s[0], s[1], s[2]] }
        Tipo::EXPONENTIAL => { let e = exp(v(2) * scaleX(me, x)); vec![e, v(2) * (v(1) * e)] }
        Tipo::EXPONENTIAL_PLUS_CONSTANT => { let e = exp(v(3) * scaleX(me, x)); vec![1.0, e, v(3) * (v(2) * e)] }
        _ => base(me, Funciones::DelTipo, x),
    }
}
fn DataModeler_solveDesign(me: &DataModeler, design: &MAT, y: &[f64]) -> R<(VEC, SVD)> {
    require(design.nrow == y.len(), || "The design matrix and the estimate should have the same number of rows.".into())?;
    let mut svd = SVD_createFromGeneralMatrix(design)?;
    SVD_zeroSmallSingularValues(&mut svd, if me.tolerance > 0.0 { me.tolerance } else { me.numberOfDataPoints as f64 * NUMfpp_eps });
    let solution = SVD_solve(&svd, y)?;
    Ok((solution, svd))
}
/// Resuelve el sistema hecho con las filas [coeficientes…, estimación].
fn resuelve(me: &DataModeler, filas: &[Vec<f64>], nadie: &str) -> R<VEC> {
    require(!filas.is_empty(), || nadie.into())?;
    let n = filas[0].len() - 1;
    let mut design = MAT::zero(filas.len(), n);
    for (i, f) in filas.iter().enumerate() { design.row_mut(i + 1).copy_from_slice(&f[..n]) }
    Ok(DataModeler_solveDesign(me, &design, &filas.iter().map(|f| f[n]).collect::<VEC>())?.0)
}
fn valido(d: &DataModelerData) -> bool { d.status != kDataModelerData::INVALID }
fn fijo(me: &DataModeler, i: usize) -> bool { me.parameters[i - 1].status == FIJO }
fn exponential_fit(me: &mut DataModeler) -> R<()> {
    if fijo(me, 1) && fijo(me, 2) { return Ok(()) }
    let weights = DataModeler_getDataPointsWeights(me, me.weighData, true)?;
    let (ymin, ymax) = DataModeler_getExtremaY(me);
    require(ymin * ymax >= 0.0, || "All function values should have the same sign.".into())?;
    let sign = if ymin < 0.0 { -1.0 } else { 1.0 };
    let xtr = 0.5 * (me.xmin + me.xmax);
    let (p1, p2) = (me.parameters[0].value, me.parameters[1].value);
    let puntos = || me.data.iter().zip(&weights).filter(|(d, _)| valido(d));
    if fijo(me, 1) {
        let f: Vec<_> = puntos().map(|(d, w)| vec![(d.x - xtr) * w * d.y, (log(d.y) - log(p1)) * w * d.y]).collect();
        me.parameters[1].value = resuelve(me, &f, "Invalid data for model: log(y)-log(a) = b * x.")?[0];
    } else if fijo(me, 2) {
        let f: Vec<_> = puntos().map(|(d, w)| vec![exp(p2 * (d.x - xtr)) * w, d.y * w]).collect();
        me.parameters[0].value = resuelve(me, &f, "Invalid data for model: y(x) = a * f(x).")?[0];
    } else {
        let f: Vec<_> = puntos().map(|(d, w)| { let s = fabs(d.y) * w; vec![s, (d.x - xtr) * s, log(sign * d.y) * s] }).collect();
        let s = resuelve(me, &f, "Invalid data for model: log(y(x)) = a + b * x")?;
        me.parameters[0].value = sign * exp(s[0]);
        me.parameters[1].value = s[1];
    }
    DataModeler_setParameterCovariances(me)
}
/// Ajusta y = a [+ b exp (c x)] con c dado y devuelve los parámetros.
fn ajusta_lineal(me: &DataModeler, n: integer, resta: bool, c: f64) -> R<VEC> {
    let mut thee = DataModeler_create(me.xmin, me.xmax, me.numberOfDataPoints, n, Tipo::LINEAR)?;
    thee.data = me.data.clone();
    if resta { for d in &mut thee.data { if valido(d) { d.y -= f_evaluate(me, d.x, &me.parameters) } } }
    let f = if n == 1 { Funciones::Constante } else {
        thee.parameters.push(DataModelerParameter { value: c, status: Estado::FIXED_EXTRA });
        Funciones::ConExponencial
    };
    series_fit(&mut thee, f).context(|| "DataModeler no fit.".into())?;
    Ok(thee.parameters.iter().map(|p| p.value).collect())
}
fn exponential_plus_constant_fit(me: &mut DataModeler) -> R<()> {
    if fijo(me, 1) && fijo(me, 2) && fijo(me, 3) { return Ok(()) }
    if fijo(me, 1) {
        let mut thee = DataModeler_create(me.xmin, me.xmax, me.numberOfDataPoints, me.numberOfParameters - 1, Tipo::EXPONENTIAL)?;
        thee.data = me.data.clone();
        for d in &mut thee.data { if valido(d) { d.y -= me.parameters[0].value } }
        DataModeler_fit(&mut thee)?;
        me.parameters[1].value = thee.parameters[0].value;
        me.parameters[2].value = thee.parameters[1].value;
    } else {
        let mut c = me.parameters[2].value;
        if !fijo(me, 3) {
            let weights = DataModeler_getDataPointsWeights(me, me.weighData, true)?;
            let mut f = vec![];
            if let Some(primero) = me.data.iter().find(|d| valido(d)) {
                let (x1, y1) = (L(primero.x), L(primero.y));
                let (mut xkm1, mut ykm1, mut sk) = (x1, y1, L(0.0));
                for (d, w) in me.data.iter().zip(&weights).filter(|(d, _)| valido(d)) {
                    let (xk, yk, wk) = (L(d.x), L(d.y), L(*w));
                    sk = sk + L(0.5) * (yk + ykm1) * (xk - xkm1);
                    f.push(vec![D((xk - x1) * wk), D(sk * wk), D((yk - y1) * wk)]);
                    xkm1 = xk;
                    ykm1 = yk;
                }
            }
            c = resuelve(me, &f, "Not enough valid data points to fit y=a+b*exp(c*x).")?[1];
            me.parameters[2].value = c;
        }
        if fijo(me, 2) {
            me.parameters[0].value = 0.0;
            me.parameters[0].value = ajusta_lineal(me, 1, true, 0.0)?[0];
        } else {
            let p = ajusta_lineal(me, 2, false, c)?;
            me.parameters[0].value = p[0];
            me.parameters[1].value = p[1];
        }
    }
    DataModeler_setParameterCovariances(me)
}
/// (lambda, sigma)
fn modelLinearTrendWithSigmoid(me: &DataModeler) -> R<(f64, f64)> {
    let mut thee = DataModeler_createFromDataModeler(me, 2, Tipo::POLYNOME)?;
    DataModeler_fit(&mut thee)?;
    let lambda = 2.0 * thee.parameters[0].value;
    let deltaY = DataModeler_getModelValueAtX(&thee, thee.xmax) - DataModeler_getModelValueAtX(&thee, thee.xmin);
    let deltaX = me.xmax - me.xmin;
    Ok((lambda, 0.5 * deltaX / log((lambda + deltaY) / (lambda - deltaY))))
}
fn sigmoid_fit(me: &mut DataModeler) -> R<()> {
    let weights = DataModeler_getDataPointsWeights(me, me.weighData, true)?;
    let (mut lambda, mut mu, mut sigma) = (me.parameters[0].value, me.parameters[1].value, me.parameters[2].value);
    let (f1, f2, f3) = (fijo(me, 1), fijo(me, 2), fijo(me, 3));
    let tercero = |s: f64| require(s != 0.0, || "The third parameter should not be zero.".into());
    // Recorre los puntos válidos con la integral de y: (xk, yk, sk, peso).
    let recorre = |dx: Largo, divisor: Option<f64>, fila: &dyn Fn(Largo, Largo, Largo, f64) -> Vec<f64>| -> Vec<Vec<f64>> {
        let (mut sk, mut xkm1, mut ykm1) = (L(0.0), L(0.0), L(0.0));
        me.data.iter().zip(&weights).filter(|(d, _)| valido(d)).map(|(d, w)| {
            let (xk, yk) = (L(d.x) - dx, L(divisor.map_or(d.y, |l| d.y / l)));
            sk = sk + L(0.5) * (yk + ykm1) * (xk - xkm1);
            xkm1 = xk;
            ykm1 = yk;
            fila(xk, yk, sk, *w)
        }).collect()
    };
    let x1d = me.data[0].x;
    let (x1, cero) = (L(x1d), L(0.0));
    let deducido = |lnarg: f64, sigma: f64| if lnarg > 0.0 { fma(sigma, log(lnarg), x1d) } else { undefined };
    const NADIE: &str = "No valid data points.";
    if f1 {
        require(lambda != 0.0, || "The first parameter should not be zero.".into())?;
        if f2 {
            if f3 { return Ok(()) }
            let f = recorre(cero, Some(lambda), &|xk, yk, sk, w| { let y = D(yk); vec![(D((xk - L(mu) - x1) * yk) - D(yk * sk)) * w, y * w, y * log(y) * w] });
            sigma = 1.0 / resuelve(me, &f, NADIE)?[0];
        } else if f3 {
            tercero(sigma)?;
            let f = recorre(cero, Some(lambda), &|xk, yk, sk, w| { let y = D(yk); vec![y * w, (fma(y, log(y), D(yk * sk) / sigma) - D((xk - x1) * yk) / sigma) * w] });
            let s = resuelve(me, &f, NADIE)?;
            mu = deducido(exp(-s[0]) - 1.0, sigma);
        } else {
            let f = recorre(cero, Some(lambda), &|xk, yk, sk, w| { let y = D(yk); vec![(D((xk - x1) * yk) - D(yk * sk)) * w, y * w, y * log(y) * w] });
            let s = resuelve(me, &f, NADIE)?;
            sigma = 1.0 / s[0];
            mu = deducido(exp(-s[1]) - 1.0, sigma);
        }
    } else if f2 && f3 {
        tercero(sigma)?;
        let f: Vec<_> = me.data.iter().zip(&weights).filter(|(d, _)| valido(d)).map(|(d, w)| vec![1.0 / (1.0 + exp(-(d.x - mu) / sigma)) * w, d.y * w]).collect();
        lambda = resuelve(me, &f, NADIE)?[0];
    } else if f3 {
        tercero(sigma)?;
        let f = recorre(x1, None, &|xk, yk, sk, w| { let y = D(yk); vec![D(yk * sk) * w, y * w, fma(y, log(y), -(D(xk * yk) / sigma)) * w] });
        let s = resuelve(me, &f, NADIE)?;
        lambda = -1.0 / (s[0] * sigma);
        mu = deducido(fma(lambda, exp(-s[1]), -1.0), sigma);
    } else {
        let f = recorre(cero, None, &|xk, yk, sk, w| { let y = D(yk); vec![D(yk * sk) * w, D((xk - x1) * yk) * w, y * w, y * log(y) * w] });
        let s = resuelve(me, &f, NADIE)?;
        sigma = 1.0 / s[1];
        lambda = -s[1] / s[0];
        if !f2 {
            me.parameters[0].value = lambda;
            let lnarg = fma(lambda, exp(-s[2]), -1.0);
            if lnarg > 0.0 { mu = fma(sigma, log(lnarg), x1d) } else {
                (lambda, sigma) = modelLinearTrendWithSigmoid(me)?;
                mu = 0.5 * (me.xmin + me.xmax);
            }
        }
    }
    for (p, v) in me.parameters.iter_mut().zip([lambda, mu, sigma]) { p.value = v }
    DataModeler_setParameterCovariances(me)
}
fn sigmoid_plus_constant_fit(me: &mut DataModeler) -> R<()> {
    let v: Vec<f64> = me.parameters.iter().map(|p| p.value).collect();
    let (mut gamma, mut lambda, mut mu, mut sigma) = (v[0], v[1], v[2], v[3]);
    let (f2, f3, f4) = (fijo(me, 2), fijo(me, 3), fijo(me, 4));
    const NADIE: &str = "No valid data points.";
    if fijo(me, 1) {
        let mut thee = DataModeler_createFromDataModeler(me, 3, Tipo::SIGMOID)?;
        thee.parameters = me.parameters[1..].to_vec();
        for d in &mut thee.data { d.y -= gamma }
        DataModeler_fit(&mut thee)?;
        (lambda, mu, sigma) = (thee.parameters[0].value, thee.parameters[1].value, thee.parameters[2].value);
    } else {
        let weights = DataModeler_getDataPointsWeights(me, me.weighData, true)?;
        let puntos = || me.data.iter().zip(&weights).filter(|(d, _)| valido(d));
        if f3 && f4 {
            if f2 {
                let f: Vec<_> = puntos().map(|(d, w)| vec![1.0 * w, (d.y - lambda / (1.0 + exp(-(d.x - mu) / sigma))) * w]).collect();
                gamma = resuelve(me, &f, NADIE)?[0];
            } else {
                let f: Vec<_> = puntos().map(|(d, w)| vec![1.0 * w, 1.0 / (1.0 + exp(-(d.x - mu) / sigma)) * w, d.y * w]).collect();
                let s = resuelve(me, &f, NADIE)?;
                (gamma, lambda) = (s[0], s[1]);
            }
        } else {
            let x1 = L(me.data[0].x);
            let (mut s1k, mut s2k, mut xkm1, mut ykm1) = (L(0.0), L(0.0), x1, L(0.0));
            let mut f = vec![];
            for (d, w) in puntos() {
                let (xk, yk) = (L(d.x), L(d.y));
                s1k = s1k + L(0.5) * (yk + ykm1) * (xk - xkm1);
                s2k = s2k + L(0.5) * (yk * yk + ykm1 * ykm1) * (xk - xkm1);
                f.push(vec![D(s2k) * w, D(s1k) * w, D(xk - x1) * w, 1.0 * w, d.y * w]);
                xkm1 = xk;
                ykm1 = yk;
            }
            let s = resuelve(me, &f, NADIE)?;
            let (a, b, c, d) = (s[0], s[1], s[2], s[3]);
            let x1 = D(x1);
            let setMu = |lambda: f64, gamma: f64, sigma: f64| { let l = lambda / (d - gamma) - 1.0; if l > 0.0 { fma(sigma, log(l), x1) } else { undefined } };
            if f2 {
                sigma = -1.0 / (a * lambda);
                gamma = 0.5 * lambda * fma(sigma, b, -1.0);
                if !f3 { mu = setMu(lambda, gamma, sigma) }
            }
            // En Praat falta aquí un «else»: con el segundo parámetro fijo también pasa por la rama general.
            if f4 {
                lambda = -1.0 / (a * sigma);
                gamma = 0.5 * lambda * fma(sigma, b, -1.0);
                mu = setMu(lambda, gamma, sigma);
            } else {
                let dissq = fma(b, b, -(4.0 * a * c));
                require(dissq > 0.0, || "Discriminant is less than or equal to zero. Bad fit.".into())?;
                let dis = sqrt(dissq);
                let mut modelFitIsBad = false;
                lambda = dis / a;
                gamma = (-b - dis) / (2.0 * a);
                sigma = -1.0 / dis;
                if !f3 {
                    mu = setMu(lambda, gamma, sigma);
                    if isundef(mu) {
                        lambda = -dis / a;
                        gamma = (-b + dis) / (2.0 * a);
                        sigma = 1.0 / dis;
                        mu = setMu(lambda, gamma, sigma);
                        if isundef(mu) { modelFitIsBad = true }
                    }
                    for (p, v) in me.parameters.iter_mut().zip([gamma, lambda, mu, sigma]) { p.value = v }
                    if DataModeler_getCoefficientOfDetermination(me)?.0 < 0.0 { modelFitIsBad = true }
                }
                if modelFitIsBad {
                    (lambda, sigma) = modelLinearTrendWithSigmoid(me)?;
                    gamma = 0.0;
                    mu = 0.5 * (me.xmin + me.xmax);
                    me.parameters[2].value = mu;
                }
            }
        }
    }
    for (p, v) in me.parameters.iter_mut().zip([gamma, lambda, mu, sigma]) { p.value = v }
    DataModeler_setParameterCovariances(me)
}
fn series_fit(me: &mut DataModeler, f: Funciones) -> R<()> {
    (|| {
        let libres = DataModeler_getNumberOfFreeParameters(me);
        let validos = DataModeler_getNumberOfValidDataPoints(me);
        if libres == 0 || validos < libres { return Ok(()) }
        let mut fixedParameters = me.parameters.clone();
        for p in &mut fixedParameters { if p.status != FIJO { p.value = 0.0 } }
        let weights = DataModeler_getDataPointsWeights(me, me.weighData, true)?;
        let n = me.numberOfParameters as usize;
        let mut design = MAT::zero(validos as usize, libres as usize);
        let mut yEstimate = vec![];
        for (d, w) in me.data.iter().zip(&weights).filter(|(d, _)| valido(d)) {
            let yFixed = evalua(me, f, d.x, &fixedParameters);
            let term = base(me, f, d.x);
            yEstimate.push((d.y - yFixed) * w);
            let k = yEstimate.len();
            for (c, (t, _)) in term.iter().zip(&me.parameters[..n]).filter(|(_, p)| p.status == Estado::FREE).enumerate() { design[(k, c + 1)] = t * w }
        }
        let (solution, svd) = DataModeler_solveDesign(me, &design, &yEstimate)?;
        let covar = SVD_getSquared(&svd, true);
        let cuales: Vec<usize> = (0..n).filter(|i| me.parameters[*i].status != FIJO).collect();
        for (i, s) in cuales.iter().zip(&solution) { me.parameters[*i].value = *s }
        let valores: VEC = me.parameters[..n].iter().map(|p| p.value).collect();
        let mut datos = MAT::zero(n, n);
        for (i, r) in cuales.iter().enumerate() { for (j, c) in cuales.iter().enumerate() { datos[(r + 1, c + 1)] = covar[(i + 1, j + 1)] } }
        pon_covarianza(me, datos, valores, f)
    })().context(|| "DataModeler no fit.".into())
}
fn pon_covarianza(me: &mut DataModeler, mut datos: MAT, valores: VEC, f: Funciones) -> R<()> {
    if me.weighData == kDataModelerWeights::EQUAL_WEIGHTS && isundef(me.data[0].sigmaY) {
        let s = residuo(me, f);
        let v = s * s;
        for x in &mut datos.cells { *x *= v }
    }
    let validos = DataModeler_getNumberOfValidDataPoints(me) as f64;
    let Some(cov) = &mut me.parameterCovariances else { return throw("DataModeler without covariances.") };
    cov.centroid = valores;
    cov.numberOfObservations = validos;
    cov.data = datos;
    Ok(())
}
pub fn DataModeler_getModelValueAtX(me: &DataModeler, x: f64) -> f64 { if x >= me.xmin && x <= me.xmax { f_evaluate(me, x, &me.parameters) } else { undefined } }
fn punto(me: &DataModeler, index: integer) -> Option<&DataModelerData> { if index > 0 { me.data[..me.numberOfDataPoints as usize].get(index as usize - 1) } else { None } }
pub fn DataModeler_getModelValueAtIndex(me: &DataModeler, index: integer) -> f64 { punto(me, index).map_or(undefined, |d| f_evaluate(me, d.x, &me.parameters)) }
/// (ymin, ymax) de los puntos válidos.
pub fn DataModeler_getExtremaY(me: &DataModeler) -> (f64, f64) {
    let (mut a, mut z) = (f64::INFINITY, f64::NEG_INFINITY);
    for d in me.data.iter().filter(|d| valido(d)) { if d.y < a { a = d.y } if d.y > z { z = d.y } }
    (a, z)
}
pub fn DataModeler_getDataPointYValue(me: &DataModeler, index: integer) -> f64 { punto(me, index).filter(|d| valido(d)).map_or(undefined, |d| d.y) }
pub fn DataModeler_getDataPointXValue(me: &DataModeler, index: integer) -> f64 { punto(me, index).filter(|d| valido(d)).map_or(undefined, |d| d.x) }
pub fn DataModeler_getDataPointYSigma(me: &DataModeler, index: integer) -> f64 { punto(me, index).map_or(undefined, |d| d.sigmaY) }
pub fn DataModeler_getDataPointStatus(me: &DataModeler, index: integer) -> kDataModelerData { punto(me, index).map_or(kDataModelerData::INVALID, |d| d.status) }
fn cambia(me: &mut DataModeler, index: integer, f: impl FnOnce(&mut DataModelerData)) { if index > 0 && index <= me.numberOfDataPoints { f(&mut me.data[index as usize - 1]) } }
pub fn DataModeler_setDataPointYValue(me: &mut DataModeler, index: integer, value: f64) { cambia(me, index, |d| d.y = value) }
pub fn DataModeler_setDataPointXValue(me: &mut DataModeler, index: integer, value: f64) { cambia(me, index, |d| d.x = value) }
pub fn DataModeler_setDataPointValues(me: &mut DataModeler, index: integer, x: f64, y: f64) { cambia(me, index, |d| { d.x = x; d.y = y }) }
pub fn DataModeler_setDataPointYSigma(me: &mut DataModeler, index: integer, sigma: f64) { cambia(me, index, |d| d.sigmaY = sigma) }
pub fn DataModeler_setDataPointStatus(me: &mut DataModeler, index: integer, status: kDataModelerData) -> R<()> {
    if status == kDataModelerData::VALID && punto(me, index).is_some_and(|d| isundef(d.y)) { return throw("Your data value is undefined. First set the value and then its status.") }
    cambia(me, index, |d| d.status = status);
    Ok(())
}
pub fn DataModeler_setDataPointValueAndStatus(me: &mut DataModeler, index: integer, value: f64, dataStatus: kDataModelerData) { cambia(me, index, |d| { d.y = value; d.status = dataStatus }) }
pub fn DataModeler_setParameterName(me: &mut DataModeler, number: integer, name: &str) -> R<()> {
    require(number > 0 && number <= me.numberOfParameters, || format!("The parameter number should be a number between 1 and {}.", me.numberOfParameters))?;
    me.parameterNames[number as usize - 1] = Some(name.into());
    Ok(())
}
pub fn DataModeler_getParameterName(me: &DataModeler, index: integer) -> R<Option<&str>> {
    require(index > 0 && index <= me.numberOfParameters, || format!("The parameter number should be a number from 1 to {}.", me.numberOfParameters))?;
    Ok(me.parameterNames[index as usize - 1].as_deref())
}
pub fn DataModeler_setParameterValue(me: &mut DataModeler, index: integer, value: f64, status: Estado) {
    if index > 0 && index <= me.numberOfParameters { me.parameters[index as usize - 1] = DataModelerParameter { value, status } }
}
pub fn DataModeler_setParameterValueFixed(me: &mut DataModeler, index: integer, value: f64) -> R<()> {
    require(me.r#type == Tipo::POLYNOME || me.r#type == Tipo::LEGENDRE, || "This would change the model type, which is not possible yet.".into())?;
    DataModeler_setParameterValue(me, index, value, FIJO);
    Ok(())
}
fn parametro(me: &DataModeler, index: integer) -> Option<&DataModelerParameter> { if index > 0 && index <= me.numberOfParameters { me.parameters.get(index as usize - 1) } else { None } }
pub fn DataModeler_getParameterValue(me: &DataModeler, index: integer) -> f64 { parametro(me, index).map_or(undefined, |p| p.value) }
pub fn DataModeler_listParameterValues(me: &DataModeler) -> VEC { me.parameters[..me.numberOfParameters as usize].iter().map(|p| p.value).collect() }
pub fn DataModeler_getParameterStatus(me: &DataModeler, index: integer) -> Estado { parametro(me, index).map_or(Estado::UNDEFINED, |p| p.status) }
fn varianza(me: &DataModeler, i: integer) -> f64 { me.parameterCovariances.as_ref().map_or(undefined, |c| c.data[(i as usize, i as usize)]) }
pub fn DataModeler_getParameterStandardDeviation(me: &DataModeler, index: integer) -> f64 { if parametro(me, index).is_some() { sqrt(varianza(me, index)) } else { undefined } }
/// (varianza, número de parámetros libres)
pub fn DataModeler_getVarianceOfParameters(me: &DataModeler, mut fromIndex: integer, mut toIndex: integer) -> R<(f64, integer)> {
    getAutoNaturalNumbersWithinRange(&mut fromIndex, &mut toIndex, me.numberOfParameters, "parameter")?;
    let (mut variance, mut n) = (0.0, 0);
    for i in fromIndex..=toIndex { if !fijo(me, i as usize) { variance += varianza(me, i); n += 1 } }
    Ok((variance, n))
}
pub fn DataModeler_setParametersFree(me: &mut DataModeler, mut fromIndex: integer, mut toIndex: integer) -> R<()> {
    getAutoNaturalNumbersWithinRange(&mut fromIndex, &mut toIndex, me.numberOfParameters, "parameter")?;
    for i in fromIndex..=toIndex { me.parameters[i as usize - 1].status = Estado::FREE }
    Ok(())
}
pub fn DataModeler_setParameterValuesToZero(me: &mut DataModeler, numberOfSigmas: f64) -> R<()> {
    for i in (1..=me.numberOfParameters).rev() {
        if fijo(me, i as usize) { continue }
        let value = me.parameters[i as usize - 1].value;
        let sigmas = numberOfSigmas * DataModeler_getParameterStandardDeviation(me, i);
        if (value - sigmas) * (value + sigmas) < 0.0 { DataModeler_setParameterValueFixed(me, i, 0.0)? }
    }
    Ok(())
}
pub fn DataModeler_getNumberOfFreeParameters(me: &DataModeler) -> integer { me.parameters[..me.numberOfParameters as usize].iter().filter(|p| p.status == Estado::FREE).count() as integer }
pub fn DataModeler_getNumberOfFixedParameters(me: &DataModeler) -> integer { me.numberOfParameters - DataModeler_getNumberOfFreeParameters(me) }
pub fn DataModeler_getNumberOfValidDataPoints(me: &DataModeler) -> integer { me.data.iter().filter(|d| valido(d)).count() as integer }
pub fn DataModeler_getNumberOfInvalidDataPoints(me: &DataModeler) -> integer { me.numberOfDataPoints - DataModeler_getNumberOfValidDataPoints(me) }
pub fn DataModeler_setTolerance(me: &mut DataModeler, tolerance: f64) { me.tolerance = if tolerance > 0.0 { tolerance } else { me.numberOfDataPoints as f64 * NUMfpp_eps } }
pub fn DataModeler_getDegreesOfFreedom(me: &DataModeler) -> f64 { (DataModeler_getNumberOfValidDataPoints(me) - DataModeler_getNumberOfFreeParameters(me)) as f64 }
pub fn DataModeler_getDataPointsWeights(me: &DataModeler, weighData: kDataModelerWeights, beforeFit: bool) -> R<VEC> {
    use kDataModelerWeights as W;
    let n = me.data.iter().filter(|d| d.status == kDataModelerData::VALID && isdefined(d.sigmaY)).count() as integer;
    require(n == 0 || n == DataModeler_getNumberOfValidDataPoints(me), || "Error: some of the sigmas of the valid data points are undefined.".into())?;
    if weighData == W::EQUAL_WEIGHTS {
        let mut peso = 1.0;
        if !beforeFit { let s = DataModeler_getResidualStandardDeviation(me); if s > 0.0 { peso = 1.0 / s } }
        return Ok(vec![peso; me.data.len()])
    }
    Ok(me.data.iter().map(|d| {
        if weighData == W::RELATIVE_ { return if d.status == kDataModelerData::VALID { fabs(d.y) * if isdefined(d.sigmaY) { 1.0 / d.sigmaY } else { 1.0 } } else { 0.0 } }
        if d.status == kDataModelerData::INVALID { return 0.0 }
        if !(d.sigmaY > 0.0) { 1.0 } else if weighData == W::ONE_OVER_SIGMA { 1.0 / d.sigmaY } else if weighData == W::ONE_OVER_SQRTSIGMA { 1.0 / sqrt(d.sigmaY) } else { 1.0 }
    }).collect())
}
pub fn DataModeler_getZScores(me: &DataModeler) -> R<VEC> {
    let weights = DataModeler_getDataPointsWeights(me, me.weighData, false).context(|| "No z-scores calculated.".into())?;
    Ok(me.data.iter().zip(&weights).map(|(d, w)| if valido(d) { (d.y - f_evaluate(me, d.x, &me.parameters)) * w } else { undefined }).collect())
}
pub fn DataModeler_getChisqScoresFromZScores(zscores: &[f64], substituteAverage: bool) -> VEC {
    let mut chisq: VEC = zscores.iter().map(|z| z * z).collect();
    let (mut n, mut sum) = (0, 0.0);
    for c in chisq.iter().filter(|c| isdefined(**c)) { sum += c; n += 1 }
    if substituteAverage && n > 0 { for c in &mut chisq { if isundef(*c) { *c = sum / n as f64 } } }
    chisq
}
/// (chi cuadrado, probabilidad, grados de libertad)
pub fn DataModeler_getChiSquaredQ(me: &DataModeler) -> R<(f64, f64, f64)> {
    let mut chisq = 0.0;
    for z in DataModeler_getZScores(me)? { if isdefined(z) { chisq = fma(z, z, chisq) } }
    let ndf = DataModeler_getDegreesOfFreedom(me);
    Ok((chisq, NUMchiSquareQ(chisq, ndf), ndf))
}
pub fn DataModeler_getWeightedMean(me: &DataModeler) -> R<f64> {
    let (mut ysum, mut wsum) = (0.0, 0.0);
    let weights = DataModeler_getDataPointsWeights(me, me.weighData, true)?;
    for (d, w) in me.data.iter().zip(&weights).filter(|(d, _)| valido(d)) { ysum = fma(d.y, *w, ysum); wsum += w; }
    Ok(ysum / wsum)
}
/// (R², suma de cuadrados de la regresión, suma total)
pub fn DataModeler_getCoefficientOfDetermination(me: &DataModeler) -> R<(f64, f64, f64)> {
    let ymean = DataModeler_getWeightedMean(me)?;
    let weights = DataModeler_getDataPointsWeights(me, me.weighData, false)?;
    let (mut sstot, mut ssreg) = (L(0.0), L(0.0));
    for (d, w) in me.data.iter().zip(&weights).filter(|(d, _)| valido(d)) {
        let diff = (d.y - ymean) * w;
        sstot = sstot + L(diff * diff);
        let diff = (f_evaluate(me, d.x, &me.parameters) - d.y) * w;
        ssreg = ssreg + L(diff * diff);
    }
    Ok((if D(sstot) > 0.0 { 1.0 - D(ssreg / sstot) } else { 1.0 }, D(sstot - ssreg), D(sstot)))
}
pub fn DataModeler_to_Table_zscores(me: &DataModeler) -> R<Table> {
    let z = DataModeler_getZScores(me).context(|| "Table not created.".into())?;
    let mut thee = Table_createWithColumnNames(me.numberOfDataPoints, &["x", "z"]);
    for (i, (d, z)) in me.data.iter().zip(&z).enumerate() {
        Table_setNumericValue(&mut thee, i as integer + 1, 1, d.x);
        Table_setNumericValue(&mut thee, i as integer + 1, 2, *z);
    }
    Ok(thee)
}
pub fn DataModeler_create(xmin: f64, xmax: f64, numberOfDataPoints: integer, numberOfParameters: integer, tipo: Tipo) -> R<DataModeler> {
    let n = match tipo { Tipo::EXPONENTIAL => 2, Tipo::EXPONENTIAL_PLUS_CONSTANT | Tipo::SIGMOID => 3, Tipo::SIGMOID_PLUS_CONSTANT => 4, _ => numberOfParameters };
    require(n > 0, || "The number of parameters should be greater than zero.".into()).context(|| "DataModeler not created.".into())?;
    let mut me = DataModeler::default();
    me.xmin = xmin;
    me.xmax = xmax;
    me.r#type = tipo;
    me.numberOfDataPoints = numberOfDataPoints;
    me.data = vec![DataModelerData { x: 0.0, y: 0.0, sigmaY: 0.0, status: kDataModelerData(0) }; numberOfDataPoints as usize];
    me.numberOfParameters = n;
    me.parameters = vec![DataModelerParameter { value: 0.0, status: Estado::FREE }; n as usize];
    me.parameterNames = vec![None; n as usize];
    me.parameterCovariances = Some(Box::new(Covariance_create(n)));
    me.weighData = kDataModelerWeights(0);
    me.tolerance = 1e-32;
    Ok(me)
}
pub fn DataModeler_createSimple(xmin: f64, xmax: f64, numberOfDataPoints: integer, parameterValues: &[f64], gaussianNoiseStd: f64, tipo: Tipo) -> R<DataModeler> {
    (|| {
        require(xmin < xmax, || "The domain should be defined properly.".into())?;
        let mut me = DataModeler_create(xmin, xmax, numberOfDataPoints, parameterValues.len() as integer, tipo)?;
        // Praat no lo comprueba y escribiría fuera del vector.
        require(parameterValues.len() <= me.parameters.len(), || format!("This model has only {} parameters.", me.parameters.len()))?;
        for (p, v) in me.parameters.iter_mut().zip(parameterValues) { p.value = *v }
        for i in 1..=numberOfDataPoints {
            let x = xmin + (i as f64 - 0.5) * (xmax - xmin) / numberOfDataPoints as f64;
            let y = f_evaluate(&me, x, &me.parameters) + NUMrandomGauss(0.0, gaussianNoiseStd);
            let d = &mut me.data[i as usize - 1];
            (d.x, d.y, d.sigmaY) = (x, y, undefined);
        }
        me.weighData = kDataModelerWeights::EQUAL_WEIGHTS;
        Ok(me)
    })().context(|| "No simple DataModeler created.".into())
}
/// Como en Praat, la clase de pesos no se copia.
pub fn DataModeler_createFromDataModeler(thee: &DataModeler, numberOfParameters: integer, tipo: Tipo) -> R<DataModeler> {
    let mut me = DataModeler_create(thee.xmin, thee.xmax, thee.numberOfDataPoints, numberOfParameters, tipo)?;
    me.data = thee.data.clone();
    Ok(me)
}
pub fn DataModeler_fit(me: &mut DataModeler) -> R<()> {
    match me.r#type {
        Tipo::SIGMOID => sigmoid_fit(me),
        Tipo::SIGMOID_PLUS_CONSTANT => sigmoid_plus_constant_fit(me),
        Tipo::EXPONENTIAL => exponential_fit(me),
        Tipo::EXPONENTIAL_PLUS_CONSTANT => exponential_plus_constant_fit(me),
        _ => series_fit(me, Funciones::DelTipo),
    }.context(|| "DataModeler no fit.".into())
}
fn getParameterCovariancesOrHessian(me: &DataModeler, covariance: bool) -> R<MAT> {
    let hasSigmaY = isdefined(me.data[0].sigmaY);
    let mut jmat = MAT::zero(me.data.len(), me.numberOfParameters as usize);
    for (i, d) in me.data.iter().enumerate() {
        let sigma = if hasSigmaY { d.sigmaY } else { 1.0 };
        for (j, v) in evaluateDerivative(me, d.x).iter().enumerate() { jmat[(i + 1, j + 1)] = v / sigma }
    }
    // Con un punto sin valor y columna de sigmas (sigma = 0) salen infinitos, y Praat se queda colgado para siempre.
    require(!hasSigmaY || me.data.iter().all(|d| d.sigmaY != 0.0), || "The data points should not have a sigma of zero.".into())?;
    let mut thee = SVD_createFromGeneralMatrix(&jmat)?;
    SVD_zeroSmallSingularValues(&mut thee, 0.0);
    Ok(SVD_getSquared(&thee, covariance))
}
pub fn DataModeler_setParameterCovariances(me: &mut DataModeler) -> R<()> {
    let covar = getParameterCovariancesOrHessian(me, true).context(|| "DataModeler: Parameter covariances could not be evaluated.".into())?;
    let valores = DataModeler_listParameterValues(me);
    pon_covarianza(me, covar, valores, Funciones::DelTipo)
}
pub fn DataModeler_getHessian(me: &DataModeler) -> R<MAT> { getParameterCovariancesOrHessian(me, false).context(|| "DataModeler: Hessian could not be evaluated.".into()) }
pub fn DataModeler_setDataWeighing(me: &mut DataModeler, weighData: kDataModelerWeights) { me.weighData = weighData }
pub fn DataModeler_to_Covariance_parameters(me: &DataModeler) -> R<Covariance> { match &me.parameterCovariances { Some(c) => Ok(copia(&**c)), None => throw("Covariance not created.") } }
pub fn Table_to_DataModeler(me: &Table, mut xmin: f64, mut xmax: f64, xcolumn: integer, ycolumn: integer, sigmacolumn: integer, numberOfParameters: integer, tipo: Tipo) -> R<DataModeler> {
    (|| {
        for c in [xcolumn, ycolumn] { Table_checkSpecifiedColumnNumberWithinRange(me, c)? }
        let hasSigmaColumn = sigmacolumn > 0;
        if hasSigmaColumn { Table_checkSpecifiedColumnNumberWithinRange(me, sigmacolumn)? }
        let (mut v, mut t): (Vec<(f64, f64, f64)>, _) = (vec![], numerable(me));
        for i in 1..=me.rows.at.len() as integer {
            let x = Table_getNumericValue_a(&mut t, i, xcolumn);
            if isundef(x) { continue }
            require(v.last().is_none_or(|a| x >= a.0), || "Data with x-values should be sorted.".into())?;
            v.push((x, Table_getNumericValue_a(&mut t, i, ycolumn), if hasSigmaColumn { Table_getNumericValue_a(&mut t, i, sigmacolumn) } else { undefined }));
        }
        if xmax <= xmin && !v.is_empty() { xmin = v[0].0; xmax = v[v.len() - 1].0 }
        require(xmin < xmax, || "The range of the x-values is too small.".into())?;
        v.retain(|p| p.0 >= xmin && p.0 <= xmax);
        let mut thee = DataModeler_create(xmin, xmax, v.len() as integer, numberOfParameters, tipo)?;
        for (d, (x, y, s)) in thee.data.iter_mut().zip(v) {
            d.x = x;
            d.status = kDataModelerData::INVALID;
            if isdefined(y) { d.y = y; d.sigmaY = s; d.status = kDataModelerData::VALID; }
        }
        require(DataModeler_getNumberOfValidDataPoints(&thee) >= thee.numberOfParameters, || "The number of parameters should not exceed the number of data points.".into())?;
        thee.weighData = if hasSigmaColumn { kDataModelerWeights::ONE_OVER_SIGMA } else { kDataModelerWeights::EQUAL_WEIGHTS };
        thee.xVariableName = me.columnHeaders[xcolumn as usize - 1].label.clone();
        thee.yVariableName = me.columnHeaders[ycolumn as usize - 1].label.clone();
        DataModeler_fit(&mut thee)?;
        Ok(thee)
    })().context(|| "DataModeler not created from Table.".into())
}
fn suma_residuos(me: &DataModeler, f: Funciones) -> (f64, integer) {
    let (mut n, mut ss) = (0, L(0.0));
    for d in me.data.iter().filter(|d| valido(d)) {
        n += 1;
        let r = d.y - evalua(me, f, d.x, &me.parameters);
        ss = ss + L(r * r);
    }
    (if n > 0 { D(ss) } else { undefined }, n)
}
fn residuo(me: &DataModeler, f: Funciones) -> f64 { let ndof = DataModeler_getDegreesOfFreedom(me); if ndof > 0.0 { sqrt(suma_residuos(me, f).0 / ndof) } else { undefined } }
/// (suma, número de puntos válidos)
pub fn DataModeler_getResidualSumOfSquares(me: &DataModeler) -> (f64, integer) { suma_residuos(me, Funciones::DelTipo) }
pub fn DataModeler_getResidualStandardDeviation(me: &DataModeler) -> f64 { residuo(me, Funciones::DelTipo) }
pub fn DataModeler_getDataStandardDeviation(me: &DataModeler) -> f64 { NUMstdev(&me.data.iter().filter(|d| valido(d)).map(|d| d.y).collect::<VEC>()) }
