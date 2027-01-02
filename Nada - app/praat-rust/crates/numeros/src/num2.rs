// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/NUM2.cpp y NUM2.h (David Weenink): matrices, regresiones, splines, ajuste de rectas, geometría, LPC…
//! Las distribuciones están en numspecfunc.rs; las escalas auditivas, en numear.rs; el azar, en numrandom.rs.
//! Los parámetros `out_…` de C++ son aquí valores devueltos.
use crate::aviso::*;
use crate::cmath::*;
use crate::fft::*;
use crate::gsl::gsl_poly_solve_quadratic;
use crate::lapack;
use crate::largo::Largo;
use crate::mat::*;
use crate::num::*;
use crate::nummath::*;
use crate::numspecfunc::*;
use crate::sort::*;
use crate::svd::*;
use crate::vec::*;
use praat_melder::{ftoa, throw, Context, R};

/// Un poco mayor que el épsilon.
pub const NUMeps: f64 = 2.3e-16;
fn l(x: f64) -> Largo { Largo::from(x) }

pub fn NUMcompareTwoIntegers(a: i64, b: i64) -> i32 { (a > b) as i32 - (a < b) as i32 }
pub fn NUMcompareTwoDoubles(a: f64, b: f64) -> i32 { (a > b) as i32 - (a < b) as i32 }
pub fn isqrt_roundUp(number: f64) -> i64 { sqrt(number).ceil() as i64 }
pub fn NUMisNonNegative(v: &[f64]) -> bool { !v.iter().any(|x| *x < 0.0) }
pub fn NUMisNonNegative_MAT(m: &MAT) -> bool { NUMisNonNegative(&m.cells) }
/// Posición (desde 1) del primer máximo; 0 si está vacío.
pub fn NUMmaxPos(v: &[f64]) -> i64 { posicion(v, |a, b| a > b) }
pub fn NUMminPos(v: &[f64]) -> i64 { posicion(v, |a, b| a < b) }
pub fn NUMmaxPos_INTVEC(v: &[i64]) -> i64 { posicion(v, |a, b| a > b) }
pub fn NUMminPos_INTVEC(v: &[i64]) -> i64 { posicion(v, |a, b| a < b) }
fn posicion<T>(v: &[T], mejor: impl Fn(&T, &T) -> bool) -> i64 {
    if v.is_empty() { return 0 }
    let mut k = 0;
    for i in 1..v.len() { if mejor(&v[i], &v[k]) { k = i } }
    k as i64 + 1
}
pub fn VECclip_inplace(min: f64, x: &mut [f64], max: f64) { for v in x { if *v < min { *v = min } else if *v > max { *v = max } } }
pub fn NUMhasZeroElement(m: &MAT) -> bool { m.cells.contains(&0.0) }
pub fn NUMcountNumberOfNonZeroElements(v: &[f64]) -> i64 { v.iter().filter(|x| **x != 0.0).count() as i64 }
/// xᵀ·M·y
pub fn NUMmul(x: &[f64], m: &MAT, y: &[f64]) -> f64 {
    let mut r = l(0.0);
    for (k, v) in x.iter().enumerate() { r += l(v * NUMinner(m.row(k + 1), y)) }
    r.f64()
}
pub fn VECnorm_rows(x: &MAT, power: f64) -> VEC { (1..=x.nrow).map(|i| NUMnorm(x.row(i), power)).collect() }
fn normaliza(v: &mut [f64], oldnorm: f64, newNorm: f64) { if oldnorm > 0.0 { let f = newNorm / oldnorm; v.iter_mut().for_each(|x| *x *= f) } }
pub fn VECnormalize_inplace(v: &mut [f64], power: f64, newNorm: f64) { let n = NUMnorm(v, power); normaliza(v, n, newNorm) }
pub fn MATnormalize_inplace(m: &mut MAT, power: f64, newNorm: f64) { let n = NUMnorm_MAT(m, power); normaliza(&mut m.cells, n, newNorm) }
pub fn MATnormalizeRows_inplace(m: &mut MAT, power: f64, norm: f64) { for i in 1..=m.nrow { VECnormalize_inplace(m.row_mut(i), power, norm) } }
pub fn MATnormalizeColumns_inplace(m: &mut MAT, power: f64, norm: f64) {
    let mut t = transpose_MAT(m);
    MATnormalizeRows_inplace(&mut t, power, norm);
    *m = transpose_MAT(&t);
}
/// Lo que MATprintMatlabForm escribe en la ventana Info.
pub fn MATprintMatlabForm(m: &MAT, name: &str) -> String {
    const NPC: usize = 5;
    let mut t = format!("{name}= [");
    for i in 1..=m.nrow {
        let (quot, rem) = (m.ncol / NPC, m.ncol % NPC);
        for j in 1..=quot {
            for k in 1..=NPC { t += &format!("{}{}", ftoa::double(m[(i, (j - 1) * NPC + k)]), if k < NPC { ", " } else { "" }) }
            t += if j < quot { ",\n" } else { "" };
        }
        for k in 1..=rem { t += &format!("{}{}", ftoa::double(m[(i, quot * NPC + k)]), if k < rem { ", " } else { "" }) }
        t += if i < m.nrow { ";\n" } else { "];\n" };
    }
    t
}
pub fn VECsmoothByMovingAverage(x: &[f64], window: i64) -> R<VEC> {
    if window <= 0 { return throw("The averaging window should be larger than 0.") }
    let n = x.len() as i64;
    Ok((1..=n).map(|i| {
        let jfrom = (i - window / 2).max(1);
        let jto = (i + window / 2 - (window % 2 == 0) as i64).min(n);
        NUMmean(if jto < jfrom { &[] } else { &x[jfrom as usize - 1..jto as usize] })
    }).collect())
}
pub fn VECsmooth_gaussian_inplace(x: &mut [f64], sigma: f64, fftTable: &NUMFourierTable) -> R<()> {
    let n = fftTable.n as usize;
    if x.len() > n { return throw("The dimension of the table should at least equal the length of the input vector.") }
    let mut smooth = vec![0.0; n];
    smooth[..x.len()].copy_from_slice(x);
    NUMfft_forward(fftTable, &mut smooth);
    let b = 2.0 * NUMpi * sigma * NUMpi * sigma;
    for k in 2..=(n + 1) / 2 {
        let f = (k - 1) as f64 / n as f64;
        let weight = exp(-b * f * f);
        smooth[k * 2 - 3] *= weight;
        smooth[k * 2 - 2] *= weight;
    }
    if n % 2 == 0 && n > 0 { smooth[n - 1] *= exp(-b * 1.0 / 2.0 * 1.0 / 2.0) }
    NUMfft_backward(fftTable, &mut smooth);
    let scaleFactor = 1.0 / n as f64;
    for (a, s) in x.iter_mut().zip(&smooth) { *a = s * scaleFactor }
    Ok(())
}
pub fn VECsmooth_gaussian(x: &[f64], sigma: f64) -> R<VEC> {
    let mut r = x.to_vec();
    VECsmooth_gaussian_inplace(&mut r, sigma, &NUMFourierTable_create(x.len().max(1).next_power_of_two() as i64))?;
    Ok(r)
}

