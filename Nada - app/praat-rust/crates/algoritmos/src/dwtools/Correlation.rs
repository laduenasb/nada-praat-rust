// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Correlation.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwtools::{SSCP::*, TableOfReal_extensions::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::clases::{Correlation, TableOfReal, SSCP};

pub fn TableOfReal_to_Correlation(me: &TableOfReal) -> R<Correlation> { Ok(SSCP_to_Correlation(&TableOfReal_to_SSCP(me, 0, 0, 0, 0).context(|| format!("{}: correlations not created.", messageName(me)))?)) }
pub fn TableOfReal_to_Correlation_rank(me: &TableOfReal) -> R<Correlation> { TableOfReal_rankColumns(me, 1, me.numberOfColumns).and_then(|t| TableOfReal_to_Correlation(&t)).context(|| format!("{}: rank correlations not created.", messageName(me))) }
/// Rellena la matriz simétrica desde su triángulo superior por filas.
pub fn triangulo(data: &mut MAT, valores: &[f64]) {
    let n = data.nrow;
    let mut v = valores.iter();
    for i in 1..=n { for j in i..=n { let x = *v.next().unwrap(); data[(i, j)] = x; data[(j, i)] = x } }
}
pub fn Correlation_createSimple(correlations: &[f64], centroid: &[f64], numberOfObservations: integer) -> R<Correlation> {
    (|| {
        let n = centroid.len();
        let m = n * (n + 1) / 2;
        require(correlations.len() == m, || format!("The number of correlation matrix elements and the number of centroid elements should agree. If there are d centroid values, there should be d(d+1)/2 correlation values, so if there are {n} centroid values, there should be {m} correlation values."))?;
        let mut me = Correlation_create(n as integer);
        triangulo(&mut me.data, correlations);
        for i in 1..=n { require(me.data[(i, i)] == 1.0, || "The diagonal matrix elements should all equal 1.0.".into())? }
        for i in 1..=n { for j in i + 1..=n { require(me.data[(i, j)].abs() <= 1.0, || format!("The correlation in cell [{i},{j}], i.e. input item {} should not exceed 1.0.", (i - 1) * n + j - (i - 1) * i / 2))? } }
        me.centroid = centroid.to_vec();
        me.numberOfObservations = numberOfObservations as f64;
        Ok(me)
    })().context(|| "Simple Correlation not created.".into())
}
pub fn Correlation_create(dimension: integer) -> Correlation { Correlation { base: SSCP_create(dimension), ..Default::default() } }
pub fn SSCP_to_Correlation(me: &SSCP) -> Correlation {
    let mut thee = Correlation { base: copia(me), ..Default::default() };
    let diag = |i: usize| me.data[(if me.numberOfRows == 1 { 1 } else { i }, i)];
    simetrica(&mut thee, |x, i, j| x / (me.data[(i, i)] * diag(j)).sqrt());
    thee
}
/// `method`: 1 = Ruben, 2 = Fisher.
pub fn Correlation_confidenceIntervals(me: &Correlation, confidenceLevel: f64, mut numberOfTests: integer, method: integer) -> R<TableOfReal> {
    (|| {
        let nr = me.numberOfRows;
        require(confidenceLevel > 0.0, || "The confidence level that you asked for should be greater than 0.0.".into())?;
        require(confidenceLevel <= 1.0, || "The confidence level that you asked for should not be greater than 1.0.".into())?;
        require(me.numberOfObservations > 4.0, || "The number of observations in the Correlation object should be greater than 4.".into())?;
        require(numberOfTests >= 0, || "The number of tests that you asked for should not be less than zero.".into())?;
        if numberOfTests == 0 { numberOfTests = nr * (nr - 1) / 2 }
        let mut thee = TableOfReal_create(nr, nr)?;
        TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
        let z = NUMinvGaussQ((1.0 - confidenceLevel) / (2.0 * numberOfTests as f64));
        let zf = z / (me.numberOfObservations - 3.0).sqrt();
        let two_n = 2.0 * me.numberOfObservations;
        for i in 1..=nr as usize {
            for j in i + 1..=nr as usize {
                let rij = me.data[(i, j)];
                let (mut rmin, mut rmax) = (0.0, 0.0);
                if method == 2 {
                    let zij = 0.5 * log((1.0 + rij) / (1.0 - rij));
                    rmax = tanh(zij + zf);
                    rmin = tanh(zij - zf);
                } else if method == 1 {
                    let rs = rij / fma(-rij, rij, 1.0).sqrt();
                    let a = fma(-z, z, two_n - 3.0);
                    let b = rs * ((two_n - 3.0) * (two_n - 5.0)).sqrt();
                    let c = fma((a - 2.0) * rs, rs, -(2.0 * z * z));
                    let mut d = fma(b, b, -(a * c)).sqrt();
                    if b > 0.0 { d = -d }
                    let q = b - d;
                    rmin = q / a;
                    rmin /= fma(rmin, rmin, 1.0).sqrt();
                    rmax = c / q;
                    rmax /= fma(rmax, rmax, 1.0).sqrt();
                    if rmin > rmax { std::mem::swap(&mut rmin, &mut rmax) }
                }
                thee.data[(i, j)] = rmax;
                thee.data[(j, i)] = rmin;
            }
            thee.data[(i, i)] = 1.0;
        }
        Ok(thee)
    })().context(|| format!("{}: confidence intervals not created.", messageName(me)))
}
/// (chi cuadrado, probabilidad, grados de libertad)
pub fn Correlation_testDiagonality_bartlett(me: &Correlation, numberOfContraints: integer) -> R<(f64, f64, f64)> {
    let p = me.numberOfRows as f64;
    let df = p * (p - 1.0) / 2.0;
    let nc = numberOfContraints as f64;
    require(numberOfContraints > 0 && nc <= me.numberOfObservations, || format!("Correlation_testDiagonality_bartlett: number of constraints should be in the interval [1, {}].", d(me.numberOfObservations)))?;
    let ln = NUMdeterminant_fromSymmetricMatrix(&me.data)?;
    let chisq = -ln * (me.numberOfObservations - nc - (2.0 * p + 5.0) / 6.0);
    Ok((chisq, NUMchiSquareQ(chisq, df), df))
}
