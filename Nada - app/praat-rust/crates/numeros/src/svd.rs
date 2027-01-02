// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/SVD.cpp (David Weenink), sin la parte de objetos, y lo de dwsys/MAT_numerics.cpp que hace falta para NUM2.cpp.
use crate::cmath::*;
use crate::lapack;
use crate::largo::{pairwise, Largo};
use crate::mat::*;
use crate::num::*;
use crate::numspecfunc::NUMfpp_eps;
use crate::vec::*;
use praat_melder::{throw, Context, R};

/// Siempre con al menos tantas filas como columnas; si no, se guarda la traspuesta.
#[derive(Clone, Debug)]
pub struct SVD { pub tolerance: f64, pub isTransposed: bool, pub numberOfRows: usize, pub numberOfColumns: usize, pub u: MAT, pub v: MAT, pub d: VEC }

/// `SVD_create` y `SVD_init`: vacía, con al menos tantas filas como columnas.
pub fn SVD_create(numberOfRows: usize, numberOfColumns: usize) -> SVD {
    let isTransposed = numberOfRows < numberOfColumns;
    let (nr, nc) = if isTransposed { (numberOfColumns, numberOfRows) } else { (numberOfRows, numberOfColumns) };
    SVD { tolerance: NUMfpp_eps * nr as f64, isTransposed, numberOfRows: nr, numberOfColumns: nc, u: MAT::zero(nr, nc), v: MAT::zero(nc, nc), d: vec![0.0; nc] }
}
pub fn SVD_createFromGeneralMatrix(m: &MAT) -> R<SVD> {
    let mut me = SVD_create(m.nrow, m.ncol);
    me.u = if me.isTransposed { transpose_MAT(m) } else { m.clone() };
    SVD_compute(&mut me).context(|| "SVD not created from general matrix.".into())?;
    Ok(me)
}
/// Otra matriz del mismo tamaño en la descomposición que ya hay.
pub fn SVD_update(me: &mut SVD, m: &MAT) -> R<()> {
    let (nr, nc) = if me.isTransposed { (me.numberOfColumns, me.numberOfRows) } else { (me.numberOfRows, me.numberOfColumns) };
    assert!(m.nrow == nr && m.ncol == nc);
    me.u = if me.isTransposed { transpose_MAT(m) } else { m.clone() };
    SVD_compute(me)
}
pub fn SVD_setTolerance(me: &mut SVD, tolerance: f64) { me.tolerance = tolerance }
pub fn SVD_getTolerance(me: &SVD) -> f64 { me.tolerance }
/// El contenido queda sin definir (aquí, ceros) hasta el `SVD_update` siguiente.
pub fn SVD_resizeWithinOldBounds(me: &mut SVD, nrowmax: usize, ncolmax: usize, nrownew: usize, ncolnew: usize) -> R<()> {
    if nrowmax < ncolmax { return throw("The number of rows should not be less than the number of columns.") }
    if !(nrownew <= nrowmax && ncolnew <= ncolmax) { return throw("The new size must fit within the old size.") }
    me.numberOfRows = nrownew;
    me.numberOfColumns = ncolnew;
    me.u = MAT::zero(nrownew, ncolnew);
    me.v = MAT::zero(ncolnew, ncolnew);
    me.d.resize(ncolnew, 0.0);
    Ok(())
}
/// Valores singulares de mayor a menor, con sus vectores (dgesvd ya los da así).
pub fn SVD_sort(me: &mut SVD) {
    let thee = me.clone();
    let index = crate::sort::newINTVECindex(&me.d);
    for j in 0..me.numberOfColumns {
        let from = index[me.numberOfColumns - 1 - j] as usize;
        me.d[j] = thee.d[from - 1];
        for i in 1..=me.numberOfRows { me.u[(i, j + 1)] = thee.u[(i, from)] }
        for i in 1..=me.numberOfColumns { me.v[(i, j + 1)] = thee.v[(i, from)] }
    }
}
pub fn SVD_compute(me: &mut SVD) -> R<()> {
    let nc = me.numberOfColumns as i64;
    let info = lapack::dgesvd_so(nc, me.numberOfRows as i64, &mut me.u.cells, nc, &mut me.d, &mut me.v.cells, nc);
    if info != 0 { return throw(format!("NUMlapack_dgesvd_ returns error {info}.\nSVD: SVD could not be computed.")) }
    me.v = transpose_MAT(&me.v);
    Ok(())
}
/// V·D²·Vᵀ o V·D⁻²·Vᵀ
pub fn SVD_getSquared(me: &SVD, inverse: bool) -> MAT {
    let n = me.numberOfColumns;
    let mut m = MAT::zero(n, n);
    for i in 1..=n {
        for j in i..=n {
            let mut val = Largo::from(0.0);
            for k in 1..=n {
                let d = me.d[k - 1];
                if d > 0.0 {
                    let dsq = Largo::from(d * d);
                    let factor = if inverse { Largo::from(1.0) / dsq } else { dsq };
                    val += Largo::from(me.v[(i, k)] * me.v[(j, k)]) * factor;
                }
            }
            m[(i, j)] = val.f64();
            m[(j, i)] = val.f64();
        }
    }
    m
}
pub fn SVD_solve(me: &SVD, b: &[f64]) -> R<VEC> {
    let n = me.numberOfColumns;
    if b.len() != if me.isTransposed { n } else { me.numberOfRows } { return throw("SVD: not solved.") }
    let reparte = |m: &MAT| -> VEC { (1..=n).map(|j| if me.d[j - 1] > 0.0 { inner(columna(m, j), b.into()) / me.d[j - 1] } else { 0.0 }).collect() };
    if !me.isTransposed { return Ok(mul_VEC_mv(&me.v, &reparte(&me.u))) }
    let work = reparte(&me.v);
    // Praat solo rellena los primeros `numberOfColumns` elementos (los demás quedan en 0), tal cual.
    let mut result = vec![0.0; me.numberOfRows];
    for i in 1..=n { result[i - 1] = NUMinner(me.u.row(i), &work) }
    Ok(result)
}
pub fn SVD_getSumOfSingularValues(me: &SVD, from: i64, to: i64) -> R<f64> {
    let (from, to) = (if from == 0 { 1 } else { from }, if to == 0 { me.numberOfColumns as i64 } else { to });
    if !(from > 0 && from <= to && to <= me.numberOfColumns as i64) { return throw(format!("The range should be within [1,{}].", me.numberOfColumns)) }
    Ok(NUMsum(&me.d[from as usize - 1..to as usize]))
}
pub fn SVD_getSumOfSingularValuesAsFractionOfTotal(me: &SVD, from: i64, to: i64) -> R<f64> {
    Ok(SVD_getSumOfSingularValues(me, from, to)? / SVD_getSumOfSingularValues(me, 1, me.numberOfColumns as i64)?)
}
pub fn SVD_getMinimumNumberOfSingularValues(me: &SVD, fractionOfSumOfSingularValues: f64) -> R<i64> {
    let criterion = SVD_getSumOfSingularValues(me, 1, me.numberOfColumns as i64)? * fractionOfSumOfSingularValues;
    let (mut j, mut sum) = (1, Largo::from(me.d[0]));
    while sum < criterion && j < me.numberOfColumns { sum += Largo::from(me.d[j]); j += 1 }
    Ok(j as i64)
}
pub fn SVD_getConditionNumber(me: &SVD) -> f64 { let ultimo = me.d[me.numberOfColumns - 1]; if ultimo > 0.0 { me.d[0] / ultimo } else { undefined } }
pub fn SVD_zeroSmallSingularValues(me: &mut SVD, tolerance: f64) -> i64 {
    let tolerance = if tolerance == 0.0 { me.tolerance } else { tolerance };
    let dmax = me.d.first().copied().unwrap_or(0.0);
    let mut n = 0;
    for d in me.d.iter_mut().skip(1) { if *d < dmax * tolerance { *d = 0.0; n += 1 } }
    n
}
pub fn SVD_getRank(me: &SVD) -> i64 { 1 + me.d.iter().skip(1).filter(|d| **d >= me.d[0] * me.tolerance).count() as i64 }
pub fn SVD_synthesize(me: &SVD, sv_from: i64, sv_to: i64) -> R<MAT> {
    let sv_to = if sv_to == 0 { me.numberOfColumns as i64 } else { sv_to };
    if !(sv_from > 0 && sv_from <= sv_to && sv_to <= me.numberOfColumns as i64) {
        return throw(format!("Indices must be in range [1, {}].\nSVD: no synthesis.", me.numberOfColumns));
    }
    let (nrow, ncol) = if me.isTransposed { (me.numberOfColumns, me.numberOfRows) } else { (me.numberOfRows, me.numberOfColumns) };
    let mut result = MAT::zero(nrow, ncol);
    for k in sv_from as usize..=sv_to as usize {
        // Con la matriz sin trasponer, Praat toma la fila de V, no la columna; tal cual.
        let outer = if me.isTransposed { outer_MAT(&columna(&me.v, k).vec(), &columna(&me.u, k).vec()) } else { outer_MAT(&columna(&me.u, k).vec(), me.v.row(k)) };
        for (r, o) in result.cells.iter_mut().zip(&outer.cells) { *r = fma(*o, me.d[k - 1], *r) }
    }
    Ok(result)
}
pub fn SVD_getShrinkageParameter(me: &SVD, effectiveDegreesOfFreedom: f64) -> f64 {
    if effectiveDegreesOfFreedom >= SVD_getRank(me) as f64 { return 0.0 }
    if effectiveDegreesOfFreedom <= 0.0 { return 1.0e38 }
    if me.isTransposed { return undefined }
    let mut lambda = (me.numberOfColumns as f64 - effectiveDegreesOfFreedom) / effectiveDegreesOfFreedom;
    loop {
        let (mut f, mut df) = (Largo::from(-effectiveDegreesOfFreedom), Largo::from(0.0));
        for d in &me.d {
            let dsq = Largo::from(d * d);
            let dsqpl = dsq + Largo::from(lambda);
            f += dsq / dsqpl;
            df += dsq / (dsqpl * dsqpl);
        }
        let lambda_new = lambda + (f / df).f64();
        let diff = fabs(lambda - lambda_new);
        lambda = lambda_new;
        if !(diff > 1e-6) { return lambda }
    }
}
pub fn SVD_getEffectiveDegreesOfFreedom(me: &SVD, shrinkageParameter: f64) -> f64 {
    let mut edf = Largo::from(0.0);
    for d in &me.d { let dsq = Largo::from(d * d); edf += dsq / (dsq + Largo::from(shrinkageParameter)) }
    edf.f64()
}