// ---- matrices
pub fn MATcovarianceFromColumnCentredMatrix(x: &MAT, ndf: i64) -> R<MAT> {
    if !(ndf >= 0 && x.nrow as i64 - ndf > 0) { return throw("Invalid arguments.") }
    let mut covar = mtm_MAT(x);
    let f = 1.0 / (x.nrow as i64 - ndf) as f64;
    covar.cells.iter_mut().for_each(|v| *v *= f);
    Ok(covar)
}
pub fn newMATmtm_weighRows(data: &MAT, rowWeights: &[f64]) -> MAT {
    let mut r = MAT::zero(data.ncol, data.ncol);
    for irow in 1..=data.nrow {
        let outer = outer_MAT(data.row(irow), data.row(irow));
        for (a, o) in r.cells.iter_mut().zip(&outer.cells) { *a = fma(*o, rowWeights[irow - 1], *a) }
    }
    r
}
/// Método 1: Schott (2001, página 33). Resta la media dos veces, tal cual.
pub fn NUMmultivariateKurtosis(m: &MAT, method: i64) -> R<f64> {
    if m.nrow < 5 { return Ok(undefined) }
    let mut x = m.clone();
    let mean = columnMeans_VEC(&x);
    for i in 1..=x.nrow { for (v, c) in x.row_mut(i).iter_mut().zip(&mean) { *v -= c } }
    let covar = MATcovarianceFromColumnCentredMatrix(&x, 1)?;
    if method != 1 { return Ok(undefined) }
    let n = x.nrow as f64;
    let mut kurt = 0.0;
    for c in 1..=x.ncol {
        let sll2 = covar[(c, c)] * covar[(c, c)];
        let mut zl = 0.0;
        for j in 1..=x.nrow {
            let d = x[(j, c)] - mean[c - 1];
            let d2 = d * d;
            zl = fma(d2, d2, zl);
        }
        zl = fma(-6.0, sll2, zl) / (n - 4.0);
        let wl = (sll2 - zl / n) * n / (n - 1.0);
        kurt += zl / wl;
    }
    Ok(kurt / (3.0 * x.ncol as f64) - 1.0)
}
pub fn newVECmonotoneRegression(x: &[f64]) -> VEC {
    let mut fit = x.to_vec();
    for i in 1..fit.len() {
        if fit[i] >= fit[i - 1] { continue }
        let (mut sum, mut nt, mut xt) = (l(fit[i]), 1, undefined);
        for j in 1..=i {
            sum += l(fit[i - j]);
            nt += 1;
            xt = sum.f64() / nt as f64;
            if j < i && xt >= fit[i - j - 1] { break }
        }
        for v in &mut fit[i + 1 - nt..=i] { *v = xt }
    }
    fit
}
fn logaritmo_diagonal(a: &MAT) -> f64 {
    let mut lnd = l(0.0);
    for i in 1..=a.nrow { lnd += l(log(a[(i, i)])) }
    (lnd * l(2.0)).f64()
}
/// Devuelve el logaritmo del determinante, tal cual.
pub fn NUMdeterminant_fromSymmetricMatrix(m: &MAT) -> R<f64> {
    let mut a = m.clone();
    let info = lapack::dpotf2('U', a.nrow as i64, &mut a.cells, m.nrow.max(1) as i64);
    if info != 0 { return throw(format!("dpotf2_ failed with error = {info}")) }
    Ok(logaritmo_diagonal(&a))
}
/// Deja sin tocar lo que hay por encima de la diagonal. Devuelve ln |A|.
pub fn MATlowerCholesky_inplace(a: &mut MAT) -> R<f64> {
    let n = a.nrow as i64;
    let info = lapack::dpotf2('U', n, &mut a.cells, n.max(1));
    if info != 0 { return throw(format!("dpotf2 fails with code {info}.")) }
    Ok(logaritmo_diagonal(a))
}
pub fn newMATlowerCholesky(a: &MAT) -> R<(MAT, f64)> {
    let mut r = a.clone();
    let lnd = MATlowerCholesky_inplace(&mut r)?;
    for i in 1..=a.nrow { for j in i + 1..=a.nrow { r[(i, j)] = 0.0 } }
    Ok((r, lnd))
}
pub fn MATlowerCholeskyInverse_inplace(a: &mut MAT) -> R<f64> {
    let lnd = MATlowerCholesky_inplace(a)?;
    let n = a.nrow as i64;
    let info = lapack::dtrtri('U', 'N', n, &mut a.cells, n.max(1));
    if info != 0 { return throw(format!("dtrtri_ fails with code {info}.")) }
    Ok(lnd)
}
pub fn newMATlowerCholeskyInverse(a: &MAT) -> R<MAT> { let mut r = a.clone(); MATlowerCholeskyInverse_inplace(&mut r)?; Ok(r) }
/// Vuelve a factorizar la matriz que recibe, tal cual.
pub fn newMATlowerCholeslyInverse_fromLowerCholesky(m: &MAT) -> R<MAT> { newMATlowerCholeskyInverse(m) }
pub fn newMATinverse_fromLowerCholeskyInverse(m: &MAT) -> MAT {
    let n = m.nrow;
    let mut r = MAT::zero(n, n);
    for i in 1..=n {
        for j in 1..=i {
            let mut sum = l(0.0);
            for k in i..=n { sum += l(m[(k, i)] * m[(k, j)]) }
            r[(i, j)] = sum.f64();
            r[(j, i)] = sum.f64();
        }
    }
    r
}
/// En Praat usa el factor de Cholesky donde haría falta su inversa; tal cual. Si falla, todo indefinido.
pub fn newMATsymmetricPositiveDefinite_inverse(m: &MAT) -> MAT {
    let mut r = m.clone();
    if m.nrow == 1 { r[(1, 1)] = if m[(1, 1)] != 0.0 { 1.0 / m[(1, 1)] } else { undefined }; return r }
    match newMATlowerCholesky(m) {
        Ok((mc, _)) => newMATinverse_fromLowerCholeskyInverse(&mc),
        Err(_) => { r.cells.fill(undefined); r }
    }
}
/// dsytri solo rellena un triángulo; el otro conserva lo que dejó dsytrf, tal cual.
pub fn newMATsymmetric_inverse2(m: &MAT) -> R<MAT> {
    let n = m.nrow as i64;
    let mut r = m.clone();
    let mut work = vec![0.0; (n * n).max(1) as usize];
    let (mut ipiv, info) = lapack::dsytrf('L', n, &mut r.cells, n.max(1), &mut work);
    if info != 0 { return throw(format!("dsytrf_ fails with code {info}.")) }
    let info = lapack::dsytri('L', n, &mut r.cells, n.max(1), &mut ipiv, &mut work);
    if info != 0 { return throw(format!("dsytri_ fails with code {info}.")) }
    Ok(r)
}
/// Multiplica por U, no por Uᵀ, tal cual.
pub fn newMATinverse(m: &MAT) -> R<MAT> {
    let svd = SVD_createFromGeneralMatrix(m).context(|| "newMATinverse: cannot get inverse.".into())?;
    let mut vp = svd.v.clone();
    for i in 1..=m.nrow { for (v, d) in vp.row_mut(i).iter_mut().zip(&svd.d) { *v /= d } }
    Ok(mul_MAT(&vp, &svd.u))
}
pub fn NUMmahalanobisDistanceSquared(lowerInverse: &MAT, v: &[f64], m: &[f64]) -> f64 {
    let mut chisq = l(0.0);
    if lowerInverse.nrow == 1 {
        for i in 0..v.len() { let t = lowerInverse.cells[i] * (v[i] - m[i]); chisq += l(t * t) }
    } else {
        for irow in (1..=v.len()).rev() {
            let mut t = l(0.0);
            for icol in 1..=irow { t += l(lowerInverse[(irow, icol)] * (v[icol - 1] - m[icol - 1])) }
            chisq += t * t;
        }
    }
    chisq.f64()
}
pub fn VECdominantEigenvector_inplace(q: &mut [f64], m: &MAT, tolerance: f64) -> R<f64> {
    let mut lambda = NUMmul(q, m, q);
    if !(lambda > 0.0) { return throw("Zero matrices ??") }
    let mut z = vec![];
    for _ in 0..30 {
        let lambda0 = lambda;
        z = mul_VEC_mv(m, q);
        VECnormalize_inplace(&mut z, 2.0, 1.0);
        lambda = NUMmul(&z, m, &z);
        if fabs(lambda - lambda0) < tolerance { break }
    }
    q.copy_from_slice(&z);
    Ok(lambda)
}
pub fn MATprojectColumnsOnEigenspace(data: &MAT, eigenvectors: &MAT) -> MAT {
    let mut p = MAT::zero(eigenvectors.nrow, data.ncol);
    for i in 1..=p.nrow { for j in 1..=p.ncol { p[(i, j)] = inner(fila(eigenvectors, i), columna(data, j)) } }
    p
}
/// Raíces reales de a·x² + b·x + c, en orden creciente.
pub fn NUMsolveQuadraticEquation(a: f64, b: f64, c: f64) -> VEC { gsl_poly_solve_quadratic(a, b, c) }
pub fn NUMtrace(a: &MAT) -> f64 { let mut t = l(0.0); for i in 1..=a.nrow { t += l(a[(i, i)]) } t.f64() }
/// Traza de X·Y.
pub fn NUMtrace2(x: &MAT, y: &MAT) -> f64 {
    let mut t = l(0.0);
    for r in 1..=x.nrow { for k in 1..=x.ncol { t += l(x[(r, k)] * y[(k, r)]) } }
    t.f64()
}
/// X·Y·Xᵀ
pub fn MATmul3_XYXt(x: &MAT, y: &MAT) -> MAT { xyxt(x, y, false) }
/// Lo mismo, con Y simétrica.
pub fn MATmul3_XYsXt(x: &MAT, y: &MAT) -> MAT { xyxt(x, y, true) }
fn xyxt(x: &MAT, y: &MAT, simetrica: bool) -> MAT {
    let mut t = MAT::zero(x.nrow, x.nrow);
    for r in 1..=x.nrow {
        for c in if simetrica { r } else { 1 }..=x.nrow {
            let mut sum = l(0.0);
            for k in 1..=x.ncol { sum += l(x[(r, k)] * NUMinner(y.row(k), x.row(c))) }
            t[(r, c)] = sum.f64();
            if simetrica { t[(c, r)] = sum.f64() }
        }
    }
    t
}
/// (rt1, rt2, cs1, sn1): valores propios de [a b; b c] y el vector propio del primero.
pub fn NUMeigencmp22(a: f64, b: f64, c: f64) -> (f64, f64, f64, f64) {
    let (sm, df) = (l(a + c), l(a - c));
    let (adf, tb) = (df.abs(), l(b + b));
    let ab = tb.abs();
    let (acmx, acmn) = if fabs(a) > fabs(c) { (l(a), l(c)) } else { (l(c), l(a)) };
    let d = (adf - ab).f64();
    let uno = l(1.0);
    let rt = if d > 0.0 { let tn = ab / adf; adf * (uno + tn * tn).sqrt() } else if d < 0.0 { let tn = adf / ab; ab * (uno + tn * tn).sqrt() } else { ab * l(sqrt(2.0)) };
    let rt2_de = |rt1: Largo| (acmx / rt1) * acmn - (l(b) / rt1) * l(b);
    let (rt1, rt2, sgn1) = if sm < 0.0 {
        let r = l(0.5) * (sm - rt); (r, rt2_de(r), -1)
    } else if sm > 0.0 {
        let r = l(0.5) * (sm + rt); (r, rt2_de(r), 1)
    } else {
        (l(0.5) * rt, l(-0.5) * rt, 1)
    };
    let (cs, sgn2) = if df >= 0.0 { (df + rt, 1) } else { (df - rt, -1) };
    let (mut cs1, mut sn1);
    if (cs.abs() - ab).f64() > 0.0 {
        let ct = (l(0.0) - tb) / cs;
        sn1 = uno / (uno + ct * ct).sqrt();
        cs1 = ct * sn1;
    } else if ab == 0.0 {
        cs1 = uno; sn1 = l(0.0);
    } else {
        let tn = (l(0.0) - cs) / tb;
        cs1 = uno / (uno + tn * tn).sqrt();
        sn1 = tn * cs1;
    }
    if sgn1 == sgn2 { let tn = cs1; cs1 = l(0.0) - sn1; sn1 = tn }
    (rt1.f64(), rt2.f64(), cs1.f64().clamp(-1.0, 1.0), sn1.f64().clamp(-1.0, 1.0))
}
pub fn NUMmean_weighted(x: &[f64], w: &[f64]) -> f64 { NUMinner(x, w) / NUMsum(w) }
pub fn VECchainRows(m: &MAT) -> VEC { m.cells.clone() }
pub fn VECchainColumns(m: &MAT) -> VEC { transpose_MAT(m).cells }
pub fn MATfromUpperTriangularVector(n: usize, v: &[f64]) -> MAT {
    let mut m = MAT::zero(n, n);
    let mut it = v.iter();
    for r in 1..=n { for c in r..=n { let x = *it.next().unwrap(); m[(r, c)] = x; m[(c, r)] = x } }
    m
}

