// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Covariance.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwtools::{SSCP::*, TableOfReal_extensions::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::clases::{Covariance, TableOfReal, PCA, SSCP};

const NUM2pi: f64 = 6.2831853071795864769252866;
const NUM1_sqrt2pi: f64 = 0.39894228040143267793994605993438;
const NUMsqrt1_2: f64 = 0.70710678118654752440084436210485;

pub fn Covariance_TableOfReal_mahalanobis(me: &Covariance, thee: &TableOfReal, useTableCentroid: bool) -> R<TableOfReal> {
    (|| {
        require(me.numberOfColumns == thee.numberOfColumns, || "The number of dimensions of the Covariance should be equal to that of the TableOfReal.".into())?;
        let mut him = TableOfReal_create(thee.numberOfRows, 1)?;
        let mut covari = me.data.clone();
        MATlowerCholeskyInverse_inplace(&mut covari)?;
        let centroid = if useTableCentroid { columnMeans_VEC(&thee.data) } else { me.centroid.clone() };
        for k in 1..=thee.data.nrow { him.data[(k, 1)] = NUMmahalanobisDistanceSquared(&covari, thee.data.row(k), &centroid).sqrt() }
        him.rowLabels = thee.rowLabels.clone();
        him.columnLabels[0] = Some("d".into());
        Ok(him)
    })().context(|| format!("{}no Mahalanobis distances created.", messageName(me)))
}
pub fn Covariance_PCA_generateOneVector_inline(me: &Covariance, thee: &PCA, vec: &mut [f64], buf: &mut [f64]) -> R<()> {
    require(thee.dimension == me.numberOfRows, || "The PCA should have the same number of dimensions as the Covariance.".into())?;
    require(vec.len() == buf.len() && me.numberOfColumns as usize == buf.len(), || "The vectors and the PCA should have the same number of dimensions.".into())?;
    for (b, e) in buf.iter_mut().zip(&thee.eigenvalues) { *b = NUMrandomGauss(0.0, e.sqrt()) }
    vec.copy_from_slice(&mul_VEC_vm(buf, &thee.eigenvectors));
    for (v, c) in vec.iter_mut().zip(&me.centroid) { *v += c }
    Ok(())
}
pub fn Covariance_to_TableOfReal_randomSampling(me: &Covariance, mut numberOfData: integer) -> R<TableOfReal> {
    (|| {
        if numberOfData <= 0 { numberOfData = ifloor(me.numberOfObservations)? }
        let pca = SSCP_to_PCA(me)?;
        let mut thee = TableOfReal_create(numberOfData, me.numberOfColumns)?;
        let mut buf = vec![0.0; me.centroid.len()];
        for i in 1..=thee.data.nrow { Covariance_PCA_generateOneVector_inline(me, &pca, thee.data.row_mut(i), &mut buf)? }
        thee.columnLabels = me.columnLabels.clone();
        Ok(thee)
    })().context(|| format!("{}: not random sampled.", messageName(me)))
}
pub fn Covariance_TableOfReal_extractDistanceQuantileRange(me: &Covariance, thee: &TableOfReal, qlow: f64, qhigh: f64) -> R<TableOfReal> {
    (|| {
        let him = Covariance_TableOfReal_mahalanobis(me, thee, false)?;
        let low = TableOfReal_getColumnQuantile(&him, 1, qlow);
        let high = TableOfReal_getColumnQuantile(&him, 1, qhigh);
        let filas: Vec<integer> = (1..=thee.numberOfRows).filter(|i| { let x = him.data[(*i as usize, 1)]; low <= x && x < high }).collect();
        require(!filas.is_empty(), || "Not enough data in quantile interval.".into())?;
        TableOfReal_extractRowsByNumber(thee, &filas)
    })().context(|| "TableOfReal with distance quantile range not created.".into())
}
pub fn TableOfReal_to_Covariance(me: &TableOfReal) -> R<Covariance> { Ok(SSCP_to_Covariance(&TableOfReal_to_SSCP(me, 0, 0, 0, 0).context(|| format!("{}: covariances not created.", messageName(me)))?, 1)) }
fn conformes(me: &[&Covariance], columnas: bool, error: &str) -> R<()> {
    for (i, c) in me.iter().enumerate() { require(c.numberOfRows == me[0].numberOfRows && (!columnas || c.numberOfColumns == me[0].numberOfColumns), || format!("The dimension{} of item {} {error}", if columnas { "s" } else { "" }, i + 1))? }
    Ok(())
}
fn suma(a: &mut [f64], b: &[f64], f: f64) { for (a, b) in a.iter_mut().zip(b) { *a = fma(*b, f, *a) } }
fn por(a: &mut [f64], f: f64) { for a in a { *a *= f } }
pub fn CovarianceList_to_Covariance_within(me: &[&Covariance]) -> R<Covariance> {
    conformes(me, true, "do not conform.").context(|| "CovarianceList: no Covariance (within) created.".into())?;
    let mut thee: Covariance = copia(me[0]);
    SSCP_reset(&mut thee);
    for c in me {
        suma(&mut thee.data.cells, &c.data.cells, c.numberOfObservations - 1.0);
        thee.numberOfObservations += c.numberOfObservations;
    }
    let n = thee.numberOfObservations;
    por(&mut thee.data.cells, 1.0 / (n - 1.0));
    Ok(thee)
}
pub fn CovarianceList_to_Covariance_between(me: &[&Covariance]) -> R<Covariance> {
    conformes(me, true, "do not conform.").context(|| "CovarianceList: no Covariance (between) created.".into())?;
    let mut thee: Covariance = copia(me[0]);
    SSCP_reset(&mut thee);
    for c in me {
        suma(&mut thee.centroid, &c.centroid, c.numberOfObservations);
        thee.numberOfObservations += c.numberOfObservations;
    }
    let n = thee.numberOfObservations;
    por(&mut thee.centroid, 1.0 / n);
    for c in me {
        let mean: VEC = c.centroid.iter().zip(&thee.centroid).map(|(a, b)| a - b).collect();
        let outer = outer_MAT(&mean, &mean);
        if thee.numberOfRows == 1 { let v: VEC = (1..=mean.len()).map(|i| outer[(i, i)]).collect(); suma(&mut thee.data.cells, &v, c.numberOfObservations) } else { suma(&mut thee.data.cells, &outer.cells, c.numberOfObservations) }
    }
    por(&mut thee.data.cells, 1.0 / (n - 1.0));
    Ok(thee)
}
pub fn CovarianceList_to_Covariance_pool(me: &[&Covariance]) -> R<Covariance> {
    conformes(me, false, "should agree.").context(|| "CovarianceList: not pooled.".into())?;
    let mut thee: Covariance = copia(me[0]);
    SSCP_reset(&mut thee);
    for c in me {
        thee.numberOfObservations += c.numberOfObservations;
        suma(&mut thee.data.cells, &c.data.cells, c.numberOfObservations - 1.0);
        suma(&mut thee.centroid, &c.centroid, c.numberOfObservations);
    }
    let n = thee.numberOfObservations;
    por(&mut thee.centroid, 1.0 / n);
    por(&mut thee.data.cells, 1.0 / (n - me.len() as f64));
    Ok(thee)
}
pub fn Covariance_create(dimension: integer) -> Covariance { Covariance_create_reduceStorage(dimension, false) }
pub fn Covariance_create_reduceStorage(dimension: integer, diagonal: bool) -> Covariance { let mut me = Covariance::default(); SSCP_init(&mut me, dimension, diagonal); me }
pub fn Covariance_createSimple(covariances: &[f64], centroid: &[f64], numberOfObservations: integer) -> R<Covariance> {
    (|| {
        let n = centroid.len();
        let m = n * (n + 1) / 2;
        require(covariances.len() == m, || format!("The number of covariance matrix elements and the number of centroid elements should agree. If there are d centroid values, there should be d(d+1)/2 covariance values, so if there are {n} centroid values, there should be {m} covariance values."))?;
        let mut me = Covariance_create(n as integer);
        crate::dwtools::Correlation::triangulo(&mut me.data, covariances);
        for i in 1..=n { require(me.data[(i, i)] > 0.0, || "The diagonal matrix elements should all be positive numbers.".into())? }
        for i in 1..=n { for j in i + 1..=n { require((me.data[(i, j)] / (me.data[(i, i)] * me.data[(j, j)]).sqrt()).abs() <= 1.0, || format!("The covariance in cell [{i},{j}], i.e. input item {} is too large.", (i - 1) * n + j - (i - 1) * i / 2))? } }
        me.centroid = centroid.to_vec();
        me.numberOfObservations = numberOfObservations as f64;
        Ok(me)
    })().context(|| "Simple Covariance not created.".into())
}
pub fn SSCP_to_Covariance(me: &SSCP, numberOfConstraints: integer) -> Covariance {
    let mut thee = Covariance { base: copia(me), ..Default::default() };
    simetrica(&mut thee, |x, _, _| x / (me.numberOfObservations - numberOfConstraints as f64));
    thee
}
pub fn Covariance_getProbabilityAtPosition_string(me: &mut Covariance, vector_string: &str) -> f64 {
    let n = me.centroid.len();
    let mut v = splitByWhitespace_VEC(vector_string);
    v.resize(n, 0.0);
    Covariance_getProbabilityAtPosition(me, &v).unwrap_or(undefined)
}
pub fn Covariance_getProbabilityAtPosition(me: &mut Covariance, x: &[f64]) -> R<f64> {
    require(x.len() == me.centroid.len(), || "The dimensions of the Covariance and the vector should agree.".into())?;
    if me.lowerCholeskyInverse.cells.is_empty() { SSCP_expandWithLowerCholeskyInverse(me) }
    let dsq = NUMmahalanobisDistanceSquared(&me.lowerCholeskyInverse, x, &me.centroid);
    Ok(exp(-0.5 * (fma(me.numberOfColumns as f64, log(NUM2pi), me.lnd) + dsq)))
}
pub fn Covariance_getMarginalProbabilityAtPosition(me: &Covariance, vector: &[f64], x: f64) -> f64 {
    let (mu, stdev) = Covariance_getMarginalDensityParameters(me, vector);
    let dx = (x - mu) / stdev;
    NUM1_sqrt2pi / stdev * exp(-0.5 * dx * dx)
}
/// (media, desviación típica)
pub fn Covariance_getMarginalDensityParameters(me: &Covariance, v: &[f64]) -> (f64, f64) {
    let mut s = Largo::from(0.0);
    if me.numberOfRows == 1 { for (v, x) in v.iter().zip(&me.data.cells) { s += Largo::from(v * x * v) } }
    else { for (k, a) in v.iter().enumerate() { for (m, b) in v.iter().enumerate() { s += Largo::from(a * me.data[(k + 1, m + 1)] * b) } } }
    let s: f64 = s.into();
    (NUMinner(v, &me.centroid), s.sqrt())
}
pub struct Diferencia { pub dif: f64, pub prob: f64, pub fisher: f64, pub ndof1: f64, pub ndof2: f64 }
/// Con covarianzas iguales Praat calcula la matriz conjunta pero usa la de `me`; aquí también.
pub fn Covariances_getMultivariateCentroidDifference(me: &Covariance, thee: &Covariance, equalCovariances: bool) -> R<Diferencia> {
    let nrow = me.numberOfRows;
    let N = ifloor(me.numberOfObservations + thee.numberOfObservations)?;
    let N1 = ifloor(me.numberOfObservations)?;
    let N2 = ifloor(thee.numberOfObservations)?;
    let p = nrow as f64;
    let ndof1 = p;
    let mut ndof2 = (N - nrow - 1) as f64;
    require(ndof2 >= 1.0, || format!("Not enough observations ({N}) for this test."))?;
    require(nrow <= N1 && nrow <= N2, || "The number of observations should be larger than the number of variables.".into())?;
    let mut dif = 0.0;
    for i in 0..nrow as usize { let dist = me.centroid[i] - thee.centroid[i]; dif = fma(dist, dist, dif) }
    let fisher;
    if equalCovariances {
        require(me.numberOfRows == thee.numberOfRows && me.numberOfColumns == thee.numberOfColumns, || "Matrices should have equal dimensions.".into()).context(|| format!("{}not pooled.", messageName(me)))?;
        let (s, _) = newMATlowerCholeskyInverse_lnd(&me.data)?;
        let hotelling_tsq = NUMmahalanobisDistanceSquared(&s, &me.centroid, &thee.centroid) * N1 as f64 * N2 as f64 / N as f64;
        fisher = hotelling_tsq * ndof2 / ((N - 2) as f64 * ndof1);
    } else {
        let mut s1 = me.data.clone();
        let mut s2 = thee.data.clone();
        for x in &mut s1.cells { *x /= me.numberOfObservations }
        for x in &mut s2.cells { *x /= thee.numberOfObservations }
        let mut s = s1.clone();
        for (a, b) in s.cells.iter_mut().zip(&s2.cells) { *a += b }
        MATlowerCholeskyInverse_inplace(&mut s)?;
        let hotelling_tsq = NUMmahalanobisDistanceSquared(&s, &me.centroid, &thee.centroid);
        let si = newMATinverse_fromLowerCholeskyInverse(&s);
        let parte = |s: &MAT, n: integer| {
            let m = mul_MAT(s, &si);
            let t = NUMtrace2(s, &si);
            fma(t, t, NUMtrace2(&m, &m)) / (n - 1) as f64
        };
        let nu = (nrow + nrow * nrow) as f64 / (parte(&s1, N1) + parte(&s2, N2));
        ndof2 = nu - p + 1.0;
        fisher = hotelling_tsq * (nu - p + 1.0) / (nu * p);
    }
    Ok(Diferencia { dif: dif.sqrt(), prob: NUMfisherQ(fisher, ndof1, ndof2), fisher, ndof1, ndof2 })
}
/// (probabilidad, chi cuadrado, grados de libertad). Método 1: Bartlett; 2: Wald (Schott).
pub fn Covariances_equality(me: &[&Covariance], method: integer) -> R<(f64, f64, f64)> {
    (|| {
        let k = me.len() as f64;
        require(me.len() > 1, || "We need at least two matrices".into())?;
        let mut pool = CovarianceList_to_Covariance_pool(me)?;
        let ns = pool.numberOfObservations - k;
        let p = pool.numberOfRows as f64;
        let (ndof, chisq);
        if method == 1 {
            let lnd = NUMdeterminant_fromSymmetricMatrix(&pool.data).or_else(|_| throw("Pooled covariance matrix is singular."))?;
            let (mut nsi, mut m) = (0.0, ns * lnd);
            for (i, ci) in me.iter().enumerate() {
                let lnd = NUMdeterminant_fromSymmetricMatrix(&ci.data).or_else(|_| throw(format!("Covariance matrix {} is singular.", i + 1)))?;
                nsi += 1.0 / (ci.numberOfObservations - 1.0);
                m = fma(-(ci.numberOfObservations - 1.0), lnd, m);
            }
            let c1 = fma(-((2.0 * p * p + 3.0 * p - 1.0) / (6.0 * (p + 1.0) * (k - 1.0))), nsi - 1.0 / ns, 1.0);
            ndof = (k - 1.0) * p * (p + 1.0) / 2.0;
            chisq = m * c1;
        } else {
            let mut trace = 0.0;
            MATlowerCholeskyInverse_inplace(&mut pool.data)?;
            let si = newMATinverse_fromLowerCholeskyInverse(&pool.data);
            for (i, ci) in me.iter().enumerate() {
                let ni = ci.numberOfObservations - 1.0;
                let s1 = mul_MAT(&ci.data, &si);
                trace = fma(ni / ns * (1.0 - ni / ns), NUMtrace2(&s1, &s1), trace);
                for cj in &me[i + 1..] {
                    let nj = cj.numberOfObservations - 1.0;
                    trace = fma(-(2.0 * (ni / ns) * (nj / ns)), NUMtrace2(&s1, &mul_MAT(&cj.data, &si)), trace);
                }
            }
            ndof = (k - 1.0) * p * (p + 1.0) / 2.0;
            chisq = ns / 2.0 * trace;
        }
        Ok((NUMchiSquareQ(chisq, ndof), chisq, ndof))
    })().context(|| "Equality could not be tested.".into())
}
#[derive(Clone, Copy, Debug)]
pub struct BHEP { pub prob: f64, pub beta: f64, pub tnb: f64, pub lnmu: f64, pub lnvar: f64, pub singular: bool }
/// `responsibilities` vacío: sin pesos. Con matriz singular Praat usa solo las varianzas (ver SSCP_expandWithLowerCholeskyInverse).
pub fn Covariance_TableOfReal_normalityTest_BHEP(me: &mut Covariance, thee: &TableOfReal, responsibilities: &[f64], beta: f64) -> R<BHEP> {
    let data = &thee.data;
    let titulo = format!("{}: Could not determine BHEP statistic.", messageName(me));
    (|| {
        require(data.nrow > data.ncol, || "The number of data should be larger than the dimension of the data.".into())?;
        require(me.numberOfColumns as usize == data.ncol, || "The number of columns of the covariance and the data should be equal.".into())?;
        let weighting = !responsibilities.is_empty();
        let d = data.ncol as f64;
        let mut n = data.nrow as f64;
        if weighting {
            require(responsibilities.len() == data.nrow, || "The size of the responsibilities vector should equal the number of data.".into())?;
            n = NUMsum(responsibilities);
        }
        let beta = if beta > 0.0 { NUMsqrt1_2 / beta } else { NUMsqrt1_2 * pow((1.0 + 2.0 * d) / 4.0, 1.0 / (d + 4.0)) * pow(n, 1.0 / (d + 4.0)) };
        let d2 = d / 2.0;
        let beta2 = beta * beta;
        let gamma = 1.0 + 2.0 * beta2;
        let mut buf = vec![0.0; data.nrow];
        SSCP_expandWithLowerCholeskyInverse(me);
        let inv = &me.lowerCholeskyInverse;
        let mut doubleSum = 0.0;
        for j in 1..data.nrow {
            for k in j + 1..=data.nrow { buf[k - 1] = exp(-0.5 * beta2 * NUMmahalanobisDistanceSquared(inv, data.row(j), data.row(k))) }
            if weighting { doubleSum = fma(2.0 * responsibilities[j - 1], NUMinner(&buf[j..], &responsibilities[j..]), doubleSum) } else { doubleSum += 2.0 * NUMsum(&buf[j..]) }
        }
        doubleSum += n;
        for j in 1..=data.nrow { buf[j - 1] = exp(-0.5 * beta2 * NUMmahalanobisDistanceSquared(inv, data.row(j), &me.centroid) / (1.0 + beta2)) }
        let singleSum = if weighting { NUMinner(&buf, responsibilities) } else { NUMsum(&buf) };
        let tnb = fma(n, pow(gamma, -d2), fma(-(2.0 * pow(1.0 + beta2, -d2)), singleSum, doubleSum / n));
        let beta4 = beta2 * beta2;
        let beta8 = beta4 * beta4;
        let gamma2 = gamma * gamma;
        let gamma4 = gamma2 * gamma2;
        let delta = fma(beta2, fma(3.0, beta2, 4.0), 1.0);
        let delta2 = delta * delta;
        let mu = fma(-pow(gamma, -d2), 1.0 + d * beta2 / gamma + d * (d + 2.0) * beta4 / (2.0 * gamma2), 1.0);
        let var = fma(-(4.0 * pow(delta, -d2)), 1.0 + 3.0 * d * beta4 / (2.0 * delta) + d * (d + 2.0) * beta8 / (2.0 * delta2),
            fma(2.0, pow(1.0 + 4.0 * beta2, -d2), 2.0 * pow(gamma, -d) * (1.0 + 2.0 * d * beta4 / gamma2 + 3.0 * d * (d + 2.0) * beta8 / (4.0 * gamma4))));
        let mu2 = mu * mu;
        let lnmu = log((mu2 * mu2 / (mu2 + var)).sqrt());
        let lnvar = log((mu2 + var) / mu2).sqrt();
        Ok(BHEP { prob: NUMlogNormalQ(tnb, lnmu, lnvar), beta, tnb, lnmu, lnvar, singular: false })
    })().context(|| titulo)
}
/// (probabilidad, chi cuadrado, grados de libertad)
pub fn Covariance_difference(me: &Covariance, thee: &Covariance) -> R<(f64, f64, f64)> {
    require(me.numberOfRows == thee.numberOfRows, || "Matrices should have equal dimensions.".into())?;
    let mut n = ifloor(me.numberOfObservations)?;
    if me.numberOfObservations != thee.numberOfObservations { n = ifloor(min(me.numberOfObservations, thee.numberOfObservations))? }
    require(n > 1, || "Number of observations too small.".into())?;
    let (linv, ln_thee) = newMATlowerCholeskyInverse_lnd(&thee.data)?;
    let ln_me = NUMdeterminant_fromSymmetricMatrix(&me.data)?;
    let nrow = me.data.nrow;
    let mut trace = 0.0;
    for i in 1..=nrow { for j in 1..=nrow { for l in i.max(j)..=nrow { trace = fma(me.data[(i, j)] * linv[(l, j)], linv[(l, i)], trace) } } }
    let p = nrow as f64;
    let m = (n - 1) as f64;
    let l = m * (ln_thee - ln_me + trace - p).abs();
    let chisq = l * (1.0 - (2.0 * p + 1.0 - 2.0 / (p + 1.0)) / m / 6.0).abs();
    let ndof = p * (p + 1.0) / 2.0;
    Ok((NUMchiSquareQ(chisq, ndof), chisq, ndof))
}
fn checkOneIndex(me: &TableOfReal, i: integer) -> R<()> { require(i > 0 && i <= me.numberOfColumns, || format!("Index should be in interval [1, {}].", me.numberOfColumns)) }
fn checkTwoIndices(me: &TableOfReal, i1: integer, i2: integer) -> R<()> {
    checkOneIndex(me, i1)?;
    checkOneIndex(me, i2)?;
    require(i1 != i2, || "Indices should be different.".into())
}
fn varianza(me: &Covariance, i: integer) -> f64 { me.data[(i as usize, i as usize)] }
/// Las cuatro siguientes devuelven (probabilidad, estadístico, grados de libertad).
pub fn Covariance_getSignificanceOfOneMean(me: &Covariance, index: integer, mu: f64) -> R<(f64, f64, f64)> {
    checkOneIndex(me, index)?;
    let var = varianza(me, index);
    let ndof = me.numberOfObservations - 1.0;
    if !(var > 0.0) { return Ok((undefined, undefined, ndof)) }
    let t = (me.centroid[index as usize - 1] - mu) / (var / me.numberOfObservations).sqrt();
    Ok((2.0 * NUMstudentQ(t.abs(), ndof)?, t, ndof))
}
pub fn Covariance_getSignificanceOfMeansDifference(me: &Covariance, index1: integer, index2: integer, mu: f64, paired: bool, equalVariances: bool) -> R<(f64, f64, f64)> {
    checkTwoIndices(me, index1, index2)?;
    let n = ifloor(me.numberOfObservations)? as f64;
    let mut ndof = 2.0 * (n - 1.0);
    let (var1, var2) = (varianza(me, index1), varianza(me, index2));
    let mut v = var1 + var2;
    if v == 0.0 { return Ok((undefined, undefined, ndof)) }
    if paired { v -= 2.0 * me.data[(index1 as usize, index2 as usize)]; ndof /= 2.0 }
    if v == 0.0 { return Ok((0.0, undefined, ndof)) }
    let t = (me.centroid[index1 as usize - 1] - me.centroid[index2 as usize - 1] - mu) / (v / n).sqrt();
    if equalVariances { return Ok((2.0 * NUMstudentQ(t.abs(), ndof)?, t, ndof)) }
    ndof = (1.0 + 2.0 * var1 * var2 / fma(var1, var1, var2 * var2)) * (n - 1.0);
    Ok((NUMincompleteBeta(ndof / 2.0, 0.5, ndof / fma(t, t, ndof))?, t, ndof))
}
pub fn Covariance_getSignificanceOfOneVariance(me: &Covariance, index: integer, sigmasq: f64) -> R<(f64, f64, f64)> {
    checkOneIndex(me, index)?;
    let var = varianza(me, index);
    let ndof = me.numberOfObservations - 1.0;
    if !(var > 0.0) { return Ok((undefined, undefined, ndof)) }
    let chisq = if sigmasq > 0.0 { ndof * var / sigmasq } else { ndof };
    Ok((NUMchiSquareQ(chisq, ndof), chisq, ndof))
}
pub fn Covariance_getSignificanceOfVariancesRatio(me: &Covariance, index1: integer, index2: integer, ratio: f64) -> R<(f64, f64, f64)> {
    checkTwoIndices(me, index1, index2)?;
    let ndof = me.numberOfObservations - 1.0;
    let (var1, var2) = (varianza(me, index1), varianza(me, index2));
    if !(var1 > 0.0 && var2 > 0.0) { return Ok((undefined, undefined, ndof)) }
    let f = var1 / var2 / ratio;
    let ratio2 = if var2 > var1 { var2 / var1 * ratio } else { f };
    let mut prob = 2.0 * NUMfisherQ(ratio2, ndof, ndof);
    if prob > 1.0 { prob = 2.0 - prob }
    Ok((prob, f, ndof))
}