/// Vectores propios en las filas, y valores propios. Con `sortAscending` falso, de mayor a menor.
pub fn MAT_getEigenSystemFromSymmetricMatrix(a: &MAT, sortAscending: bool) -> R<(MAT, VEC)> {
    let n = a.ncol;
    assert_eq!(a.nrow, n);
    let (mut vectors, mut values) = (a.clone(), vec![0.0; n]);
    let info = lapack::dsyev('V', 'U', n as i64, &mut vectors.cells, n.max(1) as i64, &mut values);
    if info != 0 { return throw(format!("NUMlapack_dsyev code = {info}).")) }
    if !sortAscending {
        values.reverse();
        for i in 1..=n / 2 { for j in 1..=n { vectors.cells.swap((i - 1) * n + j - 1, (n - i) * n + j - 1) } }
    }
    Ok((vectors, values))
}
pub fn MAT_asPrincipalComponents(m: &MAT, numberOfComponents: usize) -> R<MAT> {
    let svd = SVD_createFromGeneralMatrix(m)?;
    let mut v = MAT::zero(m.ncol, numberOfComponents);
    for i in 1..=m.ncol { v.row_mut(i).copy_from_slice(&svd.v.row(i)[..numberOfComponents]) }
    Ok(mul_MAT(m, &v))
}
pub fn MAT_createKacSylvester(dimension: usize) -> MAT {
    let mut m = MAT::zero(dimension, dimension);
    for i in 1..dimension { m[(i, i + 1)] = (dimension - i) as f64; m[(i + 1, i)] = i as f64 }
    m
}
pub fn newMATpseudoInverse(mat: &MAT, tolerance: f64) -> R<MAT> {
    let mut me = SVD_createFromGeneralMatrix(mat)?;
    SVD_zeroSmallSingularValues(&mut me, tolerance);
    // Con menos filas que columnas, Praat lee fuera de V.
    if me.isTransposed { return throw("The number of rows should not be less than the number of columns.") }
    let mut t = MAT::zero(mat.ncol, mat.nrow);
    for r in 1..=t.nrow {
        for c in 1..=t.ncol {
            t[(r, c)] = pairwise(mat.ncol, |k| Largo::from(if me.d[k - 1] == 0.0 { 0.0 } else { me.v[(r, k)] * me.u[(c, k)] / me.d[k - 1] })).f64();
        }
    }
    Ok(t)
}

#[cfg(test)]
mod pruebas_svd {
    use super::*;
    #[test]
    fn crea_actualiza_y_ordena() {
        let mut m = MAT::zero(3, 2);
        m[(1, 1)] = 2.0;
        m[(2, 2)] = 5.0;
        let mut s = SVD_create(3, 2);
        SVD_update(&mut s, &m).unwrap();
        assert!((s.d[0] - 5.0).abs() < 1e-12 && (s.d[1] - 2.0).abs() < 1e-12);
        SVD_setTolerance(&mut s, 0.5);
        assert_eq!((SVD_getTolerance(&s), SVD_getRank(&s)), (0.5, 1));
        s.d.swap(0, 1);
        for i in 1..=3 { s.u.cells.swap((i - 1) * 2, (i - 1) * 2 + 1) }
        SVD_sort(&mut s);
        assert!(s.d[0] > s.d[1] && s.u[(2, 1)].abs() > 0.9);
        SVD_resizeWithinOldBounds(&mut s, 3, 2, 2, 2).unwrap();
        assert_eq!((s.numberOfRows, s.numberOfColumns, s.d.len()), (2, 2, 2));
        assert!(SVD_resizeWithinOldBounds(&mut s, 2, 3, 2, 2).is_err());
    }
}
