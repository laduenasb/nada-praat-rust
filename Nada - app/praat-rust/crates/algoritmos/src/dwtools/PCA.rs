// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/PCA.cpp, dwtools/Eigen_and_SSCP.cpp y dwtools/Eigen_and_Procrustes.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwsys::Eigen::*;
use crate::dwtools::{Configuration::*, Covariance::*, Procrustes::*, TableOfReal_extensions::*, SSCP::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::clases::{Configuration, Covariance, Eigen, Matrix, Procrustes, TableOfReal, PCA, SSCP};

pub fn PCA_create(numberOfComponents: integer, dimension: integer) -> PCA {
    let mut me = PCA::default();
    Eigen_init(&mut me, numberOfComponents, dimension);
    me.labels = vec![None; dimension as usize];
    me.centroid = vec![0.0; dimension as usize];
    me
}
pub fn PCA_setNumberOfObservations(me: &mut PCA, n: integer) { me.numberOfObservations = n }
pub fn PCA_getNumberOfObservations(me: &PCA) -> integer { me.numberOfObservations }
/// (probabilidad, chi cuadrado, grados de libertad). El intervalo por omisión (0, 0) da «undefined», como en Praat.
pub fn PCA_getEqualityOfEigenvalues(me: &PCA, mut from: integer, mut to: integer, conservative: bool) -> (f64, f64, f64) {
    if from == 0 && to == 0 { to = 1; from = me.numberOfEigenvalues }
    if !(from < to && from > 0 && to <= me.numberOfEigenvalues) { return (undefined, undefined, undefined) }
    let (mut sum, mut sumln) = (0.0, 0.0);
    let mut i = from;
    while i <= to {
        let e = me.eigenvalues[i as usize - 1];
        if e <= 0.0 { break }
        sum += e;
        sumln += log(e);
        i += 1;
    }
    if sum == 0.0 { return (undefined, undefined, undefined) }
    let r = i - from;
    let rf = r as f64;
    let mut n = (me.numberOfObservations - 1) as f64;
    if conservative { n -= from as f64 + (r * (2 * r + 1) + 2) as f64 / (6.0 * rf) }
    let df = (r * (r + 1) / 2 - 1) as f64;
    let chisq = n * fma(rf, log(sum / rf), -sumln);
    (NUMchiSquareQ(chisq, df), chisq, df)
}
pub fn PCA_to_Eigen(me: &PCA) -> Eigen {
    let mut thee = Eigen_create(me.numberOfEigenvalues, me.dimension);
    thee.eigenvectors = me.eigenvectors.clone();
    thee.eigenvalues = me.eigenvalues.clone();
    thee
}
fn MAT_to_PCA(m: &MAT, byColumns: bool) -> R<PCA> {
    (|| {
        require(NUMdefined(&m.cells), || "All matrix elements should be defined.".into())?;
        require(NUMnorm_MAT(m, 2.0) > 0.0, || "Not all values in your table should be zero.".into())?;
        require(m.nrow > 1, || "The number of rows should be larger than 1.".into())?;
        let mut c = if byColumns { transpose_MAT(m) } else { m.clone() };
        let mut thee = PCA::default();
        thee.centroid = columnMeans_VEC(&c);
        for i in 1..=c.nrow { for (x, m) in c.row_mut(i).iter_mut().zip(&thee.centroid) { *x -= m } }
        Eigen_initFromSquareRoot(&mut thee, &c)?;
        thee.labels = vec![None; c.ncol];
        PCA_setNumberOfObservations(&mut thee, c.nrow as integer);
        let f = 1.0 / (c.nrow as f64 - 1.0);
        for e in &mut thee.eigenvalues { *e *= f }
        Ok(thee)
    })().context(|| format!("No PCA created from {}", if byColumns { "columns." } else { "rows." }))
}
pub fn TableOfReal_to_PCA_byRows(me: &TableOfReal) -> R<PCA> {
    let mut thee = MAT_to_PCA(&me.data, false).context(|| format!("{}: PCA not created.", messageName(me)))?;
    thee.labels = me.columnLabels.clone();
    Ok(thee)
}
pub fn Matrix_to_PCA_byColumns(me: &Matrix) -> R<PCA> { MAT_to_PCA(&me.z, true).context(|| format!("{}: no PCA created from columns.", messageName(me))) }
pub fn Matrix_to_PCA_byRows(me: &Matrix) -> R<PCA> { MAT_to_PCA(&me.z, false).context(|| format!("{}: no PCA created from rows.", messageName(me))) }
fn dimensiones(me: &PCA, thee: &TableOfReal, n: integer) -> R<integer> {
    require(thee.numberOfColumns as usize == me.eigenvectors.ncol, || format!("The number of columns in the TableOfReal ({}) should match the length of the eigenvectors of the PCA ({}).", thee.numberOfColumns, me.eigenvectors.ncol))?;
    Ok(if n == 0 || n > me.numberOfEigenvalues { me.numberOfEigenvalues } else { n })
}
pub fn PCA_TableOfReal_to_TableOfReal_zscores(me: &PCA, thee: &TableOfReal, n: integer) -> R<TableOfReal> {
    (|| {
        let n = dimensiones(me, thee, n)?;
        let mut him = TableOfReal_create(thee.numberOfRows, n)?;
        for i in 1..=thee.data.nrow {
            for j in 1..=n as usize {
                let sigma = Largo::from(me.eigenvalues[j - 1].sqrt());
                let mut r = Largo::from(0.0);
                for k in 1..=me.dimension as usize { r += Largo::from(me.eigenvectors[(j, k)] * (thee.data[(i, k)] - me.centroid[k - 1])) / sigma }
                him.data[(i, j)] = r.into();
            }
        }
        him.rowLabels = thee.rowLabels.clone();
        TableOfReal_setSequentialColumnLabels(&mut him, 0, 0, "pc", 1, 1)?;
        Ok(him)
    })().context(|| "TableOfReal (zscores) not created from PCA & TableOfReal.".into())
}
pub fn PCA_TableOfReal_to_TableOfReal_projectRows(me: &PCA, thee: &TableOfReal, n: integer) -> R<TableOfReal> {
    (|| {
        let n = dimensiones(me, thee, n)?;
        let mut him = TableOfReal_deMAT(mul_MAT(&thee.data, &transpose_MAT(&banda(&me.eigenvectors, 1, n))))?;
        him.rowLabels = thee.rowLabels.clone();
        TableOfReal_setSequentialColumnLabels(&mut him, 0, 0, "pc", 1, 1)?;
        Ok(him)
    })().context(|| "TableOfReal not created from PCA & TableOfReal.".into())
}
pub fn PCA_TableOfReal_to_Configuration(me: &PCA, thee: &TableOfReal, n: integer) -> R<Configuration> {
    let t = PCA_TableOfReal_to_TableOfReal_projectRows(me, thee, n).context(|| "Configuration not created from PCA & TableOfReal.".into())?;
    let mut him = Configuration_create(t.numberOfRows, t.numberOfColumns)?;
    him.base = t;
    Ok(him)
}
pub fn PCA_Configuration_to_TableOfReal_reconstruct(me: &PCA, thee: &Configuration) -> R<TableOfReal> {
    (|| {
        require(thee.numberOfColumns <= me.numberOfEigenvalues, || "The number of columns in the Configuration should not exceed the number of eigenvectors in the PCA.".into())?;
        let mut him = TableOfReal_deMAT(mul_MAT(&thee.data, &banda(&me.eigenvectors, 1, thee.numberOfColumns)))?;
        him.columnLabels = me.labels.clone();
        him.rowLabels = thee.rowLabels.clone();
        Ok(him)
    })().context(|| "TableOfReal not reconstructed.".into())
}
pub fn PCA_TableOfReal_getFractionVariance(me: &PCA, thee: &TableOfReal, from: integer, to: integer) -> f64 {
    if from < 1 || from > to || to > thee.numberOfColumns { return undefined }
    TableOfReal_to_SSCP(thee, 0, 0, 0, 0).and_then(|s| Eigen_SSCP_project(me, &s)).map_or(undefined, |s| SSCP_getFractionVariation(&s, from, to))
}
/// Configuration_create gasta números aleatorios antes de recibir los coeficientes, como en Praat.
pub fn PCA_to_TableOfReal_reconstruct1(me: &PCA, coefficients: &[f64]) -> R<TableOfReal> {
    (|| {
        require(coefficients.len() == me.numberOfEigenvalues as usize, || format!("The number of coefficients should equal the number of eigenvectors ({}).", me.numberOfEigenvalues))?;
        let mut c = Configuration_create(1, coefficients.len() as integer)?;
        c.data.cells = coefficients.to_vec();
        PCA_Configuration_to_TableOfReal_reconstruct(me, &c)
    })().context(|| format!("{} not reconstructed.", messageName(me)))
}
pub fn Eigen_SSCP_project(me: &Eigen, thee: &SSCP) -> R<SSCP> {
    require(thee.numberOfRows == me.dimension, || "Dimensions don't agree.".into()).context(|| "SSCP not projected.".into())?;
    let mut him = SSCP_create(me.numberOfEigenvalues);
    him.data = MATmul3_XYsXt(&me.eigenvectors, &thee.data);
    him.centroid = mul_VEC_mv(&me.eigenvectors, &thee.centroid);
    him.numberOfObservations = SSCP_getNumberOfObservations(thee);
    Ok(him)
}
pub fn Eigen_Covariance_project(me: &Eigen, thee: &Covariance) -> R<Covariance> {
    require(thee.numberOfRows == me.dimension, || "Dimensions should agree.".into()).context(|| "Covariance not projected.".into())?;
    let mut him = Covariance_create(me.numberOfEigenvalues);
    him.base = Eigen_SSCP_project(me, thee)?;
    Ok(him)
}
pub fn Eigens_to_Procrustes(me: &Eigen, thee: &Eigen, evec_from: integer, evec_to: integer) -> R<Procrustes> {
    (|| {
        require(me.dimension == thee.dimension, || "The eigenvectors should have the same dimension.".into())?;
        require(evec_from <= evec_to && evec_from > 0 && evec_to <= me.numberOfEigenvalues.min(thee.numberOfEigenvalues), || "Eigenvector range is too large.".into())?;
        let mut him = Procrustes_create(evec_to - evec_from + 1)?;
        let t = |e: &Eigen| transpose_MAT(&banda(&e.eigenvectors, evec_from, evec_to));
        him.r = NUMprocrustes(&t(me), &t(thee), false)?.0;
        Ok(him)
    })().context(|| "Procrustes not created from Eigens.".into())
}