// ---- sistemas y regresiones
pub fn solve_VEC(a: &MAT, b: &[f64], tolerance: f64) -> R<VEC> {
    let mut me = SVD_createFromGeneralMatrix(a)?;
    SVD_zeroSmallSingularValues(&mut me, tolerance);
    SVD_solve(&me, b)
}
pub fn solve_MAT(a: &MAT, b: &MAT, tolerance: f64) -> R<MAT> {
    let tol = if tolerance > 0.0 { tolerance } else { NUMfpp_eps * a.nrow as f64 };
    let mut me = SVD_createFromGeneralMatrix(a)?;
    // Praat reserva `b.nrow` filas para el resultado, así que se detiene si la matriz no es cuadrada.
    if a.ncol != b.nrow { return throw("solve##: the matrix should be square.") }
    SVD_zeroSmallSingularValues(&mut me, tol);
    let mut x = MAT::zero(b.nrow, b.ncol);
    for k in 1..=b.ncol { for (i, v) in SVD_solve(&me, &columna(b, k).vec())?.into_iter().enumerate() { x[(i + 1, k)] = v } }
    Ok(x)
}
pub fn solveNonnegativeLeastSquaresRegression_VEC(a: &MAT, y: &[f64], itermax: i64, tol: f64, infoLevel: i64) -> VEC {
    let mut x = vec![0.0; a.ncol];
    VECsolveNonnegativeLeastSquaresRegression(&mut x, a, y, itermax, tol, infoLevel);
    x
}
pub fn VECsolveNonnegativeLeastSquaresRegression(x: &mut [f64], a: &MAT, y: &[f64], maximumNumberOfIterations: i64, tol: f64, infoLevel: i64) {
    for v in x.iter_mut() { if *v < 0.0 { *v = 0.0 } }
    let normSquared_y = NUMsum2(y);
    let (mut iter, mut lejos, mut difsq, mut difsq_previous) = (1, true, undefined, 1e100);
    while iter <= maximumNumberOfIterations && lejos {
        for icol in 1..=a.ncol {
            let mut r = y.to_vec();
            for jcol in 1..=a.ncol {
                if jcol != icol { for (d, v) in r.iter_mut().zip(columna(a, jcol).iter()) { *d = fma(-x[jcol - 1], v, *d) } }
            }
            let col = columna(a, icol).vec();
            let q = NUMinner(&col, &r) / NUMsum2(&col);
            x[icol - 1] = if 0.0 < q { q } else { 0.0 };
        }
        let mut r = mul_VEC_mv(a, x);
        for (d, v) in r.iter_mut().zip(y) { *d -= v }
        difsq = NUMsum2(&r);
        let minimo = tol * normSquared_y;
        lejos = fabs(difsq - difsq_previous) > if minimo < NUMeps { NUMeps } else { minimo };
        if infoLevel > 1 { MelderInfo_writeLine(&format!("\t\tIteration: {iter}, error: {}", ftoa::double(difsq))) }
        difsq_previous = difsq;
        iter += 1;
    }
    iter -= 1;
    if infoLevel >= 1 { MelderInfo_writeLine(&format!("\t\tNumber of iterations: {iter}; Minimum: {}", ftoa::double(difsq))) }
}
/// (alpha, gamma)
pub fn NUMsolveConstrainedLSQuadraticRegression(x: &MAT, d: &[f64]) -> R<(f64, f64)> {
    let eps = 1e-6;
    let lowerCholesky = newMATlowerCholesky(&mtm_MAT(x))?.0;
    let lowerCholeskyInverse = newMATlowerCholeslyInverse_fromLowerCholesky(&lowerCholesky)?;
    let mut b = MAT::zero(3, 3);
    b[(3, 1)] = -0.5; b[(1, 3)] = -0.5; b[(2, 2)] = 1.0;
    let g = MATmul3_XYXt(&transpose_MAT(&lowerCholesky), &b);
    let (p, delta) = MAT_getEigenSystemFromSymmetricMatrix(&g, true)?;
    let otd = mul_VEC_mv(&transpose_MAT(x), d);
    let fp = mul_MAT(&transpose_MAT(&p), &transpose_MAT(&lowerCholeskyInverse));
    let y = mul_VEC_mv(&transpose_MAT(&fp), &otd);
    let mut w = vec![0.0; 3];
    let mut chi = vec![0.0; 3];
    if fabs(y[0]) < eps {
        let t21 = y[1] / (delta[1] - delta[0]);
        let t31 = y[2] / (delta[2] - delta[0]);
        w[0] = sqrt(-delta[0] * fma(t21 * t21, delta[1], t31 * t31 * delta[2]));
        w[1] = t21 * delta[1];
        w[2] = t31 * delta[2];
        chi = mul_VEC_mv(&fp, &w);
        if fabs(chi[2] / chi[0]) < eps { w[0] = -w[0]; chi = mul_VEC_mv(&fp, &w) }
    } else if fabs(y[1]) < eps {
        let t12 = y[0] / (delta[0] - delta[1]);
        let t32 = y[2] / (delta[2] - delta[1]);
        w[0] = t12 * delta[0];
        let t2 = fma(t12 * t12, delta[0], t32 * t32 * delta[2]);
        if delta[1] < delta[2] && t2 <= 0.0 {
            w[1] = sqrt(-delta[1] * t2);
            w[2] = t32 * delta[2];
            chi = mul_VEC_mv(&p, &w);
            if fabs(chi[2] / chi[0]) < eps { w[1] = -w[1]; chi = mul_VEC_mv(&fp, &w) }
        } else if fabs(delta[1] - delta[2]) < eps && fabs(y[2]) < eps {
            w[1] = w[0];
            w[2] = sqrt(fma(-t12 * t12 * delta[0], delta[1], -(w[1] * w[1])));
            chi = mul_VEC_mv(&fp, &w);
        }
        // En el caso que queda, Praat devuelve memoria sin inicializar; aquí, ceros.
    } else {
        let f = |v: f64| {
            let (mut f, mut derivative) = (l(0.0), l(0.0));
            for i in 0..3 {
                let t1 = l(delta[i] - v);
                let t2 = l(y[i]) / t1;
                let t3 = t2 * t2 * l(delta[i]);
                f += t3;
                derivative += t3 * l(2.0) / t1;
            }
            (f.f64(), derivative.f64())
        };
        let lambda = NUMnrbis(f, delta[0] + eps, delta[1] - eps);
        for i in 0..3 { w[i] = y[i] / (1.0 - lambda / delta[i]) }
        chi = mul_VEC_mv(&fp, &w);
    }
    Ok((chi[0], chi[2]))
}
fn NUMbolzanoSearch(func: impl Fn(f64) -> f64, mut xmin: f64, mut xmax: f64) -> R<f64> {
    let fleft = func(xmin);
    let fright = func(xmax);
    // Devuelve el valor de la función, no la raíz, tal cual.
    if fleft == 0.0 { return Ok(fleft) }
    if fright == 0.0 { return Ok(fright) }
    if !(fleft * fright < 0.0) { return throw("Invalid interval: the function values at the borders should have different signs.") }
    let mut xdifference = fabs(xmax - xmin);
    loop {
        let xmid = 0.5 * (xmax + xmin);
        let fmid = func(xmid);
        if fmid == 0.0 { return Ok(fmid) }
        if fleft * fmid < 0.0 { xmax = xmid } else { xmin = xmid }
        let anterior = xdifference;
        xdifference = fabs(xmax - xmin);
        if !(xdifference < anterior) { return Ok(0.5 * (xmax + xmin)) }
    }
}
/// Regresión con penalización alpha·(xᵀx − delta)² (ten Berge, 1991).
pub fn solveWeaklyConstrainedLinearRegression_VEC(a: &MAT, y: &[f64], alpha: f64, delta: f64) -> R<VEC> {
    let n = a.ncol;
    if a.nrow < n { return throw("The number of rows should not be less than the number of columns.") }
    if !(alpha >= 0.0) { return throw("The coefficient of the penalty function should not be negative.") }
    if !(delta > 0.0) { return throw("The solution's vector length should be positive.") }
    let svd = SVD_createFromGeneralMatrix(a)?;
    if alpha == 0.0 { return SVD_solve(&svd, y) }
    let u = transpose_MAT(&svd.v);
    let c: VEC = svd.d.iter().map(|d| d * d).collect();
    let tol = 1e-6;
    let mut q = 1;
    while q < n && c[n - q - 1] - c[n - 1] < tol { q += 1 }
    let ftphi = mul_VEC_mv(&transpose_MAT(a), y);
    let mut x = mul_VEC_mv(&transpose_MAT(&u), &ftphi);
    let bolzano = |x: &[f64], terminos: usize, b: f64| {
        let mut f = l(delta - 0.5 * b / alpha);
        for i in 0..terminos { let t = l(x[i] / (c[i] - b)); f -= t * t }
        f.f64()
    };
    let xqsq = NUMsum2(&x[n - q..]);
    let mut r = n;
    if xqsq < tol {
        r = n - q;
        let fm = bolzano(&x, r, c[n - 1]);
        if fm >= 0.0 {
            x[r] = sqrt(fm);
            for j in 0..r { x[j] /= c[j] - c[n - 1] }
            if q > 1 { x[r + 1..].fill(0.0) }
            return Ok(mul_VEC_mv(&u, &x));
        }
    }
    let mut xCx = l(0.0);
    for j in 0..r { xCx += l(x[j] * x[j] / c[j]) }
    let bmin = ((l(0.0) - xCx) / l(delta)).f64();
    if !(bmin < c[n - 1]) { return throw("Invalid interval: the function values at the borders should have different signs.") }
    let b0 = NUMbolzanoSearch(|b| bolzano(&x, r, b), bmin, c[n - 1])?;
    for j in 0..r { x[j] /= c[j] - b0 }
    if q > 1 { x[r..].fill(0.0) }
    Ok(mul_VEC_mv(&u, &x))
}
/// Rotación, y con `similarity` también traslación y escala.
#[allow(clippy::type_complexity)]
pub fn NUMprocrustes(x: &MAT, y: &MAT, similarity: bool) -> R<(MAT, Option<(VEC, f64)>)> {
    let mut yc = y.clone();
    if similarity { centreEachColumn_MAT_inout(&mut yc) }
    let c = mul_MAT(&transpose_MAT(x), &yc);
    let svd = SVD_createFromGeneralMatrix(&c)?;
    if !(NUMsum(&svd.d) > 0.0) { return throw("NUMprocrustes: degenerate configuration(s).") }
    let rotation = mul_MAT(&svd.v, &transpose_MAT(&svd.u));
    if !similarity { return Ok((rotation, None)) }
    let yt = mul_MAT(y, &rotation);
    let mut xc = x.clone();
    centreEachColumn_MAT_inout(&mut xc);
    let scale = l(NUMtrace2(&transpose_MAT(&xc), &yt) / NUMtrace2(&transpose_MAT(y), &yc));
    let translation = (1..=x.ncol).map(|i| {
        let mut suma = l(0.0);
        for j in 1..=x.nrow { suma += l(x[(j, i)]) - scale * l(yt[(j, i)]) }
        (suma / l(x.nrow as f64)).f64()
    }).collect();
    Ok((rotation, Some((translation, scale.f64()))))
}

