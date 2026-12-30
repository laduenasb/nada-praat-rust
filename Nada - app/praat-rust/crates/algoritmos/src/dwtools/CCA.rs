// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/CCA.cpp y dwtools/CCA_and_Correlation.cpp (David Weenink 1993-2022).
use crate::comun::*;
use crate::dwsys::{Eigen::*, SVD::GSVD_create};
use crate::dwtools::{Correlation::*, TableOfReal_extensions::*};
use crate::stat::*;
use praat_numeros::{svd::*, *};
use praat_objetos::clases::{Correlation, Strings, TableOfReal, CCA, SSCP};

fn cadenas(v: &[Option<String>]) -> Option<Box<Strings>> { Some(Box::new(Strings { numberOfStrings: v.len() as integer, strings: v.to_vec(), ..Default::default() })) }
pub fn CCA_create(numberOfCoefficients: integer, ny: integer, nx: integer) -> CCA {
    CCA { numberOfCoefficients, yLabels: Some(Box::default()), xLabels: Some(Box::default()), y: Some(Box::new(Eigen_create(numberOfCoefficients, ny))), x: Some(Box::new(Eigen_create(numberOfCoefficients, nx))), ..Default::default() }
}
type E = praat_objetos::clases::Eigen;
fn y(me: &CCA) -> &E { me.y.as_ref().expect("CCA sin y") }
fn x(me: &CCA) -> &E { me.x.as_ref().expect("CCA sin x") }
/// `x_or_y`: 1 = y, 2 = x.
pub fn CCA_getEigenvectorElement(me: &CCA, x_or_y: integer, ivec: integer, element: integer) -> f64 { Eigen_getEigenvectorElement(if x_or_y == 1 { y(me) } else { x(me) }, ivec, element) }
/// Praat suma en los vectores de y hasta el número de independientes y en los de x hasta el de dependientes (están cambiados);
/// en y se sale de las matrices si hay más independientes que dependientes. Aquí se suma hasta donde hay datos.
pub fn TableOfReal_to_CCA(me: &TableOfReal, numberOfDependents: integer) -> R<CCA> {
    (|| {
        let n = me.numberOfRows;
        let nc = me.numberOfColumns;
        let ni = nc - numberOfDependents;
        require(numberOfDependents >= 1 && numberOfDependents < nc, || "Number of dependents not correct.".into())?;
        require(numberOfDependents <= ni, || format!("The number of dependents ({numberOfDependents}) should not exceed the number of independents ({ni})."))?;
        require(n >= ni, || format!("The number of observations ({n}) should be at least the number of independents ({ni})."))?;
        require(NUMdefined(&me.data.cells), || "At least one of the table's elements is undefined.".into())?;
        let mut uy = columnas(&me.data, 1, numberOfDependents);
        let mut ux = columnas(&me.data, numberOfDependents + 1, nc);
        require(NUMnorm_MAT(&uy, 2.0) > 0.0 && NUMnorm_MAT(&ux, 2.0) > 0.0, || "One of the parts of the table contains only zeros.".into())?;
        centreEachColumn_MAT_inout(&mut uy);
        centreEachColumn_MAT_inout(&mut ux);
        let mut svdy = SVD_createFromGeneralMatrix(&uy)?;
        let mut svdx = SVD_createFromGeneralMatrix(&ux)?;
        let zy = SVD_zeroSmallSingularValues(&mut svdy, 0.0);
        let zx = SVD_zeroSmallSingularValues(&mut svdx, 0.0);
        let mut svdc = SVD_createFromGeneralMatrix(&mul_fast_MAT(&transpose_MAT(&svdx.u), &svdy.u))?;
        let zc = SVD_zeroSmallSingularValues(&mut svdc, 0.0);
        let coef = numberOfDependents - zc;
        let mut thee = CCA_create(coef, numberOfDependents, ni);
        thee.yLabels = cadenas(part(&me.columnLabels, 1, numberOfDependents));
        thee.xLabels = cadenas(part(&me.columnLabels, numberOfDependents + 1, nc));
        thee.numberOfObservations = n;
        let mut ey = thee.y.take().unwrap();
        let mut ex = thee.x.take().unwrap();
        for c in 1..=coef as usize {
            let ccc = svdc.d[c - 1];
            ey.eigenvalues[c - 1] = ccc * ccc;
            ex.eigenvalues[c - 1] = ccc * ccc;
            for i in 1..=numberOfDependents as usize {
                let mut t = Largo::from(0.0);
                for q in 1..=(ni - zy).min(numberOfDependents) as usize { t += Largo::from(svdc.v[(q, c)] * svdy.v[(i, q)] / svdy.d[q - 1]) }
                ey.eigenvectors[(c, i)] = t.into();
            }
            for i in 1..=ni as usize {
                let mut t = Largo::from(0.0);
                for q in 1..=(numberOfDependents - zx) as usize { t += Largo::from(svdc.u[(q, c)] * svdx.v[(i, q)] / svdx.d[q - 1]) }
                ex.eigenvectors[(c, i)] = t.into();
            }
        }
        MATnormalizeRows_inplace(&mut ey.eigenvectors, 2.0, 1.0);
        MATnormalizeRows_inplace(&mut ex.eigenvectors, 2.0, 1.0);
        thee.y = Some(ey);
        thee.x = Some(ex);
        Ok(thee)
    })().context(|| format!("{}: CCA not created.", messageName(me)))
}
/// Praat toma las columnas 1..nx con los vectores de y, y las siguientes ny con los de x; solo es lo esperado si nx = ny (si no, se detiene).
pub fn CCA_TableOfReal_scores(me: &CCA, thee: &TableOfReal, mut numberOfFactors: integer) -> R<TableOfReal> {
    (|| {
        let (nx, ny) = (x(me).dimension, y(me).dimension);
        require(ny + nx == thee.numberOfColumns, || format!("The number of columns in the table ({}) should agree with the dimensions of the CCA object (ny + nx = {ny} + {nx}).", thee.numberOfColumns))?;
        if numberOfFactors == 0 { numberOfFactors = me.numberOfCoefficients }
        let nf = numberOfFactors;
        require(nf > 0 && nf <= me.numberOfCoefficients, || format!("The number of factors should be in interval [1, {}].", me.numberOfCoefficients))?;
        require(nx == ny, || "Praat stops here if the numbers of dependents and independents differ.".into())?;
        let mut him = TableOfReal_create(thee.numberOfRows, 2 * nf)?;
        him.rowLabels = thee.rowLabels.clone();
        let a = mul_MAT(&columnas(&thee.data, 1, nx), &transpose_MAT(&banda(&y(me).eigenvectors, 1, nf)));
        let b = mul_MAT(&columnas(&thee.data, nx + 1, nx + ny), &transpose_MAT(&banda(&x(me).eigenvectors, 1, nf)));
        for i in 1..=him.data.nrow { him.data.row_mut(i).copy_from_slice(&[a.row(i), b.row(i)].concat()) }
        TableOfReal_setSequentialColumnLabels(&mut him, 1, nf, "y_", 1, 1)?;
        TableOfReal_setSequentialColumnLabels(&mut him, nf + 1, 2 * nf, "x_", 1, 1)?;
        Ok(him)
    })().context(|| format!("{}: no TableOfReal with scores created.", messageName(me)))
}
pub fn CCA_TableOfReal_predict(me: &CCA, thee: &TableOfReal, mut from: integer) -> R<TableOfReal> {
    (|| {
        let (ny, nx) = (y(me).dimension, x(me).dimension);
        require(ny == y(me).numberOfEigenvalues, || "There are not enough correlations present for prediction.".into())?;
        if from == 0 { from = 1 }
        require(from > 0 && thee.numberOfColumns - from + 1 == nx, || format!("The number of columns to analyze should be equal to {nx}."))?;
        let mut him = TableOfReal_deMAT(mul_MAT(&columnas(&thee.data, from, thee.numberOfColumns), &transpose_MAT(&x(me).eigenvectors)))?;
        him.rowLabels = thee.rowLabels.clone();
        for i in 1..=him.data.nrow {
            let buf = him.data.row(i).to_vec();
            for j in 1..=ny as usize {
                let mut t = Largo::from(0.0);
                for k in 1..=ny as usize { t += Largo::from(y(me).eigenvalues[k - 1].sqrt() * y(me).eigenvectors[(k, j)] * buf[k - 1]) }
                him.data[(i, j)] = t.into();
            }
        }
        Ok(him)
    })().context(|| format!("{}: no predictions created.", messageName(me)))
}
pub fn CCA_TableOfReal_factorLoadings(me: &CCA, thee: &TableOfReal) -> R<TableOfReal> { TableOfReal_to_Correlation(thee).and_then(|c| CCA_Correlation_factorLoadings(me, &c)).context(|| format!("{}: no factor loadings created.", messageName(me))) }
pub fn CCA_getCorrelationCoefficient(me: &CCA, index: integer) -> f64 { if index < 1 || index > me.numberOfCoefficients { undefined } else { y(me).eigenvalues[index as usize - 1].sqrt() } }
/// (probabilidad, chi cuadrado, grados de libertad)
pub fn CCA_getZeroCorrelationProbability(me: &CCA, i: integer) -> (f64, f64, f64) {
    if i < 1 || i > y(me).numberOfEigenvalues { return (undefined, undefined, undefined) }
    let (ny, nx) = (y(me).dimension, x(me).dimension);
    let mut lambda = 1.0;
    for e in &y(me).eigenvalues[i as usize - 1..] { lambda *= 1.0 - e }
    let df = ((ny - i + 1) * (nx - i + 1)) as f64;
    let chisq = -(me.numberOfObservations as f64 - ((ny + nx) as f64 + 3.0) / 2.0) * log(lambda);
    (NUMchiSquareQ(chisq, df), chisq, df)
}
/// Ninguna orden de Praat la llama.
pub fn SSCP_to_CCA(me: &SSCP, mut ny: integer) -> R<CCA> {
    (|| {
        require(ny > 0 && ny < me.numberOfRows, || "Invalid split.".into())?;
        let mut nx = me.numberOfRows - ny;
        let (mut yof, mut xof) = (1, ny + 1);
        if nx < ny { yof = ny + 1; xof = 1; nx = ny; ny = me.numberOfRows - nx }
        let p = |a: integer, na: integer, b: integer, nb: integer| part_MAT(&me.data, a, a + na - 1, b, b + nb - 1);
        let (mut syy, mut sxx, syx) = (p(yof, ny, yof, ny), p(xof, nx, xof, nx), p(yof, ny, xof, nx));
        for (m, n, s) in [(&mut syy, ny, "Syy"), (&mut sxx, nx, "Sxx")] {
            let info = lapack::dpotf2('L', n, &mut m.cells, n);
            require(info == 0, || format!("The leading minor of order {info} is not positive definite, and the factorization of {s} could not be completed."))?;
        }
        require(lapack::dtrti2('L', 'N', nx, &mut sxx.cells, nx) == 0, || "Error in inverse for Sxx.".into())?;
        let a = mul_MAT(&transpose_MAT(&sxx), &transpose_MAT(&syx));
        let g = GSVD_create(&a, &syy)?;
        let n = g.numberOfColumns;
        let mut ri = g.r.clone();
        let mut thee = CCA { y: Some(Box::new(Eigen_create(n, n))), x: Some(Box::new(Eigen_create(n, nx))), ..Default::default() };
        require(lapack::dtrti2('L', 'N', n, &mut ri.cells, n) == 0, || "Error in inverse for R.".into())?;
        let ey = thee.y.as_mut().unwrap();
        for i in 1..=n as usize {
            let t = g.d1[i - 1] / g.d2[i - 1];
            ey.eigenvalues[i - 1] = t * t;
            for j in 1..=n as usize { ey.eigenvectors[(j, i)] = NUMinner(&g.q.row(i)[..j], &crate::comun::columna(&ri, j as integer)[..j]) }
        }
        MATnormalizeRows_inplace(&mut ey.eigenvectors, 2.0, 1.0);
        let ey = ey.clone();
        let ex = thee.x.as_mut().unwrap();
        for i in 1..=n as usize {
            for j in 1..=nx as usize {
                let mut t = Largo::from(0.0);
                for k in j..=nx as usize { for l in 1..=nx as usize { for m in 1..=ny as usize { t += Largo::from(sxx[(j, k)] * sxx[(l, k)] * syx[(m, l)] * ey.eigenvectors[(i, m)]) } } }
                ex.eigenvectors[(i, j)] = t.into();
            }
        }
        MATnormalizeRows_inplace(&mut ex.eigenvectors, 2.0, 1.0);
        thee.numberOfCoefficients = n;
        thee.numberOfObservations = ifloor(me.numberOfObservations)?;
        if ny < nx { let c = &mut thee; std::mem::swap(&mut c.x, &mut c.y) }
        Ok(thee)
    })().context(|| format!("{}: CCA not created.", messageName(me)))
}
pub fn CCA_Correlation_factorLoadings(me: &CCA, thee: &Correlation) -> R<TableOfReal> {
    (|| {
        let (ny, nx) = (y(me).dimension, x(me).dimension);
        require(ny + nx == thee.numberOfColumns, || "The number of columns in the Correlation should equal the sum of the dimensions in the CCA object.".into())?;
        let n = me.numberOfCoefficients;
        let mut him = TableOfReal_create(2 * n, thee.numberOfColumns)?;
        him.columnLabels = thee.columnLabels.clone();
        TableOfReal_setSequentialRowLabels(&mut him, 1, n, "dv", 1, 1)?;
        TableOfReal_setSequentialRowLabels(&mut him, n + 1, 2 * n, "iv", 1, 1)?;
        let n = n as usize;
        for i in 1..=thee.data.nrow {
            for j in 1..=n {
                him.data[(j, i)] = NUMinner(part(thee.data.row(i), 1, ny), y(me).eigenvectors.row(j));
                him.data[(n + j, i)] = NUMinner(part(thee.data.row(i), ny + 1, ny + nx), x(me).eigenvectors.row(j));
            }
        }
        Ok(him)
    })().context(|| "TableOfReal not created from CCA & Correlation.".into())
}
fn _CCA_Correlation_check(me: &CCA, thee: &Correlation, a: integer, b: integer) -> R<()> {
    require(y(me).dimension + x(me).dimension == thee.numberOfColumns, || "The number of columns in the Correlation object should equal the sum of the dimensions in the CCA object.".into())?;
    require(b >= a, || "The second value in the \"Canonical variate range\" should be equal or larger than the first.".into())?;
    require(a > 0 && b <= me.numberOfCoefficients, || format!("The \"Canonical variate range\" should be within the interval [1, {}].", me.numberOfCoefficients))
}
/// También para x divide por la dimensión de y, como en Praat.
pub fn CCA_Correlation_getVarianceFraction(me: &CCA, thee: &Correlation, x_or_y: integer, from: integer, to: integer) -> R<f64> {
    _CCA_Correlation_check(me, thee, from, to)?;
    let ny = y(me).dimension;
    let (e, desde) = if x_or_y == 1 { (y(me), 0) } else { (x(me), ny) };
    let mut f = Largo::from(0.0);
    for icv in from as usize..=to as usize {
        let (mut variance, mut scaling) = (Largo::from(0.0), Largo::from(0.0));
        for i in 1..=e.dimension {
            let si = NUMinner(part(thee.data.row((desde + i) as usize), desde + 1, desde + e.dimension), e.eigenvectors.row(icv));
            variance += Largo::from(si * si);
            scaling += Largo::from(e.eigenvectors[(icv, i as usize)] * si);
        }
        f += variance / scaling / Largo::from(ny as f64);
    }
    Ok(f.into())
}
pub fn CCA_Correlation_getRedundancy_sl(me: &CCA, thee: &Correlation, x_or_y: integer, from: integer, to: integer) -> R<f64> {
    _CCA_Correlation_check(me, thee, from, to)?;
    let mut r = Largo::from(0.0);
    for icv in from..=to {
        let v = CCA_Correlation_getVarianceFraction(me, thee, x_or_y, icv, icv)?;
        if isundef(v) { return Ok(undefined) }
        r += Largo::from(v * y(me).eigenvalues[icv as usize - 1]);
    }
    Ok(r.into())
}
