// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/SSCP.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwsys::Eigen::*;
use crate::dwtools::{Correlation::*, Covariance::*, PCA::*, TableOfReal_extensions::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::{clases::{Correlation, Covariance, SSCPList, TableOfReal, PCA, SSCP}, enums::kMAT_TYPE, thing::Data};

/// Los elementos de una SSCPList; una Covariance o Correlation cuenta como SSCP.
pub fn sscps(me: &SSCPList) -> Vec<&SSCP> { me.items.iter().map(|x| comoSSCP(&**x)).collect() }
pub fn comoSSCP(x: &dyn Data) -> &SSCP {
    let a = x.as_any();
    a.downcast_ref::<SSCP>().or_else(|| a.downcast_ref::<Covariance>().map(|c| &**c)).or_else(|| a.downcast_ref::<Correlation>().map(|c| &**c)).expect("SSCP")
}
pub fn SSCPList_de(v: Vec<SSCP>) -> SSCPList { let mut l = SSCPList::default(); l.items = v.into_iter().map(|x| Box::new(x) as Box<dyn Data>).collect(); l }
/// Diagonal de una matriz completa o guardada como 1xn.
fn diag(me: &SSCP, i: integer) -> f64 { me.data[(if me.numberOfRows == 1 { 1 } else { i as usize }, i as usize)] }

pub fn SSCP_getEllipseScalefactor(me: &SSCP, scale: f64, confidence: bool) -> R<f64> {
    let n = ifloor(SSCP_getNumberOfObservations(me))?;
    let nc = me.numberOfColumns;
    if confidence {
        if n - nc < 1 { return Ok(-1.0) }
        let f = NUMinvFisherQ(1.0 - scale, nc as f64, (n - nc) as f64)?;
        Ok(2.0 * (f * nc as f64 * (n - 1) as f64 / (n as f64 * (n - nc) as f64)).sqrt())
    } else { Ok(scale * (2.0 / if scale < 0.0 { -1.0 } else { ((n - 1) as f64).sqrt() })) }
}
fn getEllipseBoundingBoxCoordinates(me: &SSCP, scale: f64, confidence: bool) -> R<[f64; 4]> {
    let (a, b, cs, _) = NUMeigencmp22(me.data[(1, 1)], me.data[(1, 2)], me.data[(2, 2)]);
    let (width, height) = NUMgetEllipseBoundingBox(a.sqrt(), b.sqrt(), cs)?;
    let l = SSCP_getEllipseScalefactor(me, scale, confidence)?;
    let xmin = me.centroid[0] - l * width / 2.0;
    let ymin = me.centroid[1] - l * height / 2.0;
    Ok([xmin, fma(l, width, xmin), ymin, fma(l, height, ymin)])
}
/// (xmin, xmax, ymin, ymax)
pub fn SSCPList_getEllipsesBoundingBoxCoordinates(me: &[&SSCP], scale: f64, confidence: bool) -> R<[f64; 4]> {
    let mut e = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for s in me {
        let v = getEllipseBoundingBoxCoordinates(s, scale, confidence)?;
        for k in 0..4 { if if k % 2 == 0 { v[k] < e[k] } else { v[k] > e[k] } { e[k] = v[k] } }
    }
    Ok(e)
}
fn _SSCP_extractTwoDimensions(me: &SSCP, d1: integer, d2: integer) -> SSCP {
    let mut thee = SSCP_create(2);
    thee.data[(1, 1)] = diag(me, d1);
    thee.data[(2, 2)] = diag(me, d2);
    if me.numberOfRows > 1 { let x = me.data[(d1 as usize, d2 as usize)]; thee.data[(1, 2)] = x; thee.data[(2, 1)] = x }
    for (k, d) in [d1, d2].iter().enumerate() {
        thee.centroid[k] = me.centroid[*d as usize - 1];
        thee.columnLabels[k] = me.columnLabels[*d as usize - 1].clone();
        thee.rowLabels[k] = me.columnLabels[*d as usize - 1].clone();
    }
    thee.numberOfObservations = me.numberOfObservations;
    thee
}
fn con_nombre(mut t: SSCP, s: &SSCP) -> SSCP { t.thing_mut().name = s.thing().name.clone(); t }
pub fn SSCPList_extractTwoDimensions(me: &[&SSCP], d1: integer, d2: integer) -> SSCPList { SSCPList_de(me.iter().map(|s| con_nombre(_SSCP_extractTwoDimensions(s, d1, d2), s)).collect()) }
pub fn SSCP_toTwoDimensions(me: &SSCP, v1: &[f64], v2: &[f64]) -> SSCP {
    let mut thee = SSCP_create(2);
    if me.numberOfRows == 1 {
        for k in 0..v1.len() {
            let x = me.data.cells[k];
            thee.data[(1, 1)] = fma(v1[k] * x, v1[k], thee.data[(1, 1)]);
            thee.data[(1, 2)] = fma(v1[k] * x, v2[k], thee.data[(1, 2)]);
            thee.data[(2, 2)] = fma(v2[k] * x, v2[k], thee.data[(2, 2)]);
        }
        thee.data[(2, 1)] = thee.data[(1, 2)];
    } else {
        thee.data[(1, 1)] = NUMmul(v1, &me.data, v1);
        thee.data[(2, 2)] = NUMmul(v2, &me.data, v2);
        let x = NUMmul(v1, &me.data, v2);
        thee.data[(1, 2)] = x;
        thee.data[(2, 1)] = x;
    }
    thee.centroid = vec![NUMinner(v1, &me.centroid), NUMinner(v2, &me.centroid)];
    thee.numberOfObservations = SSCP_getNumberOfObservations(me);
    thee
}
pub fn SSCPList_toTwoDimensions(me: &[&SSCP], v1: &[f64], v2: &[f64]) -> SSCPList { SSCPList_de(me.iter().map(|s| con_nombre(SSCP_toTwoDimensions(s, v1, v2), s)).collect()) }
/// `diagonal`: kSSCPstorage::DIAGONAL, una sola fila con las varianzas.
pub fn SSCP_init(me: &mut SSCP, dimension: integer, diagonal: bool) {
    TableOfReal_init(me, if diagonal { 1 } else { dimension }, dimension).expect("dimensión positiva");
    me.centroid = vec![0.0; dimension as usize];
}
pub fn SSCP_create(dimension: integer) -> SSCP { let mut me = SSCP::default(); SSCP_init(&mut me, dimension, false); me }
pub fn SSCP_reset(me: &mut SSCP) {
    me.data.cells.fill(0.0);
    me.centroid.fill(0.0);
    me.numberOfObservations = 0.0;
}
pub fn SSCP_getConcentrationEllipseArea(me: &SSCP, scale: f64, confidence: bool, d1: integer, d2: integer) -> R<f64> {
    require(d1 > 0 && d1 <= me.numberOfRows && d2 > 0 && d2 <= me.numberOfRows && d1 != d2, || "Incorrect axes.".into())?;
    let thee = _SSCP_extractTwoDimensions(me, d1, d2);
    let scale = SSCP_getEllipseScalefactor(&thee, scale, confidence)?;
    require(scale > 0.0, || "The scale factor should be larger than zero.".into())?;
    let (a, b, _, _) = NUMeigencmp22(thee.data[(1, 1)], thee.data[(1, 2)], thee.data[(2, 2)]);
    Ok(std::f64::consts::PI * (scale * a.sqrt() / 2.0) * (scale * b.sqrt() / 2.0))
}
pub fn SSCP_getFractionVariation(me: &SSCP, from: integer, to: integer) -> f64 {
    let n = me.numberOfRows;
    if from < 1 || from > to || to > n { return undefined }
    let (mut sum, mut trace) = (0.0, 0.0);
    for i in 1..=n { trace += diag(me, i); if i >= from && i <= to { sum += diag(me, i) } }
    if trace > 0.0 { sum / trace } else { undefined }
}
pub fn SSCP_setNumberOfObservations(me: &mut SSCP, n: f64) { me.numberOfObservations = n }
pub fn SSCP_getNumberOfObservations(me: &SSCP) -> f64 { me.numberOfObservations }
pub fn SSCP_getDegreesOfFreedom(me: &SSCP) -> f64 { me.numberOfObservations - 1.0 }
pub fn SSCP_getTotalVariance(me: &SSCP) -> f64 { if me.numberOfRows == 1 { NUMsum(me.data.row(1)) } else { NUMtrace(&me.data) } }
pub fn SSCP_getCumulativeContributionOfComponents(me: &SSCP, from: integer, mut to: integer) -> f64 {
    if to == 0 { to = me.numberOfRows }
    if from > 0 && to <= me.numberOfRows && from <= to {
        let sum = SSCP_getTotalVariance(me);
        if sum > 0.0 { let mut p = 0.0; for i in from..=to { p += diag(me, i) } return p / sum }
    }
    undefined
}
pub fn TableOfReal_to_SSCP(me: &TableOfReal, rowb: integer, rowe: integer, colb: integer, cole: integer) -> R<SSCP> { TableOfReal_to_SSCP_rowWeights(me, rowb, rowe, colb, cole, 0) }
pub fn TableOfReal_to_SSCP_rowWeights(me: &TableOfReal, mut rowb: integer, mut rowe: integer, mut colb: integer, mut cole: integer, weightColumnNumber: integer) -> R<SSCP> {
    (|| {
        require(NUMdefined(&me.data.cells), || "All the table's elements should be defined.".into())?;
        rango(&mut rowb, &mut rowe, me.numberOfRows, 1, "row")?;
        rango(&mut colb, &mut cole, me.numberOfColumns, 1, "column")?;
        if weightColumnNumber != 0 { require(weightColumnNumber < colb || weightColumnNumber > cole, || "The weight columns must be outside the selected block.".into())? }
        let mut p = part_MAT(&me.data, rowb, rowe, colb, cole);
        let mut thee = SSCP_create(p.ncol as integer);
        thee.centroid = columnMeans_VEC(&p);
        for i in 1..=p.nrow { for (x, c) in p.row_mut(i).iter_mut().zip(&thee.centroid) { *x -= c } }
        thee.numberOfObservations = p.nrow as f64;
        thee.data = if weightColumnNumber != 0 { newMATmtm_weighRows(&p, part(&crate::comun::columna(&me.data, weightColumnNumber), rowb, rowe)) } else { mtm_MAT(&p) };
        thee.columnLabels = part(&me.columnLabels, colb, cole).to_vec();
        thee.rowLabels = thee.columnLabels.clone();
        Ok(thee)
    })().context(|| format!("{}: SSCP not created.", messageName(me)))
}
pub fn SSCP_TableOfReal_extractDistanceQuantileRange(me: &SSCP, thee: &TableOfReal, qlow: f64, qhigh: f64) -> R<TableOfReal> {
    Covariance_TableOfReal_extractDistanceQuantileRange(&SSCP_to_Covariance(me, 1), thee, qlow, qhigh).context(|| format!("{}: no distance quantile ranges created.", messageName(me)))
}
/// Los grupos de una sola fila se omiten (Praat avisa de ello).
pub fn TableOfReal_to_SSCPList_byLabel(me: &TableOfReal) -> R<SSCPList> {
    (|| {
        let mew = TableOfReal_sortOnlyByRowLabels(me)?;
        let n = me.numberOfRows;
        let mut lista = vec![];
        let mut index = 1;
        let mut label = mew.rowLabels[0].clone();
        for i in 2..=n {
            let actual = &mew.rowLabels[i as usize - 1];
            let lastrow = if *actual != label { i - 1 } else if i == n { i } else { continue };
            if lastrow - index + 1 > 1 {
                let mut t = TableOfReal_to_SSCP(&mew, index, lastrow, 0, 0)?;
                t.thing_mut().name = Some(mew.rowLabels[index as usize - 1].clone().unwrap_or("?".into()));
                lista.push(t);
            }
            label = actual.clone();
            index = i;
        }
        Ok(SSCPList_de(lista))
    })().context(|| format!("{}: SSCP not created from labels.", messageName(me)))
}
pub fn SSCP_to_PCA(me: &SSCP) -> R<PCA> {
    (|| {
        let n = me.numberOfColumns;
        let mat = if me.numberOfRows == 1 { let mut m = MAT::zero(n as usize, n as usize); for i in 1..=n as usize { m[(i, i)] = me.data[(1, i)] } m } else if me.numberOfRows == n { me.data.clone() } else { return throw(format!("{}: the SSCP has the wrong dimensions.", messageName(me))) };
        let mut thee = PCA_create(n, n);
        Eigen_initFromSquareMAT(&mut thee, &mat, kMAT_TYPE::SYMMETRIC, n, false)?;
        thee.centroid = me.centroid.clone();
        PCA_setNumberOfObservations(&mut thee, ifloor(me.numberOfObservations)?);
        thee.labels = me.columnLabels.clone();
        Ok(thee)
    })().context(|| format!("{}: PCA not created.", messageName(me)))
}
pub fn SSCP_setValue(me: &mut SSCP, rowNumber: integer, columnNumber: integer, value: f64) -> R<()> {
    require(columnNumber >= 1 && columnNumber <= me.numberOfColumns, || format!("The column number should be between 1 and {}.", me.numberOfColumns))?;
    require(rowNumber >= 1 && rowNumber <= me.numberOfRows, || format!("The row number should be between 1 and {}.", me.numberOfRows))?;
    require(!(rowNumber == columnNumber && value <= 0.0), || "Diagonal element should always be a positive number.".into())?;
    let (r, c) = (rowNumber as usize, columnNumber as usize);
    if me.numberOfRows == 1 {
        require(r == c, || "Row and column number should be equal for a diagonal matrix.".into())?;
        me.data[(1, r)] = value;
    } else {
        require(!(r != c && (value.abs() > me.data[(r, r)] || value.abs() > me.data[(c, c)])), || "The off-diagonal values should not be larger than the diagonal values. Input diagonal elements first, or change this value.".into())?;
        me.data[(r, c)] = value;
        me.data[(c, r)] = value;
    }
    Ok(())
}
pub fn SSCP_setCentroid(me: &mut SSCP, component: integer, value: f64) -> R<()> {
    require(component > 0 && component <= me.numberOfColumns, || format!("Component number should not exceed {}.", me.numberOfColumns))?;
    me.centroid[component as usize - 1] = value;
    Ok(())
}
/// El centroide del primero entra sin multiplicar por su número de observaciones, como en Praat.
pub fn SSCPList_to_SSCP_pool(me: &[&SSCP]) -> R<SSCP> {
    let mut pool: SSCP = copia(me[0]);
    for (k, t) in me.iter().enumerate().skip(1) {
        require(t.numberOfRows == pool.numberOfRows, || format!("The dimension of item {} should agree.", k + 1)).context(|| "SSCPList: not pooled.".into())?;
        pool.numberOfObservations += t.numberOfObservations;
        for (a, b) in pool.data.cells.iter_mut().zip(&t.data.cells) { *a += b }
        for (a, b) in pool.centroid.iter_mut().zip(&t.centroid) { *a = fma(*b, t.numberOfObservations, *a) }
    }
    let f = 1.0 / pool.numberOfObservations;
    for a in &mut pool.centroid { *a *= f }
    Ok(pool)
}
/// (probabilidad, chi cuadrado, grados de libertad)
pub fn SSCPList_getHomegeneityOfCovariances_box(me: &[&SSCP]) -> R<(f64, f64, f64)> {
    let pooled = SSCPList_to_SSCP_pool(me)?;
    let p = pooled.numberOfColumns as f64;
    let n = me.len() as f64;
    let (mut inv, mut sum, mut chisq) = (0.0, 0.0, 0.0);
    for t in me {
        let ni = t.numberOfObservations - 1.0;
        let ln = fma(-p, log(ni), NUMdeterminant_fromSymmetricMatrix(&t.data)?);
        sum += ni;
        inv += 1.0 / ni;
        chisq = fma(-ni, ln, chisq);
    }
    let ln = fma(-p, log(pooled.numberOfObservations - n), NUMdeterminant_fromSymmetricMatrix(&pooled.data)?);
    chisq = fma(sum, ln, chisq);
    chisq *= 1.0 - (inv - 1.0 / sum) * (2.0 * p * p + 3.0 * p - 1.0) / (6.0 * (p + 1.0) * (n - 1.0));
    let df = (n - 1.0) * p * (p + 1.0) / 2.0;
    Ok((NUMchiSquareQ(chisq, df), chisq, df))
}
pub fn SSCP_to_TableOfReal(me: &SSCP) -> TableOfReal { copia(&**me) }
pub fn SSCP_extractCentroid(me: &SSCP) -> R<TableOfReal> {
    let mut thee = TableOfReal_deMAT(MAT { nrow: 1, ncol: me.centroid.len(), cells: me.centroid.clone() })?;
    thee.columnLabels = me.columnLabels.clone();
    Ok(thee)
}
pub fn Covariance_to_SSCP(me: &Covariance) -> SSCP {
    let mut thee: SSCP = copia(&**me);
    simetrica(&mut thee, |x, _, _| x * (me.numberOfObservations - 1.0));
    thee
}
/// thy data [icol] [irow] = thy data [irow] [icol] = f (valor, fila, columna) sobre el triángulo superior.
pub fn simetrica(thee: &mut SSCP, f: impl Fn(f64, usize, usize) -> f64) {
    let diagonal = thee.data.nrow == 1;
    for i in 1..=thee.data.nrow {
        for j in i..=thee.data.ncol {
            let x = f(thee.data[(i, j)], i, j);
            thee.data[(i, j)] = x;
            if !diagonal { thee.data[(j, i)] = x }
        }
    }
}
pub fn SSCP_getLnDeterminant(me: &SSCP) -> f64 { NUMdeterminant_fromSymmetricMatrix(&me.data).unwrap_or(undefined) }
/// (chi cuadrado, probabilidad, grados de libertad)
pub fn SSCP_getDiagonality_bartlett(me: &SSCP, numberOfContraints: integer) -> R<(f64, f64, f64)> { Correlation_testDiagonality_bartlett(&SSCP_to_Correlation(me), numberOfContraints) }
pub fn SSCP_expand(me: &mut SSCP) {
    if me.expansionNumberOfRows == 0 && me.numberOfRows == me.numberOfColumns || me.expansionNumberOfRows > 0 && !me.dataChanged { return }
    let n = me.numberOfColumns as usize;
    if me.expansion.cells.is_empty() { me.expansion = MAT::zero(n, n) }
    for ir in 1..=n {
        for ic in ir..=n {
            let x = if ic - ir < me.numberOfRows as usize { me.data[(ic - ir + 1, ic)] } else { 0.0 };
            me.expansion[(ir, ic)] = x;
            me.expansion[(ic, ir)] = x;
        }
    }
    let me = &mut *me;
    let e = std::mem::take(&mut me.expansion);
    me.expansion = std::mem::replace(&mut me.data, e);
    me.expansionNumberOfRows = me.numberOfRows;
    me.numberOfRows = me.numberOfColumns;
    me.dataChanged = false;
}
pub fn SSCP_unExpand(me: &mut SSCP) {
    if me.expansionNumberOfRows == 0 { return }
    me.data = std::mem::take(&mut me.expansion);
    me.numberOfRows = me.expansionNumberOfRows;
    me.expansionNumberOfRows = 0;
    me.dataChanged = false;
}
/// Con matriz singular quedan las varianzas solas. Diagonal: Praat reserva nxn y rellena una fila; aquí la matriz es 1xn, que es lo que se usa.
/// Con covarianzas diagonales Praat reserva una matriz n x n sin iniciar y solo escribe la primera fila: sus distancias son basura. Aquí la inversa mide 1 x n, que es lo que espera NUMmahalanobisDistanceSquared.
pub fn SSCP_expandWithLowerCholeskyInverse(me: &mut SSCP) {
    let n = me.data.ncol;
    if me.numberOfRows == 1 {
        me.lnd = 0.0;
        let v = me.data.row(1).to_vec();
        for x in &v { me.lnd += log(*x) }
        me.lowerCholeskyInverse = MAT { nrow: 1, ncol: n, cells: v.iter().map(|x| 1.0 / x.sqrt()).collect() };
        return;
    }
    match newMATlowerCholeskyInverse_lnd(&me.data) {
        Ok((m, lnd)) => { me.lowerCholeskyInverse = m; me.lnd = lnd }
        Err(_) => {
            let mut m = MAT::zero(n, n);
            let mut lnd = 0.0;
            for i in 1..=n { m[(i, i)] = 1.0 / me.data[(i, i)].sqrt(); lnd += log(me.data[(i, i)]) }
            me.lowerCholeskyInverse = m;
            me.lnd = lnd * 2.0;
        }
    }
}
pub fn newMATlowerCholeskyInverse_lnd(a: &MAT) -> R<(MAT, f64)> { let mut m = a.clone(); let lnd = MATlowerCholeskyInverse_inplace(&mut m)?; Ok((m, lnd)) }
pub fn SSCP_unExpandLowerCholesky(me: &mut SSCP) { me.lowerCholeskyInverse = MAT::zero(0, 0); me.lnd = 0.0 }
pub fn SSCP_expandWithPCA(me: &mut SSCP) -> R<()> { me.pca = Some(Box::new(SSCP_to_PCA(me)?)); Ok(()) }
pub fn SSCP_unExpandPCA(me: &mut SSCP) { me.pca = None }