// ---- solución dispersa (Blumensath y Davies)
fn VECupdateDataAndSupport_inplace(v: &mut [f64], support: &mut [bool], numberOfNonZeros: i64) {
    let mut abs = abs_VEC(v);
    let mut index = to_INTVEC(v.len() as i64);
    NUMsortTogether(&mut abs, &mut index);
    let corte = (v.len() as i64 - numberOfNonZeros).clamp(0, v.len() as i64) as usize;
    for (i, k) in index.iter().enumerate() {
        let k = *k as usize - 1;
        if i < corte { v[k] = 0.0 }
        support[k] = i >= corte;
    }
}
fn resta(a: &[f64], b: &[f64]) -> VEC { a.iter().zip(b).map(|(x, y)| x - y).collect() }
pub fn solveSparse_IHT_VEC(d: &MAT, y: &[f64], numberOfNonZeros: i64, maximumNumberOfIterations: i64, tolerance: f64, infoLevel: i64) -> R<VEC> {
    let mut x = vec![0.0; d.ncol];
    VECsolveSparse_IHT(&mut x, d, y, numberOfNonZeros, maximumNumberOfIterations, tolerance, infoLevel).context(|| "Solution of sparse problem not found.".into())?;
    Ok(x)
}
pub fn VECsolveSparse_IHT(x: &mut [f64], dictionary: &MAT, y: &[f64], numberOfNonZeros: i64, maximumNumberOfIterations: i64, tolerance: f64, infoLevel: i64) -> R<()> {
    let ny = y.len() as f64;
    let dt = transpose_MAT(dictionary);
    let (mut support, mut support_new) = (vec![false; x.len()], vec![false; x.len()]);
    let rms_y = NUMsum2(y) / ny;
    let mut rms = rms_y;
    let (mut yfromx, mut ydif);
    if NUMsum2(x) == 0.0 {
        let mut buffer = mul_VEC_mv(&dt, y);
        VECupdateDataAndSupport_inplace(&mut buffer, &mut support, numberOfNonZeros);
        yfromx = vec![0.0; y.len()];
        ydif = y.to_vec();
    } else {
        VECupdateDataAndSupport_inplace(x, &mut support, numberOfNonZeros);
        yfromx = mul_VEC_mv(dictionary, x);
        ydif = resta(y, &yfromx);
        rms = NUMsum2(&ydif) / ny;
    }
    let (mut convergence, mut iter) = (false, 1);
    while iter <= maximumNumberOfIterations && !convergence {
        let gradient = mul_VEC_mv(&dt, &ydif);
        let mut normsq_gs = l(0.0);
        for (g, s) in gradient.iter().zip(&support) { if *s { normsq_gs += l(g * g) } }
        let mut normsq_dgs = l(0.0);
        for irow in 1..=dictionary.nrow {
            let mut sum = l(0.0);
            for ((d, g), s) in dictionary.row(irow).iter().zip(&gradient).zip(&support) { if *s { sum += l(d * g) } }
            normsq_dgs += sum * sum;
        }
        let mut stepSize = (normsq_gs / normsq_dgs).f64();
        // Un paso: x nuevo, y nuevo, y la razón entre lo que se mueven x e y.
        let paso = |stepSize: f64, support_new: &mut Vec<bool>| {
            // El producto se guarda antes de sumar: no hay fma.
            let mut x_new: VEC = x.iter().zip(&gradient).map(|(x, g)| { let b = stepSize * g; x + b }).collect();
            VECupdateDataAndSupport_inplace(&mut x_new, support_new, numberOfNonZeros);
            let xdifsq = NUMsum2(&resta(&x_new, x));
            let y_new = mul_VEC_mv(dictionary, &x_new);
            let razon = xdifsq / NUMsum2(&resta(&y_new, &yfromx));
            (x_new, y_new, razon)
        };
        let (mut x_new, mut y_new, mut normsq_ratio) = paso(stepSize, &mut support_new);
        if support != support_new {
            while stepSize > normsq_ratio {
                stepSize *= 0.5;
                (x_new, y_new, normsq_ratio) = paso(stepSize, &mut support_new);
            }
        }
        ydif = resta(y, &y_new);
        let rms_new = NUMsum2(&ydif) / ny;
        let relativeError = fabs(rms - rms_new) / rms_y;
        convergence = relativeError < tolerance;
        if infoLevel > 1 {
            MelderInfo_writeLine(&format!("\t\tIteration: {iter}, error: {} relative: {} stepSize: {}", ftoa::double(rms_new), ftoa::double(relativeError), ftoa::double(stepSize)));
        }
        x.copy_from_slice(&x_new);
        support.clone_from(&support_new);
        yfromx = y_new;
        rms = rms_new;
        iter += 1;
    }
    if infoLevel >= 1 { MelderInfo_writeLine(&format!("\t\tNumber of iterations: {} Difference squared: {}", iter.min(maximumNumberOfIterations), ftoa::double(rms))) }
    Ok(())
}

// ---- splines
/// `i` desde 1.
pub fn NUMmspline(knot: &[f64], order: i64, i: i64, x: f64) -> R<f64> {
    let size = knot.len() as i64;
    let k = |j: i64| knot[j as usize - 1];
    let nSplines = size - order;
    if nSplines <= 0 { return throw("No splines.") }
    if !(order > 0 && i <= nSplines) { return throw("Combination of order and index not correct.") }
    let mut jj = order;
    while jj <= size - order + 1 && !(x < k(jj)) { jj += 1 }
    if jj < i || jj > i + order || jj == order || jj > size - order + 1 { return Ok(0.0) }
    let mut m = vec![0.0; order as usize];
    for j in i..i + order { if x >= k(j) && x < k(j + 1) { m[(j - i) as usize] = 1.0 / (k(j + 1) - k(j)) } }
    for o in 2..=order {
        for j in i..=i + order - o {
            let (kj, kjpk, p) = (k(j), k(j + o), (j - i) as usize);
            if kjpk > kj { m[p] = o as f64 * fma(x - kj, m[p], (kjpk - x) * m[p + 1]) / ((o - 1) as f64 * (kjpk - kj)) }
        }
    }
    Ok(m[0])
}
pub fn NUMispline(aknot: &[f64], order: i64, i: i64, x: f64) -> R<f64> {
    let (size, orderp1) = (aknot.len() as i64, order + 1);
    let k = |j: i64| aknot[j as usize - 1];
    let mut j = orderp1;
    while j <= size - order && !(x < k(j)) { j += 1 }
    j -= 1;
    if j < i { return Ok(0.0) }
    if j > i + order || (j == size - order && x == k(j)) { return Ok(1.0) }
    let mut y = 0.0;
    for m in i + 1..=j { let r = NUMmspline(aknot, orderp1, m, x)?; y = fma(k(m + orderp1) - k(m), r, y) }
    Ok(y / orderp1 as f64)
}
pub fn NUMcubicSplineInterpolation_getSecondDerivatives(x: &[f64], y: &[f64], yp1: f64, ypn: f64) -> VEC {
    let n = x.len();
    let (mut s, mut u) = (vec![0.0; n], vec![0.0; n]);
    if !(yp1 > 0.99e30) { s[0] = -0.5; u[0] = (3.0 / (x[1] - x[0])) * ((y[1] - y[0]) / (x[1] - x[0]) - yp1) }
    for i in 1..n - 1 {
        let sig = (x[i] - x[i - 1]) / (x[i + 1] - x[i - 1]);
        let p = fma(sig, s[i - 1], 2.0);
        s[i] = (sig - 1.0) / p;
        u[i] = (y[i + 1] - y[i]) / (x[i + 1] - x[i]) - (y[i] - y[i - 1]) / (x[i] - x[i - 1]);
        u[i] = fma(-sig, u[i - 1], 6.0 * u[i] / (x[i + 1] - x[i - 1])) / p;
    }
    let (qn, un) = if ypn > 0.99e30 { (0.0, 0.0) } else { (0.5, (3.0 / (x[n - 1] - x[n - 2])) * (ypn - (y[n - 1] - y[n - 2]) / (x[n - 1] - x[n - 2]))) };
    s[n - 1] = fma(-qn, u[n - 2], un) / fma(qn, s[n - 2], 1.0);
    for k in (0..n - 1).rev() { s[k] = fma(s[k], s[k + 1], u[k]) }
    s
}
pub fn NUMcubicSplineInterpolation(x: &[f64], y: &[f64], y2: &[f64], xin: f64) -> R<f64> {
    let (mut klo, mut khi) = (0, x.len() - 1);
    while khi - klo > 1 {
        let k = (khi + klo + 2) / 2 - 1;
        if x[k] > xin { khi = k } else { klo = k }
    }
    let h = x[khi] - x[klo];
    if h == 0.0 { return throw("NUMcubicSplineInterpolation: bad input value.") }
    let (a, b) = ((x[khi] - xin) / h, (xin - x[klo]) / h);
    Ok(fma(a, y[klo], b * y[khi]) + fma(fma(a * a, a, -a), y2[klo], fma(b * b, b, -b) * y2[khi]) * (h * h) / 6.0)
}
pub fn newVECbiharmonic2DSplineInterpolation_getWeights(x: &[f64], y: &[f64], z: &[f64]) -> R<VEC> {
    let n = x.len();
    let mut g = MAT::zero(n, n);
    for i in 1..=n {
        for j in i + 1..=n {
            let (dx, dy) = (x[i - 1] - x[j - 1], y[i - 1] - y[j - 1]);
            let d = fma(dx, dx, dy * dy);
            let v = d * fma(0.5, log(d), -1.0);
            g[(i, j)] = v;
            g[(j, i)] = v;
        }
    }
    solve_VEC(&g, z, 0.0)
}
pub fn NUMbiharmonic2DSplineInterpolation(x: &[f64], y: &[f64], w: &[f64], xp: f64, yp: f64) -> f64 {
    let mut r = l(0.0);
    for i in 0..x.len() {
        let (dx, dy) = (xp - x[i], yp - y[i]);
        let d = fma(dx, dx, dy * dy);
        r += l(w[i] * d * fma(0.5, log(d), -1.0));
    }
    r.f64()
}

// ---- varios
pub fn NUMwilksLambda(lambda: &[f64], from: i64, to: i64) -> f64 {
    let mut r = l(1.0);
    for v in &lambda[from as usize - 1..to as usize] { r *= l(1.0 / (1.0 + v)) }
    r.f64()
}
pub fn NUMfactln(n: i64) -> f64 { if n < 0 { undefined } else if n <= 1 { 0.0 } else { NUMlnGamma(n as f64 + 1.0) } }
/// Raíz por Newton-Raphson y bisección; `f` devuelve (valor, derivada).
pub fn NUMnrbis(f: impl Fn(f64) -> (f64, f64), xmin: f64, xmax: f64) -> f64 {
    let fl = f(xmin).0;
    if fl == 0.0 { return xmin }
    let fh = f(xmax).0;
    if fh == 0.0 { return xmax }
    if (fl > 0.0 && fh > 0.0) || (fl < 0.0 && fh < 0.0) { return undefined }
    let (mut xl, mut xh) = if fl < 0.0 { (xmin, xmax) } else { (xmax, xmin) };
    let mut dxold = fabs(xmax - xmin);
    let mut dx = dxold;
    let mut root = 0.5 * (xmin + xmax);
    let (mut fx, mut df) = f(root);
    for _ in 0..80 {
        if fma(root - xh, df, -fx) * fma(root - xl, df, -fx) >= 0.0 || fabs(2.0 * fx) > fabs(dxold * df) {
            dxold = dx;
            dx = 0.5 * (xh - xl);
            root = xl + dx;
            if xl == root { return root }
        } else {
            dxold = dx;
            dx = fx / df;
            let tmp = root;
            root -= dx;
            if tmp == root { return root }
        }
        let tol = NUMfpp_eps * if root == 0.0 { 1.0 } else { fabs(root) };
        if fabs(dx) < tol { return root }
        (fx, df) = f(root);
        if fx < 0.0 { xl = root } else { xh = root }
    }
    Melder_warning("NUMnrbis: maximum number of iterations (80) exceeded.");
    root
}
/// Coeficientes de predicción por el método de Burg, y la potencia que queda.
pub fn newVECburg(x: &[f64], numberOfPredictionCoefficients: i64) -> (VEC, f64) {
    let (n, m) = (x.len(), numberOfPredictionCoefficients as usize);
    let mut a = vec![0.0; m];
    if n <= 2 {
        if m > 0 { a[0] = -1.0 }
        return (a, if n == 2 { 0.5 * fma(x[0], x[0], x[1] * x[1]) } else if n == 1 { x[0] * x[0] } else { undefined });
    }
    let (mut b1, mut b2, mut aa) = (vec![0.0; n], vec![0.0; n], vec![0.0; m]);
    let mut p = l(0.0);
    for v in x { p += l(v * v) }
    let mut xms = p / l(n as f64);
    if xms <= 0.0 { return (a, xms.f64()) }
    b1[0] = x[0];
    b2[n - 2] = x[n - 1];
    for j in 1..n - 1 { b1[j] = x[j]; b2[j - 1] = x[j] }
    for i in 1..=m {
        let (mut num, mut denum) = (l(0.0), l(0.0));
        for j in 0..n.saturating_sub(i) {
            num += l(b1[j] * b2[j]);
            denum += l(fma(b1[j], b1[j], b2[j] * b2[j]));
        }
        if denum <= 0.0 { return (a, 0.0) }
        a[i - 1] = (l(2.0) * num / denum).f64();
        xms *= l(fma(-a[i - 1], a[i - 1], 1.0));
        for j in 1..i { a[j - 1] = fma(-a[i - 1], aa[i - j - 1], aa[j - 1]) }
        if i < m {
            aa[..i].copy_from_slice(&a[..i]);
            for j in 0..n.saturating_sub(i + 1) {
                b1[j] = fma(-aa[i - 1], b2[j], b1[j]);
                b2[j] = fma(-aa[i - 1], b1[j + 1], b2[j + 1]);
            }
        }
    }
    (a, xms.f64())
}
pub fn VECfilterInverse_inplace(s: &mut [f64], filter: &[f64]) {
    let mut memoria = vec![0.0; filter.len()];
    for v in s {
        let y0 = *v;
        for (f, m) in filter.iter().zip(&memoria) { *v = fma(*f, *m, *v) }
        if !memoria.is_empty() { memoria.rotate_right(1); memoria[0] = y0 }
    }
}
pub fn NUMdmatrix_to_dBs(m: &mut MAT, reference: f64, factor: f64, floor: f64) -> R<()> {
    let factor10 = factor * 10.0;
    if m.cells.iter().all(|x| x.is_nan()) || m.cells.iter().any(|x| *x < 0.0) { return throw("All matrix elements should be positive.") }
    let ref_db = factor10 * log10(reference);
    for x in &mut m.cells {
        let mut mij = floor;
        if *x > 0.0 { mij = fma(factor10, log10(*x), -ref_db); if mij < floor { mij = floor } }
        *x = mij;
    }
    Ok(())
}
pub fn MATcosinesTable(n: i64) -> MAT {
    let k = n as usize;
    let mut m = MAT::zero(k, k);
    for r in 1..=k { for c in 1..=k { m[(r, c)] = cos(NUMpi * (r - 1) as f64 * (c as f64 - 0.5) / n as f64) } }
    m
}
pub fn VECcosineTransform(x: &[f64], cosinesTable: &MAT) -> VEC { (1..=x.len()).map(|k| NUMinner(x, cosinesTable.row(k))).collect() }
pub fn VECinverseCosineTransform(x: &[f64], cosinesTable: &MAT) -> VEC {
    (1..=x.len()).map(|j| {
        let mut t = 0.5 * x[0] * cosinesTable[(1, j)];
        for k in 2..=x.len() { t = fma(x[k - 1], cosinesTable[(k, j)], t) }
        t * (2.0 / x.len() as f64)
    }).collect()
}
pub fn NUMgetOrientationOfPoints(x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) -> i64 {
    let (dx2, dy2, dx3, dy3) = (l(x2 - x1), l(y2 - y1), l(x3 - x1), l(y3 - y1));
    let d = dx2 * dy3 - dy2 * dx3;
    if d > 0.0 { return -1 }
    if d < 0.0 { return 1 }
    if dx2 * dx3 < 0.0 || dy2 * dy3 < 0.0 { return -1 }
    if (dx2 * dx2 + dy2 * dy2) - (dx3 * dx3 + dy3 * dy3) >= 0.0 { 0 } else { 1 }
}
pub fn NUMdoLineSegmentsIntersect(x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64, x4: f64, y4: f64) -> bool {
    let o11 = NUMgetOrientationOfPoints(x1, y1, x2, y2, x3, y3);
    let o12 = NUMgetOrientationOfPoints(x1, y1, x2, y2, x4, y4);
    let o21 = NUMgetOrientationOfPoints(x3, y3, x4, y4, x1, y1);
    let o22 = NUMgetOrientationOfPoints(x3, y3, x4, y4, x2, y2);
    (o11 * o12 < 0 && o21 * o22 < 0) || o11 * o12 * o21 * o22 == 0
}
/// Cruces de un segmento con un rectángulo: (x, y), dos como mucho.
pub fn NUMgetIntersectionsWithRectangle(x1: f64, y1: f64, x2: f64, y2: f64, xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> R<Vec<(f64, f64)>> {
    let x = [xmin, xmax, xmax, xmin, xmin];
    let y = [ymin, ymin, ymax, ymax, ymin];
    let mut r = Vec::new();
    for i in 0..4 {
        let denom = fma(x[i + 1] - x[i], y2 - y1, -((y[i + 1] - y[i]) * (x2 - x1)));
        if !(denom != 0.0) || denom.is_nan() { continue }
        let t = fma(y[i] - y1, x2 - x1, -((x[i] - x1) * (y2 - y1))) / denom;
        if !(t >= 0.0 && t < 1.0) { continue }
        let x3 = fma(t, x[i + 1] - x[i], x[i]);
        let y3 = fma(t, y[i + 1] - y[i], y[i]);
        let s = if x1 != x2 { (x3 - x1) / (x2 - x1) } else { (y3 - y1) / (y2 - y1) };
        if !(s >= 0.0 && s < 1.0) { continue }
        if r.len() == 2 { return throw("Too many intersections.") }
        r.push((x3, y3));
    }
    Ok(r)
}
/// (ancho, alto)
pub fn NUMgetEllipseBoundingBox(a: f64, b: f64, cospsi: f64) -> R<(f64, f64)> {
    if !(cospsi >= -1.0 && cospsi <= 1.0) { return throw(format!("NUMgetEllipseBoundingBox: abs (cospi) should not exceed 1.{}", ftoa::double(cospsi))) }
    if cospsi == 1.0 { return Ok((a, b)) }
    if cospsi == 0.0 { return Ok((b, a)) }
    let sinpsi = sin(acos(cospsi));
    let phi = atan2(-b * sinpsi, a * cospsi);
    let width = fabs(fma(a * cospsi, cos(phi), -(b * sinpsi * sin(phi))));
    let phi = atan2(b * cospsi, a * sinpsi);
    Ok((width, fabs(fma(a * sinpsi, cos(phi), b * cospsi * sin(phi)))))
}
/// Mínimo por el método de Brent: (x, f (x)).
pub fn NUMminimize_brent(mut f: impl FnMut(f64) -> f64, mut a: f64, mut b: f64, tol: f64) -> (f64, f64) {
    let golden = 1.0 - NUM_goldenSection;
    let sqrt_epsilon = sqrt(NUMfpp_eps);
    let mut v = fma(golden, b - a, a);
    let mut fv = f(v);
    let (mut x, mut w, mut fx, mut fw) = (v, v, fv, fv);
    for _ in 0..60 {
        let middle_range = (a + b) / 2.0;
        let tol_act = fma(sqrt_epsilon, fabs(x), tol / 3.0);
        let range = b - a;
        if fabs(x - middle_range) + range / 2.0 <= 2.0 * tol_act { return (x, fx) }
        let mut new_step = golden * if x < middle_range { b - x } else { a - x };
        if fabs(x - w) >= tol_act {
            let t = (x - w) * (fx - fv);
            let mut q = (x - v) * (fx - fw);
            let mut p = fma(x - v, q, -((x - w) * t));
            q = 2.0 * (q - t);
            if q > 0.0 { p = -p } else { q = -q }
            if fabs(p) < fabs(new_step * q) && p > q * fma(2.0, tol_act, a - x) && p < q * fma(-2.0, tol_act, b - x) { new_step = p / q }
        }
        if fabs(new_step) < tol_act { new_step = if new_step > 0.0 { tol_act } else { -tol_act } }
        let t = x + new_step;
        let ft = f(t);
        if ft <= fx {
            if t < x { b = x } else { a = x }
            v = w; w = x; x = t;
            fv = fw; fw = fx; fx = ft;
        } else {
            if t < x { a = t } else { b = t }
            if ft <= fw || w == x {
                v = w; w = t;
                fv = fw; fw = ft;
            } else if ft <= fv || v == x || v == w {
                v = t; fv = ft;
            }
        }
    }
    Melder_warning("NUMminimize_brent: maximum number of iterations (60) exceeded.");
    (x, fx)
}
pub fn NUMgetIndexFromProbability(probs: &[f64], p: f64) -> i64 {
    let mut index = 1;
    let mut psum = probs[0];
    while p > psum && index < probs.len() { psum += probs[index]; index += 1 }
    index as i64
}

// ---- rectas
/// [m, m bajo, m alto, intercepto, bajo, alto] por el método de Theil.
pub fn NUMfitLine_theil_preallocated(x: &[f64], y: &[f64], wantIntercept: bool, oneTailedUnconfidence: f64, completeMethod: bool) -> R<[f64; 6]> {
    let falla = || "No line fit (Theil's method).".to_string();
    let n = x.len();
    if n != y.len() { return throw("NUMfitLine_theil: the sizes of the two vectors should be equal.").context(falla) }
    let mut r = [undefined; 6];
    if n == 1 {
        r[0] = 0.0;
        r[3] = y[0];
    } else if n == 2 {
        r[0] = (y[1] - y[0]) / (x[1] - x[0]);
        r[3] = fma(-r[0], x[0], y[0]);
    } else {
        let mut mbs: VEC = if !completeMethod {
            let k = n / 2;
            let n2 = k + n % 2;
            (0..k).map(|i| (y[n2 + i] - y[i]) / (x[n2 + i] - x[i])).collect()
        } else {
            (0..n).flat_map(|i| (i + 1..n).map(move |j| (y[j] - y[i]) / (x[j] - x[i]))).collect()
        };
        for parte in 0..=wantIntercept as usize {
            if parte == 1 { mbs = (0..n).map(|i| fma(-r[0], x[i], y[i])).collect() }
            mbs = sort_e_VEC(&mbs).context(falla)?;
            r[3 * parte] = NUMquantile(&mbs, 0.5);
            r[3 * parte + 1] = NUMquantile(&mbs, oneTailedUnconfidence);
            r[3 * parte + 2] = NUMquantile(&mbs, 1.0 - oneTailedUnconfidence);
        }
    }
    Ok(r)
}
/// (pendiente, intercepto)
pub fn NUMfitLine_theil(x: &[f64], y: &[f64], completeMethod: bool) -> R<(f64, f64)> {
    if x.len() != y.len() { return throw("NUMfitLine_theil: the sizes of the two vectors should be equal.\nNo line fit (Theil's method).") }
    let r = NUMfitLine_theil_preallocated(x, y, true, 0.025, completeMethod).context(|| "No line fit (Theil's method).".into())?;
    Ok((r[0], r[3]))
}
pub fn NUMfitLine_LS(x: &[f64], y: &[f64]) -> R<(f64, f64)> {
    if x.len() != y.len() { return throw("NUMfitLine_LS: the sizes of the two vectors should be equal.") }
    let n = x.len() as f64;
    let xsum = NUMsum(x);
    let xmean = xsum / n;
    let (mut variance, mut m) = (l(0.0), l(0.0));
    for i in 0..x.len() {
        let t = x[i] - xmean;
        variance += l(t * t);
        m += l(t * y[i]);
    }
    m /= variance;
    Ok((m.f64(), ((l(NUMsum(y)) - m * l(xsum)) / l(n)).f64()))
}
/// 1: mínimos cuadrados; 3: Theil completo; otro: Theil incompleto.
pub fn NUMlineFit(x: &[f64], y: &[f64], method: i64) -> R<(f64, f64)> {
    match method { 1 => NUMfitLine_LS(x, y), 3 => NUMfitLine_theil(x, y, true), _ => NUMfitLine_theil(x, y, false) }
}

// ---- predicción lineal
pub fn VECrc_from_lpc(lpc: &[f64]) -> R<VEC> {
    let mut a = lpc.to_vec();
    let mut rc = vec![0.0; lpc.len()];
    for m in (1..=lpc.len()).rev() {
        let k = a[m - 1];
        rc[m - 1] = k;
        if !(fabs(k) <= 1.0) { return throw(format!("Relection coefficient [{m}] larger than 1.")) }
        let b = a[..m].to_vec();
        for i in 1..m { a[i - 1] = fma(-k, b[m - i - 1], b[i - 1]) / fma(-k, k, 1.0) }
    }
    Ok(rc)
}
fn VEClpc_from_rc(rc: &[f64]) -> VEC {
    let mut lpc = rc.to_vec();
    for j in 2..=lpc.len() {
        for k in 1..=j / 2 {
            let at = fma(rc[j - 1], lpc[j - k - 1], lpc[k - 1]);
            lpc[j - k - 1] = fma(rc[j - 1], lpc[k - 1], lpc[j - k - 1]);
            lpc[k - 1] = at;
        }
    }
    lpc
}
pub fn VECarea_from_rc(rc: &[f64]) -> VEC {
    let mut area = vec![0.0; rc.len()];
    let mut s = l(0.0001);
    for i in (0..rc.len()).rev() { s *= l((1.0 + rc[i]) / (1.0 - rc[i])); area[i] = s.f64() }
    area
}
pub fn VECrc_from_area(area: &[f64]) -> VEC {
    (0..area.len()).map(|j| { let ar = area.get(j + 1).copied().unwrap_or(0.0001) / area[j]; (1.0 - ar) / (1.0 + ar) }).collect()
}
pub fn VEClpc_from_area(area: &[f64]) -> VEC { VEClpc_from_rc(&VECrc_from_area(area)) }
pub fn VECarea_from_lpc(lpc: &[f64]) -> R<VEC> { Ok(VECarea_from_rc(&VECrc_from_lpc(lpc)?)) }

pub fn NUMfixIndicesInRange(lowerLimit: i64, upperLimit: i64, lowIndex: &mut i64, highIndex: &mut i64) -> R<()> {
    if lowerLimit > upperLimit { return throw("The lower limit should not exceed the upper limit.") }
    if *highIndex < *lowIndex {
        *lowIndex = lowerLimit;
        *highIndex = upperLimit;
    } else if *highIndex == *lowIndex {
        if !(*lowIndex >= lowerLimit && *highIndex <= upperLimit) { return throw("Both lower and upper indices are out of range.") }
    } else {
        if !(*lowIndex < upperLimit && *highIndex > lowerLimit) { return throw("Both lower and upper indices are out of range.") }
        *lowIndex = (*lowIndex).max(lowerLimit);
        *highIndex = (*highIndex).min(upperLimit);
    }
    Ok(())
}
#[derive(Clone, Copy, Debug)]
pub struct Entropias { pub h: f64, pub hx: f64, pub hy: f64, pub hygx: f64, pub hxgy: f64, pub uygx: f64, pub uxgy: f64, pub uxy: f64 }
pub fn NUMgetEntropies(m: &MAT) -> R<Entropias> {
    let mut totalSum = l(0.0);
    for v in &m.cells {
        if !(*v >= 0.0) { return throw("Matrix elements should not be negative.") }
        totalSum += l(*v);
    }
    let u = undefined;
    if !(totalSum > 0.0) { return Ok(Entropias { h: u, hx: u, hy: u, hygx: u, hxgy: u, uygx: u, uxgy: u, uxy: u }) }
    let entropia = |valores: &mut dyn Iterator<Item = f64>| {
        let mut h = l(0.0);
        for v in valores { if v > 0.0 { let p = v / totalSum.f64(); h -= l(p * NUMlog2(p)) } }
        h.f64()
    };
    let hy = entropia(&mut rowSums_VEC(m).into_iter());
    let hx = entropia(&mut columnSums_VEC(m).into_iter());
    let h = entropia(&mut m.cells.iter().copied());
    let (hygx, hxgy) = (h - hx, h - hy);
    Ok(Entropias { h, hx, hy, hygx, hxgy, uygx: (hy - hygx) / hy, uxgy: (hx - hxgy) / hx, uxy: 2.0 * (hx + hy - h) / (hx + hy) })
}
/// p[n] = (a·x + b)·p[n−1] + c·p[n−2], en coeficientes.
pub fn NUMpolynomial_recurrence(pn: &mut [f64], a: f64, b: f64, c: f64, pnm1: &[f64], pnm2: &[f64]) {
    let degree = pn.len() - 1;
    pn[0] = fma(b, pnm1[0], c * pnm2[0]);
    for i in 1..degree - 1 { pn[i] = fma(c, pnm2[i], fma(a, pnm1[i - 1], b * pnm1[i])) }
    pn[degree - 1] = fma(a, pnm1[degree - 2], b * pnm1[degree - 1]);
    pn[degree] = a * pnm1[degree - 1];
}

// ---- dwsys/NUMhuber.cpp
/// (centro, 1.4826 · mediana de las desviaciones). Con `location`, el centro ya está dado.
pub fn NUMmad(x: &[f64], location: Option<f64>) -> R<(f64, f64)> {
    if x.len() == 1 { return Ok((location.unwrap_or(x[0]), undefined)) }
    let mut work = x.to_vec();
    let centro = match location { Some(c) => c, None => { work = sort_e_VEC(&work)?; NUMquantile(&work, 0.5) } };
    let work = sort_e_VEC(&work.iter().map(|v| fabs(v - centro)).collect::<VEC>())?;
    Ok((centro, 1.4826 * NUMquantile(&work, 0.5)))
}
/// Centro y escala robustos (Huber). `scale` dado: no se estima.
pub fn NUMstatistics_huber(x: &[f64], location: Option<f64>, scale: Option<f64>, k_stdev: f64, tol: f64, maximumNumberOfiterations: i64) -> R<(f64, f64)> {
    let theta = fma(2.0, NUMgaussP(k_stdev), -1.0);
    let gauss = NUM1_sqrt2pi * exp(-0.5 * k_stdev * k_stdev);
    let beta = fma(-(2.0 * k_stdev), gauss, fma(k_stdev * k_stdev, 1.0 - theta, theta));
    let (mut centro, mut escala) = NUMmad(x, location)?;
    if escala > 0.0 {
        let degreesOfFreedom = (x.len() - location.is_none() as usize) as f64;
        let (mut iter, mut lejosC, mut lejosE) = (0, false, false);
        let mayor = |a: f64, b: f64| if a < b { b } else { a };
        loop {
            let (centro0, escala0) = (centro, escala);
            let mut work = x.to_vec();
            VECclip_inplace(fma(-k_stdev, escala, centro), &mut work, fma(k_stdev, escala, centro));
            if location.is_none() {
                centro = NUMmean(&work);
                lejosC = fabs(centro - centro0) > mayor(tol * fabs(centro), NUMeps);
            }
            if scale.is_none() {
                work.iter_mut().for_each(|v| *v -= centro);
                escala = sqrt(NUMsum2(&work) / (degreesOfFreedom * beta));
                lejosE = fabs(escala - escala0) > mayor(tol * escala, NUMeps);
            }
            iter += 1;
            if !(iter < maximumNumberOfiterations && (lejosE || lejosC)) { break }
        }
    }
    Ok((location.unwrap_or(centro), scale.unwrap_or(escala)))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    // Propiedades matemáticas de lo que ningún guion alcanza; no es una comparación con Praat.
    fn cerca(a: f64, b: f64) { assert!(fabs(a - b) <= 1e-9 * (1.0 + fabs(b)), "{a} {b}") }
    #[test]
    fn rectas_y_curvas() {
        let x: VEC = (1..=9).map(|i| i as f64).collect();
        let y: VEC = x.iter().map(|x| 2.5 * x - 1.0).collect();
        for metodo in 1..=3 { let (m, b) = NUMlineFit(&x, &y, metodo).unwrap(); cerca(m, 2.5); cerca(b, -1.0) }
        let y2 = NUMcubicSplineInterpolation_getSecondDerivatives(&x, &y, 2.5, 2.5);
        cerca(NUMcubicSplineInterpolation(&x, &y, &y2, 3.3).unwrap(), 7.25);
        cerca(NUMnrbis(|x| (x * x - 2.0, 2.0 * x), 0.0, 2.0), sqrt(2.0));
        cerca(NUMminimize_brent(|x| (x - 0.3) * (x - 0.3), -1.0, 1.0, 1e-9).0, 0.3);
        assert_eq!(newVECmonotoneRegression(&[1.0, 3.0, 2.0, 4.0]), [1.0, 2.5, 2.5, 4.0]);
        let c = MATcosinesTable(6);
        let v = [1.0, -2.0, 0.5, 4.0, 0.0, 3.0];
        for (a, b) in VECinverseCosineTransform(&VECcosineTransform(&v, &c), &c).iter().zip(&v) { cerca(*a, *b) }
        let area = [0.2, 0.7, 0.4, 0.9];
        for (a, b) in VECarea_from_lpc(&VEClpc_from_area(&area)).unwrap().iter().zip(&area) { cerca(*a, *b) }
        assert_eq!(VECsmooth_gaussian(&[1.0, 2.0, 3.0], 0.0).unwrap().len(), 3);
        assert_eq!(NUMgetIntersectionsWithRectangle(-1.0, 0.5, 2.0, 0.5, 0.0, 0.0, 1.0, 1.0).unwrap().len(), 2);
    }
    #[test]
    fn matrices() {
        let a = MAT { nrow: 3, ncol: 3, cells: vec![4.0, 1.0, 0.5, 1.0, 3.0, -0.2, 0.5, -0.2, 2.0] };
        let (v, d) = MAT_getEigenSystemFromSymmetricMatrix(&a, false).unwrap();
        cerca(NUMsum(&d), NUMtrace(&a));
        for i in 1..=3 { for (p, q) in mul_VEC_mv(&a, v.row(i)).iter().zip(v.row(i)) { cerca(*p, d[i - 1] * q) } }
        cerca(d.iter().map(|x| log(*x)).sum(), NUMdeterminant_fromSymmetricMatrix(&a).unwrap());
        let inversa = newMATpseudoInverse(&a, 0.0).unwrap();
        let li = newMATinverse_fromLowerCholeskyInverse(&newMATlowerCholeskyInverse(&a).unwrap());
        for (p, q) in inversa.cells.iter().zip(&li.cells) { cerca(*p, *q) }
        let uno = mul_MAT(&a, &inversa);
        for i in 1..=3 { for j in 1..=3 { cerca(uno[(i, j)], (i == j) as i32 as f64) } }
        let (r1, r2, c, s) = NUMeigencmp22(2.0, 1.0, 3.0);
        cerca(r1 + r2, 5.0); cerca(r1 * r2, 5.0); cerca(c * c + s * s, 1.0); cerca(2.0 * c + s, r1 * c);
        let (giro, resto) = NUMprocrustes(&a, &a, true).unwrap();
        cerca(NUMtrace(&giro), 3.0); cerca(resto.unwrap().1, 1.0);
    }
}

// ---- funciones de NUM2.cpp, NUMcomplex.cpp y NUMsorting.cpp que en Praat no llama nadie
pub fn MATweighRows(x: &mut MAT, y: &[f64]) {
    for (irow, w) in (1..=x.nrow).zip(y) { x.row_mut(irow).iter_mut().for_each(|v| *v *= w) }
}
pub fn MATmultiplyRows_inplace(x: &mut MAT, v: &[f64]) { MATweighRows(x, v) }
/// Praat recorre tantas columnas como filas hay: con más filas que columnas se saldría de la matriz.
pub fn MATmultiplyColumns_inplace(x: &mut MAT, v: &[f64]) -> R<()> {
    if x.nrow > x.ncol { return throw("The matrix should not have more rows than columns.") }
    for icol in 1..=x.nrow { for irow in 1..=x.nrow { x[(irow, icol)] *= v[icol - 1] } }
    Ok(())
}
/// (min_re, max_re, min_im, max_im). Tal cual: compara siempre con el elemento 11, así que con menos de 11
/// elementos Praat lee memoria ajena (aquí, un error) si llega a entrar en el bucle.
pub fn NUMextrema_COMPVEC(v: &[crate::numcomplex::dcomplex]) -> R<(f64, f64, f64, f64)> {
    let ndiv2 = v.len() / 2;
    let start = if v.len() & 1 == 1 { 2 } else { 1 };
    if v.is_empty() || (start <= ndiv2 && v.len() < 11) { return throw("The vector should have at least 11 elements.") }
    let extremos = |parte: fn(&crate::numcomplex::dcomplex) -> f64| {
        let mut max = parte(&v[0]);
        let mut min = max;
        for i in start..=ndiv2 {
            let (i2, i1) = (2 * i, 2 * i - 1);
            let x = parte(&v[i1 - 1]);
            if parte(&v[10]) >= parte(&v[i2 - 1]) && x > max { max = x }
            if parte(&v[10]) <= parte(&v[i2 - 1]) && x < min { min = x }
        }
        (min, max)
    };
    let (a, b) = extremos(|z| z.re);
    let (c, d) = extremos(|z| z.im);
    Ok((a, b, c, d))
}
/// La fila `irow` de la matriz va a parar a la posición `index [irow]` del orden de la columna (tal cual:
/// es la permutación inversa de la que ordenaría las filas).
pub fn sortRows_INTMAT(mat: &[Vec<i64>], icol: i64) -> R<Vec<Vec<i64>>> {
    (|| {
        let ncol = mat.first().map_or(0, Vec::len) as i64;
        if !(icol > 0 && icol <= ncol) { return throw("The column index is not valid.") }
        let colvals: Vec<i64> = mat.iter().map(|f| f[icol as usize - 1]).collect();
        let mut result = mat.to_vec();
        for (fila, i) in mat.iter().zip(newINTVECindex_INTVEC(&colvals)) { result[i as usize - 1] = fila.clone() }
        Ok(result)
    })().context(|| "Matrix not sorted.".into())
}

// Las rutinas LPC antiguas. En Praat están dentro de `#if 0` (NUM2.cpp:2080): no se compilan ni las llama nadie.
// Los vectores llevan el tamaño en el corte; en C++ cuentan desde 1.

pub fn NUMlpc_lpc_to_rc(lpc: &[f64]) -> R<Vec<f64>> {
    let p = lpc.len();
    let mut a = lpc.to_vec();
    let mut rc = vec![0.0; p];
    for m in (1..=p).rev() {
        let k = a[m - 1];
        rc[m - 1] = k;
        if !(fabs(k) <= 1.0) { return throw(format!("Relection coefficient [{m}] larger than 1.")) }
        let b = a.clone();
        for i in 1..m { a[i - 1] = (b[i - 1] - k * b[m - i - 1]) / (1.0 - k * k) }
    }
    Ok(rc)
}
pub fn NUMlpc_rc_to_area2(rc: &[f64]) -> Vec<f64> {
    let mut s = 0.0001; // 1.0 cm^2 en la glotis
    let mut area = vec![0.0; rc.len()];
    for i in (0..rc.len()).rev() {
        s *= (1.0 + rc[i]) / (1.0 - rc[i]);
        area[i] = s;
    }
    area
}
/// `area` tiene n+1 elementos.
pub fn NUMlpc_area_to_lpc2(area: &[f64]) -> Vec<f64> {
    let n = area.len().saturating_sub(1);
    let mut rc = vec![0.0; n];
    for j in (0..n).rev() {
        let ar = area[j + 1] / area[j];
        rc[j] = (1.0 - ar) / (1.0 + ar);
    }
    // LPTRAN va de la boca a los labios
    let mut lpc: Vec<f64> = rc.iter().rev().copied().collect();
    for j in 2..=n {
        let q = rc[j - 1];
        for k in 1..=j / 2 {
            let at = lpc[k - 1] + q * lpc[j - k - 1];
            lpc[j - k - 1] += q * lpc[k - 1];
            lpc[k - 1] = at;
        }
    }
    lpc
}
/// «klopt nog niet» (todavía no cuadra), dice el original.
pub fn NUMlpc_lpc_to_rc2(lpc: &[f64]) -> Vec<f64> {
    let m = lpc.len();
    let mut rc = lpc.to_vec();
    for j in 2..=m {
        let jb = m + 1 - j;
        let rct = rc[jb];
        let d = 1.0 - rct * rct;
        for k in 0..(jb + 1) / 2 { rc[k] *= (1.0 - rct) / d }
    }
    rc
}
/// El área [1] está en los labios: de m coeficientes salen m+1 áreas.
pub fn NUMlpc_rc_to_area(rc: &[f64]) -> Vec<f64> {
    let m = rc.len();
    let mut area = vec![0.0; m + 1];
    area[m] = 0.0001; // 1.0 cm^2
    for j in 1..=m {
        let ar = (1.0 - rc[m - j]) / (1.0 + rc[m - j]);
        area[m - j] = area[m + 1 - j] / ar;
    }
    area
}
/// De m áreas salen m-1 coeficientes de reflexión.
pub fn NUMlpc_area_to_rc(area: &[f64]) -> Vec<f64> {
    area.windows(2).map(|x| { let ar = x[1] / x[0]; (1.0 - ar) / (1.0 + ar) }).collect()
}
pub fn NUMlpc_rc_to_lpc(rc: &[f64]) -> Vec<f64> {
    let mut lpc = rc.to_vec();
    for j in 2..=rc.len() {
        for k in 1..=j / 2 {
            let at = lpc[k - 1] + rc[j - 1] * lpc[j - k - 1];
            lpc[j - k - 1] += rc[j - 1] * lpc[k - 1];
            lpc[k - 1] = at;
        }
    }
    lpc
}
/// De m áreas, m-1 coeficientes del predictor.
pub fn NUMlpc_area_to_lpc(area: &[f64]) -> Vec<f64> { NUMlpc_rc_to_lpc(&NUMlpc_area_to_rc(area)) }
pub fn NUMlpc_lpc_to_area(lpc: &[f64]) -> R<Vec<f64>> { Ok(NUMlpc_rc_to_area(&NUMlpc_lpc_to_rc(lpc)?)) }

#[cfg(test)]
mod pruebas_lpc_antiguas {
    use super::*;
    fn cerca(a: &[f64], b: &[f64]) {
        assert_eq!(a.len(), b.len(), "{a:?} {b:?}");
        for (x, y) in a.iter().zip(b) { assert!((x - y).abs() < 1e-15, "{a:?} {b:?}") }
    }
    #[test]
    fn ida_y_vuelta() {
        // a mano: rc (0.5, -0.25, 0.125) da lpc = (0.34375, -0.203125, 0.125)
        let rc = [0.5, -0.25, 0.125];
        let lpc = NUMlpc_rc_to_lpc(&rc);
        cerca(&lpc, &[0.34375, -0.203125, 0.125]);
        cerca(&NUMlpc_lpc_to_rc(&lpc).unwrap(), &rc);
        let area = NUMlpc_lpc_to_area(&lpc).unwrap();
        assert_eq!(area.len(), 4);
        cerca(&NUMlpc_area_to_rc(&area), &rc);
        cerca(&NUMlpc_area_to_lpc(&area), &lpc);
        // rc_to_area2 usa el cociente contrario y no guarda el área 0.0001
        cerca(&NUMlpc_rc_to_area2(&[0.5]), &[0.0003]);
        // area_to_lpc2: con un solo tubo, rc = (1 - 3) / (1 + 3)
        cerca(&NUMlpc_area_to_lpc2(&[1.0, 3.0]), &[-0.5]);
        // lpc_to_rc2: m = 2, rct = rc[2] = 0.5, solo cambia el primero: 0.3 * 0.5 / 0.75
        cerca(&NUMlpc_lpc_to_rc2(&[0.3, 0.5]), &[0.2, 0.5]);
        assert_eq!(NUMlpc_lpc_to_rc(&[0.0, 2.0]).unwrap_err().0, "Relection coefficient [2] larger than 1.");
    }
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    use crate::numcomplex::dcomplex;
    #[test]
    fn filas_columnas_extremos_y_orden() {
        let mut m = MAT::zero(2, 3);
        for i in 1..=2 { for j in 1..=3 { m[(i, j)] = (10 * i + j) as f64 } }
        let mut a = m.clone();
        MATweighRows(&mut a, &[2.0, 3.0]);
        assert_eq!((a[(1, 3)], a[(2, 1)]), (26.0, 63.0));
        MATmultiplyColumns_inplace(&mut m, &[2.0, 3.0, 5.0]).unwrap();
        assert_eq!((m[(1, 1)], m[(2, 2)], m[(1, 3)]), (22.0, 66.0, 13.0));
        let v: Vec<dcomplex> = (1..=12).map(|i| dcomplex(i as f64, -(i as f64))).collect();
        // v[11] = 11: en las dos partes solo cuentan las parejas con i2 <= 10
        assert_eq!(NUMextrema_COMPVEC(&v).unwrap(), (1.0, 9.0, -9.0, -1.0));
        assert!(NUMextrema_COMPVEC(&v[..4]).is_err());
        let t = vec![vec![3, 30], vec![1, 10], vec![2, 20]];
        assert_eq!(sortRows_INTMAT(&t, 1).unwrap(), vec![vec![2, 20], vec![3, 30], vec![1, 10]]);
        assert!(sortRows_INTMAT(&t, 3).is_err());
    }
}
