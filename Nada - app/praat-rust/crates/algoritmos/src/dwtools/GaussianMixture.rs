// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/GaussianMixture.cpp (David Weenink 2011-2024). Sin los dibujos.
use crate::comun::*;
use crate::dwtools::{ClassificationTable::*, Covariance::*, SSCP::*, TableOfReal_extensions::*};
use crate::fon::Matrix_create;
use crate::stat::*;
use crate::tabla::*;
use praat_melder::progreso::{avisa, Progreso};
use praat_numeros::*;
use praat_objetos::clases::{ClassificationTable, Correlation, Covariance, CovarianceList, GaussianMixture, Matrix, Table, TableOfReal, PCA};
use praat_objetos::enums::{kGaussianMixtureCriterion, kGaussianMixtureStorage};
use praat_objetos::thing::Data;

pub fn covs(me: &GaussianMixture) -> Vec<&Covariance> { me.covariances.iter().flat_map(|l| &l.items).map(|x| x.as_any().downcast_ref().expect("Covariance")).collect() }
fn covs_mut(me: &mut GaussianMixture) -> Vec<&mut Covariance> { me.covariances.iter_mut().flat_map(|l| &mut l.items).map(|x| x.as_any_mut().downcast_mut().expect("Covariance")).collect() }
fn cov_mut(me: &mut GaussianMixture, i: integer) -> &mut Covariance { covs_mut(me).swap_remove(i as usize - 1) }
fn enRango(me: &GaussianMixture, component: integer) -> R<()> { require(component > 0 && component <= me.numberOfComponents, || format!("The component number should be in the range from 1 to {}.", me.numberOfComponents)) }

fn GaussianMixture_getNumberOfParametersInComponent(me: &GaussianMixture) -> integer {
    let c = covs(me)[0];
    if c.numberOfRows == 1 { 2 * c.numberOfColumns } else { c.numberOfColumns * (c.numberOfColumns + 3) / 2 }
}
fn GaussianMixture_getLikelihoodValue(me: &GaussianMixture, probabilities: &MAT, criterion: kGaussianMixtureCriterion) -> R<f64> {
    require(probabilities.ncol as integer == me.numberOfComponents, || "The number of columns in the probabilities should equal the number of components.".into())?;
    let numberOfData = probabilities.nrow as f64;
    require(probabilities.nrow as integer > me.numberOfComponents, || "The number of rows in the probabilities should be larger than the number of components.".into())?;
    let L = |x: f64| Largo::from(x);
    let mut lnp = L(0.0);
    if criterion == kGaussianMixtureCriterion::COMPLETE_DATA_ML {
        for i in 1..=probabilities.nrow {
            let (mut psum, mut lnsum) = (L(0.0), L(0.0));
            for (m, p) in me.mixingProbabilities.iter().zip(probabilities.row(i)) { let pp = L(m * p); psum += pp; lnsum += pp * pp.logl() }
            if psum.f64() > 0.0 { lnp += lnsum / psum }
        }
        return Ok(lnp.f64());
    }
    for i in 1..=probabilities.nrow { let p = NUMinner(&me.mixingProbabilities, probabilities.row(i)); if p > 0.0 { lnp += L(log(p)) } }
    let npc = GaussianMixture_getNumberOfParametersInComponent(me) as f64;
    let npt = npc * me.numberOfComponents as f64;
    Ok(match criterion {
        kGaussianMixtureCriterion::MESSAGE_LENGTH => {
            let (mut logmpn, mut n) = (L(0.0), 0);
            for m in &me.mixingProbabilities { if *m > 0.0 { logmpn += L(log(*m)); n += 1 } }
            lnp - L(0.5 * n as f64 * (npc + 1.0) * (log(numberOfData / 12.0) + 1.0)) - L(0.5 * npc) * logmpn
        }
        kGaussianMixtureCriterion::BAYES_INFORMATION => L(2.0) * lnp - L(npt * log(numberOfData)),
        kGaussianMixtureCriterion::AKAIKE_INFORMATION => L(2.0) * (lnp - L(npt)),
        kGaussianMixtureCriterion::AKAIKE_CORRECTED => L(2.0) * (lnp - L(npt * (numberOfData / (numberOfData - npt - 1.0)))),
        _ => lnp,
    }.f64())
}
fn GaussianMixture_getResponsibilities(me: &GaussianMixture, probabilities: &MAT, componentToUpdate: integer, responsibilities: &mut MAT) -> R<()> {
    require(responsibilities.nrow == probabilities.nrow && responsibilities.ncol == probabilities.ncol, || "The responsibilities and the probabilities should have the same dimensions.".into())?;
    require(responsibilities.ncol as integer == me.numberOfComponents, || "The number of columns of the responsibilities should equal the number of components.".into())?;
    for c in cuales(me, componentToUpdate) { for i in 1..=probabilities.nrow { responsibilities[(i, c)] = probabilities[(i, c)] * me.mixingProbabilities[c - 1] } }
    MATnormalizeRows_inplace(responsibilities, 1.0, 1.0);
    Ok(())
}
fn cuales(me: &GaussianMixture, componentToUpdate: integer) -> std::ops::RangeInclusive<usize> { if componentToUpdate == 0 { 1..=me.numberOfComponents as usize } else { componentToUpdate as usize..=componentToUpdate as usize } }
fn GaussianMixture_updateComponent(me: &mut GaussianMixture, component: integer, data: &MAT, responsibilities: &MAT) -> R<()> {
    let numberOfData = data.nrow;
    require(me.dimension as usize == data.ncol, || "The number of columns in the data and the dimension of the GaussianMixture should be equal.".into())?;
    require(me.numberOfComponents as usize == responsibilities.ncol, || "The number of components and the number of columns in the responsibilities should conform.".into())?;
    require(responsibilities.nrow == numberOfData, || "The number of rows in the data and the responsibilities should conform.".into())?;
    enRango(me, component)?;
    let mezcla = me.mixingProbabilities[component as usize - 1];
    let r = crate::comun::columna(responsibilities, component);
    let thee = cov_mut(me, component);
    thee.centroid.fill(0.0);
    for (i, r) in r.iter().enumerate() { for (c, x) in thee.centroid.iter_mut().zip(data.row(i + 1)) { *c = fma(*r, *x, *c) } }
    let total = NUMsum(&r);
    for c in &mut thee.centroid { *c /= total }
    thee.data.cells.fill(0.0);
    for (i, r) in r.iter().enumerate() {
        let dif: Vec<f64> = data.row(i + 1).iter().zip(&thee.centroid).map(|(x, c)| x - c).collect();
        if thee.numberOfRows == 1 { for (x, d) in thee.data.cells.iter_mut().zip(&dif) { *x = fma(*r, d * d, *x) } }
        else { for (x, o) in thee.data.cells.iter_mut().zip(&outer_MAT(&dif, &dif).cells) { *x = fma(*r, *o, *x) } }
    }
    for x in &mut thee.data.cells { *x /= total }
    thee.numberOfObservations = mezcla * numberOfData as f64;
    Ok(())
}
fn GaussianMixture_setDefaultMixtureNames(me: &mut GaussianMixture) { for (i, c) in covs_mut(me).into_iter().enumerate() { c.thing_mut().name = Some(format!("c{}", i + 1)) } }
fn GaussianMixture_addCovarianceFraction(me: &mut GaussianMixture, component: integer, him: &Covariance, fraction: f64) -> R<()> {
    enRango(me, component)?;
    let thee = cov_mut(me, component);
    require(thee.numberOfColumns == him.numberOfColumns, || "The dimension of the Covariance should equal the dimension of the covariances in the GaussianMixture.".into())?;
    let suya = |i: usize| if him.numberOfRows == 1 { him.data[(1, i)] } else { him.data[(i, i)] };
    let n = thee.data.ncol;
    if thee.numberOfRows == 1 { for i in 1..=n { thee.data[(1, i)] = fma(fraction, suya(i), thee.data[(1, i)]) } }
    else if him.numberOfRows == 1 { for i in 1..=n { thee.data[(i, i)] += suya(i) } }   // sin `fraction`, como en el original
    else { for (x, y) in thee.data.cells.iter_mut().zip(&him.data.cells) { *x = fma(*y, fraction, *x) } }
    Ok(())
}
fn GaussianMixture_setColumnLabelsFromTableOfReal(me: &mut GaussianMixture, thee: &TableOfReal) { for c in covs_mut(me) { c.columnLabels = thee.columnLabels.clone() } }
fn Covariance_into_Covariance(me: &Covariance, thee: &mut Covariance) -> R<()> {
    require(me.numberOfColumns == thee.numberOfColumns, || "Dimensions should be equal.".into())?;
    SSCP_unExpand(thee);
    thee.numberOfObservations = me.numberOfObservations;
    thee.centroid = me.centroid.clone();
    thee.columnLabels = me.columnLabels.clone();
    if me.numberOfRows == thee.numberOfRows { thee.rowLabels = me.rowLabels.clone(); thee.data = me.data.clone() }
    else { for i in 1..=me.data.nrow { for j in i..=me.data.ncol { if j - i < thee.data.nrow { thee.data[(j - i + 1, j)] = me.data[(i, j)] } } } }
    Ok(())
}
pub fn GaussianMixture_criterionText(criterion: kGaussianMixtureCriterion) -> &'static str {
    match criterion {
        kGaussianMixtureCriterion::LIKELIHOOD => "(1/n)*Likelihood",
        kGaussianMixtureCriterion::MESSAGE_LENGTH => "(1/n)*Messagelength",
        kGaussianMixtureCriterion::BAYES_INFORMATION => "(1/n)*BayesInformation",
        kGaussianMixtureCriterion::AKAIKE_INFORMATION => "(1/n)*AkaikeInformation",
        kGaussianMixtureCriterion::AKAIKE_CORRECTED => "(1/n)*AkaikeCorrected",
        kGaussianMixtureCriterion::COMPLETE_DATA_ML => "(1/n)*CompleteDataML",
        _ => "???",
    }
}
pub fn GaussianMixture_removeUnsupportedComponents(me: &mut GaussianMixture) {
    for i in (0..me.numberOfComponents as usize).rev() {
        if me.mixingProbabilities[i] <= 0.0 { me.covariances.as_mut().unwrap().items.remove(i); me.mixingProbabilities.remove(i); me.numberOfComponents -= 1 }
    }
}
pub fn GaussianMixture_create(numberOfComponents: integer, dimension: integer, storage: kGaussianMixtureStorage) -> GaussianMixture {
    let mut me = GaussianMixture::default();
    me.numberOfComponents = numberOfComponents;
    me.dimension = dimension;
    me.mixingProbabilities = vec![1.0 / numberOfComponents as f64; numberOfComponents as usize];
    let mut l = CovarianceList::default();
    for _ in 0..numberOfComponents { l.items.push(Box::new(Covariance_create_reduceStorage(dimension, storage == kGaussianMixtureStorage::DIAGONALS))) }
    me.covariances = Some(Box::new(l));
    GaussianMixture_setDefaultMixtureNames(&mut me);
    me
}
/// Rellena `c` y devuelve el nombre de la componente sorteada.
pub fn GaussianMixture_generateOneVector_inline(me: &mut GaussianMixture, c: &mut [f64], buf: &mut [f64]) -> R<Option<String>> {
    let s = messageName(me);
    (|| {
        let p = NUMrandomUniform(0.0, 1.0);
        let component = NUMgetIndexFromProbability(&me.mixingProbabilities, p);
        let thee = cov_mut(me, component);
        if thee.numberOfRows == 1 { for (i, c) in c.iter_mut().enumerate() { *c = NUMrandomGauss(thee.centroid[i], sqrt(thee.data.cells[i])) } }
        else {
            if thee.pca.is_none() { SSCP_expandWithPCA(thee)? }
            Covariance_PCA_generateOneVector_inline(thee, thee.pca.as_ref().unwrap(), c, buf)?;
        }
        Ok(thee.thing().name.clone())
    })().context(|| format!("{s}: vector not generated."))
}
pub fn TableOfReal_to_GaussianMixture_fromRowLabels(me: &TableOfReal, storage: kGaussianMixtureStorage) -> R<GaussianMixture> {
    (|| {
        let dist = distribucion(&me.rowLabels)?;
        let mut thee = GaussianMixture_create(dist.numberOfRows, me.numberOfColumns, storage);
        GaussianMixture_setColumnLabelsFromTableOfReal(&mut thee, me);
        for i in 1..=dist.numberOfRows {
            let label = dist.rowLabels[i as usize - 1].clone().unwrap_or_default();
            let filas: Vec<usize> = (0..me.data.nrow).filter(|k| me.rowLabels[*k].as_deref().unwrap_or("") == label).collect();
            let mut tab = TableOfReal_create(filas.len() as integer, me.numberOfColumns)?;
            tab.columnLabels = me.columnLabels.clone();
            for (k, f) in filas.iter().enumerate() { tab.rowLabels[k] = me.rowLabels[*f].clone(); tab.data.row_mut(k + 1).copy_from_slice(me.data.row(f + 1)) }
            let cov = TableOfReal_to_Covariance(&tab)?;
            let suya = cov_mut(&mut thee, i);
            Covariance_into_Covariance(&cov, suya)?;
            suya.thing_mut().name = Some(label);
        }
        thee.mixingProbabilities = dist.data.cells.iter().map(|x| x / me.numberOfRows as f64).collect();
        Ok(thee)
    })().context(|| format!("{}: no GaussianMixture created.", messageName(me)))
}
pub fn GaussianMixture_to_Covariance_between(me: &GaussianMixture) -> R<Covariance> { CovarianceList_to_Covariance_between(&covs(me)) }
pub fn GaussianMixture_to_Covariance_within(me: &GaussianMixture) -> R<Covariance> { CovarianceList_to_Covariance_within(&covs(me)) }
pub fn GaussianMixture_to_Covariance_total(me: &GaussianMixture) -> R<Covariance> {
    (|| {
        let mut thee = GaussianMixture_to_Covariance_between(me)?;
        let within = GaussianMixture_to_Covariance_within(me)?;
        for (x, y) in thee.data.cells.iter_mut().zip(&within.data.cells) { *x += y }
        Ok(thee)
    })().context(|| format!("{}: no Covariance (total) created.", messageName(me)))
}
pub fn GaussianMixture_extractComponent(me: &GaussianMixture, component: integer) -> R<Covariance> {
    require(component > 0 && component <= me.numberOfComponents, || format!("The component should be in the range from 1 to {}.", me.numberOfComponents)).context(|| format!("{}: no component extracted.", messageName(me)))?;
    Ok(covs(me)[component as usize - 1].clone())
}
pub fn GaussianMixture_extractMixingProbabilities(me: &GaussianMixture) -> R<TableOfReal> {
    let mut thee = TableOfReal_create(me.numberOfComponents, 2).context(|| format!("{}: no mixing probabilities extracted.", messageName(me)))?;
    TableOfReal_setColumnLabel(&mut thee, 1, Some("componentProbability"));
    TableOfReal_setColumnLabel(&mut thee, 2, Some("numberOfObservations"));
    for (i, c) in covs(me).iter().enumerate() {
        thee.data[(i + 1, 1)] = me.mixingProbabilities[i];
        thee.data[(i + 1, 2)] = c.numberOfObservations;
        thee.rowLabels[i] = c.thing().name.clone();
    }
    Ok(thee)
}
pub fn GaussianMixture_extractCentroids(me: &GaussianMixture) -> R<TableOfReal> {
    let mut thee = TableOfReal_create(me.numberOfComponents, me.dimension).context(|| format!("{}: no centroid extracted.", messageName(me)))?;
    for (i, c) in covs(me).iter().enumerate() {
        if i == 0 { thee.columnLabels = c.columnLabels.clone() }
        thee.rowLabels[i] = c.thing().name.clone();
        thee.data.row_mut(i + 1).copy_from_slice(&c.centroid);
    }
    Ok(thee)
}
pub fn GaussianMixture_to_PCA(me: &GaussianMixture) -> R<PCA> { GaussianMixture_to_Covariance_total(me).and_then(|c| SSCP_to_PCA(&c)).context(|| format!("{}: no PCA calculated.", messageName(me))) }
/// [xmin, xmax, ymin, ymax]
pub fn GaussianMixture_getIntervalsAlongDirections(me: &GaussianMixture, d1: integer, d2: integer, nsigmas: f64) -> R<[f64; 4]> {
    require(d1 > 0 && d1 <= me.dimension && d2 > 0 && d2 <= me.dimension, || format!("The directions should be in the range from 1 to {}.", me.dimension))?;
    let l = SSCPList_extractTwoDimensions(&comoSSCPs(me), d1, d2);
    SSCPList_getEllipsesBoundingBoxCoordinates(&sscps(&l), -nsigmas, false)
}
fn comoSSCPs(me: &GaussianMixture) -> Vec<&praat_objetos::clases::SSCP> { covs(me).into_iter().map(|c| &**c).collect() }
pub fn GaussianMixture_getIntervalAlongDirection(me: &GaussianMixture, d: integer, nsigmas: f64) -> R<(f64, f64)> { GaussianMixture_getIntervalsAlongDirections(me, d, d, nsigmas).map(|x| (x[0], x[1])) }
pub fn GaussianMixture_PCA_getIntervalsAlongDirections(me: &GaussianMixture, thee: &PCA, d1: integer, d2: integer, nsigmas: f64) -> R<[f64; 4]> {
    require(me.dimension == thee.dimension, || "The dimensions should agree.".into())?;
    require(d1 >= 1 && d1 <= me.dimension && d2 >= 1 && d2 <= me.dimension, || format!("The dimensions should be in the range from 1 to {}.", me.dimension))?;
    let l = SSCPList_toTwoDimensions(&comoSSCPs(me), thee.eigenvectors.row(d1 as usize), thee.eigenvectors.row(d2 as usize));
    SSCPList_getEllipsesBoundingBoxCoordinates(&sscps(&l), -nsigmas, false)
}
pub fn GaussianMixture_PCA_getIntervalAlongDirection(me: &GaussianMixture, thee: &PCA, d: integer, nsigmas: f64) -> R<(f64, f64)> { GaussianMixture_PCA_getIntervalsAlongDirections(me, thee, d, d, nsigmas).map(|x| (x[0], x[1])) }
pub fn GaussianMixture_initialGuess(me: &mut GaussianMixture, thee: &TableOfReal) -> R<()> {
    let s = messageName(me);
    (|| {
        let cov_t = TableOfReal_to_Covariance(thee)?;
        for j in 1..=thee.data.ncol {
            let c = crate::comun::columna(&thee.data, j as integer);
            let (min, max) = (NUMmin_e(&c)?, NUMmax_e(&c)?);
            for c in covs_mut(me) { c.centroid[j - 1] = NUMrandomUniform(min, max) }
        }
        let escala = 1.0 / (10 * thee.numberOfColumns) as f64;
        for c in covs_mut(me) { for i in 1..=c.data.ncol { let f = if c.numberOfRows == 1 { 1 } else { i }; c.data[(f, i)] = escala * cov_t.data[(i, i)] } }
        Ok(())
    })().context(|| format!("{s} & {}: no initial guess possible.", messageName(thee)))
}
pub fn GaussianMixture_TableOfReal_to_ClassificationTable(me: &mut GaussianMixture, thee: &TableOfReal) -> R<ClassificationTable> {
    (|| {
        let mut him = ClassificationTable_create(thee.numberOfRows, me.numberOfComponents)?;
        for (i, c) in covs_mut(me).into_iter().enumerate() { SSCP_expandWithLowerCholeskyInverse(c); him.columnLabels[i] = c.thing().name.clone() }
        let ln2pid = -0.5 * me.dimension as f64 * log(NUM2pi);
        for i in 1..=thee.data.nrow {
            let mut psum = Largo::from(0.0);
            for (k, c) in covs(me).iter().enumerate() {
                let dsq = NUMmahalanobisDistanceSquared(&c.lowerCholeskyInverse, thee.data.row(i), &c.centroid);
                let p = me.mixingProbabilities[k] * exp(fma(-0.5, c.lnd + dsq, ln2pid));
                him.data[(i, k + 1)] = p;
                psum += Largo::from(p);
            }
            // Praat pone el mínimo siempre en la última componente, no en la mayor.
            if psum.f64() == 0.0 { him.data[(i, me.numberOfComponents as usize)] = f64::MIN_POSITIVE }
            him.rowLabels[i - 1] = thee.rowLabels[i - 1].clone();
        }
        Ok(him)
    })().context(|| "No ClassificationTable created from GaussianMixture & TableOfReal.".into())
}
/// Con covarianzas diagonales de más de una dimensión Praat lee fuera de la matriz; aquí es un error.
pub fn GaussianMixture_splitComponent(me: &mut GaussianMixture, component: integer) -> R<()> {
    let s = messageName(me);
    (|| {
        require(component > 0 && component <= me.numberOfComponents, || format!("The component should be in [1, {}].", me.numberOfComponents))?;
        let (n, dimension, mezcla) = (me.numberOfComponents, me.dimension as usize, me.mixingProbabilities[component as usize - 1]);
        let thee = cov_mut(me, component);
        require(thee.numberOfRows > 1 || dimension == 1, || "Diagonal covariances cannot be split.".into())?;
        SSCP_expandWithPCA(thee)?;
        let (mut cov1, mut cov2) = (thee.clone(), thee.clone());
        SSCP_unExpandPCA(&mut cov1);
        SSCP_unExpandPCA(&mut cov2);
        let (m1, m2) = (0.5 * mezcla, 0.5 * mezcla);
        let mp12 = m1 / m2;
        let factor1 = (0.5 - 0.5 * 0.5 * 0.5 - 1.0) / 0.5 + 1.0;
        let factor2 = (0.5 * 0.5 * 0.5 - 0.5 - 0.5 * 0.5) / 0.5 + 1.0;
        let pca = thee.pca.as_ref().unwrap();
        let ev = pca.eigenvectors.row(1);
        let d2 = pca.eigenvalues[0];
        for i in 0..dimension {
            cov1.centroid[i] = fma(-((1.0 / sqrt(mp12)) * sqrt(d2) * 0.5), ev[i], cov1.centroid[i]);
            cov2.centroid[i] = fma(sqrt(mp12) * sqrt(d2) * 0.5, ev[i], cov2.centroid[i]);
            // Una sola dimensión: Praat escribe en la primera covarianza lo que era para la segunda.
            if thee.numberOfRows == 1 { cov1.data[(1, 1)] = fma(cov2.data[(1, 1)], mp12, factor2 * d2); break }
            for j in i..dimension {
                let c = (i + 1, j + 1);
                let x = fma(factor1 * d2 * ev[i], ev[j], cov1.data[c] / mp12);
                let y = fma(cov2.data[c], mp12, factor2 * d2 * ev[i] * ev[j]);
                (cov1.data[c], cov1.data[(j + 1, i + 1)], cov2.data[c], cov2.data[(j + 1, i + 1)]) = (x, x, y, y);
            }
        }
        cov1.numberOfObservations *= 0.5;
        cov2.numberOfObservations *= 0.5;
        let nombre = format!("{}-{}", cov2.thing().name.clone().unwrap_or_default(), n + 1);
        cov2.thing_mut().name = Some(nombre);
        let l = &mut me.covariances.as_mut().unwrap().items;
        l.push(Box::new(cov2));
        l[component as usize - 1] = Box::new(cov1);
        me.numberOfComponents += 1;
        me.mixingProbabilities[component as usize - 1] = m1;
        me.mixingProbabilities.push(m2);
        Ok(())
    })().context(|| format!("{s}: component {component} cannot be split."))
}
pub fn GaussianMixture_TableOfReal_getComponentProbabilities(me: &mut GaussianMixture, thee: &TableOfReal, componentToUpdate: integer, probabilities: &mut MAT) -> R<()> {
    let s = messageName(me);
    (|| {
        require(probabilities.nrow as integer == thee.numberOfRows, || "The number of rows in the TableOfReal and the probabilities should be equal.".into())?;
        require(probabilities.ncol as integer == me.numberOfComponents, || "The number of columns in the TableOfReal and the probabilities should be equal.".into())?;
        require(me.dimension == thee.numberOfColumns, || "The number of columns in the TableOfReal and the dimension of the GaussianMixture should be equal.".into())?;
        require(componentToUpdate >= 0 && componentToUpdate <= me.numberOfComponents, || format!("The component number should be in the interval from 0 to {}", me.numberOfComponents))?;
        let ln2pid = me.dimension as f64 * log(NUM2pi);
        for k in cuales(me, componentToUpdate) {
            let c = cov_mut(me, k as integer);
            SSCP_expandWithLowerCholeskyInverse(c);
            for i in 1..=thee.data.nrow {
                let dsq = NUMmahalanobisDistanceSquared(&c.lowerCholeskyInverse, thee.data.row(i), &c.centroid);
                let p = exp(-0.5 * (ln2pid + c.lnd + dsq));
                probabilities[(i, k)] = if 1e-300 < p { p } else { 1e-300 };
            }
        }
        Ok(())
    })().context(|| format!("{s} & {}: no component probabilies could be calculated.", messageName(thee)))
}
pub fn GaussianMixture_TableOfReal_getResponsilities(me: &mut GaussianMixture, thee: &TableOfReal, responsibilities: &mut MAT) -> R<()> {
    require(responsibilities.nrow as integer == thee.numberOfRows, || "The number of rows in the TableOfReal and the responsibilities should be equal.".into())?;
    require(responsibilities.ncol as integer == me.numberOfComponents, || "The number of columns in the TableOfReal and the responsibilities should be equal.".into())?;
    require(me.dimension == thee.numberOfColumns, || "The number of columns in the TableOfReal and the dimension of the GaussianMixture should be equal.".into())?;
    let mut p = responsibilities.clone();
    GaussianMixture_TableOfReal_getComponentProbabilities(me, thee, 0, &mut p)?;
    GaussianMixture_getResponsibilities(me, &p, 0, responsibilities)
}
pub fn GaussianMixture_TableOfReal_to_TableOfReal_probabilities(me: &mut GaussianMixture, thee: &TableOfReal) -> R<TableOfReal> {
    let s = messageName(me);
    (|| {
        require(me.dimension == thee.numberOfColumns, || "The number of columns in the TableOfReal and the dimension of the GaussianMixture should be equal.".into())?;
        let mut him = TableOfReal_create(thee.numberOfRows, me.numberOfComponents)?;
        him.rowLabels = thee.rowLabels.clone();
        TableOfReal_setSequentialColumnLabels(&mut him, 1, me.numberOfComponents, "c", 1, 1)?;
        GaussianMixture_TableOfReal_getComponentProbabilities(me, thee, 0, &mut him.data)?;
        Ok(him)
    })().context(|| format!("{s} & {}: no probabilies could be calculated.", messageName(thee)))
}
pub fn GaussianMixture_TableOfReal_to_TableOfReal_responsibilities(me: &mut GaussianMixture, thee: &TableOfReal) -> R<TableOfReal> {
    let s = messageName(me);
    (|| {
        let mut him = GaussianMixture_TableOfReal_to_TableOfReal_probabilities(me, thee)?;
        let p = him.data.clone();
        GaussianMixture_getResponsibilities(me, &p, 0, &mut him.data)?;
        Ok(him)
    })().context(|| format!("{s} & {}: no responsibilities could be calculated.", messageName(thee)))
}
pub fn GaussianMixture_expandPCA(me: &mut GaussianMixture) -> R<()> {
    for c in covs_mut(me) { require(c.numberOfRows > 1, || "Nothing to expand.".into())?; SSCP_expandWithPCA(c)? }
    Ok(())
}
pub fn GaussianMixture_unExpandPCA(me: &mut GaussianMixture) { for c in covs_mut(me) { SSCP_unExpandPCA(c) } }
pub fn GaussianMixture_TableOfReal_improveLikelihood(me: &mut GaussianMixture, thee: &TableOfReal, delta_lnp: f64, maxNumberOfIterations: integer, lambda: f64, criterion: kGaussianMixtureCriterion) -> R<()> {
    let s = messageName(me);
    (|| {
        require(thee.numberOfColumns == me.dimension, || "The number of columns and the dimension of the model should agree.".into())?;
        require(me.numberOfComponents < thee.numberOfRows / 2, || "Not enough data points.".into())?;
        let covg = TableOfReal_to_Covariance(thee)?;
        let mut probabilities = MAT::zero(thee.data.nrow, me.numberOfComponents as usize);
        let mut responsibilities = probabilities.clone();
        GaussianMixture_TableOfReal_getComponentProbabilities(me, thee, 0, &mut probabilities)?;
        let mut lnp = GaussianMixture_getLikelihoodValue(me, &probabilities, criterion)?;
        let mut iter = 0;
        let _progress = Progreso::nuevo("Improve likelihood...")?;
        let filas = thee.numberOfRows as f64;
        let lnp_start = lnp / filas;
        let criterionText = GaussianMixture_criterionText(criterion);
        // Un error dentro del bucle lo termina sin más.
        let mut vuelta = |me: &mut GaussianMixture| -> R<bool> {
            iter += 1;
            GaussianMixture_getResponsibilities(me, &probabilities, 0, &mut responsibilities)?;
            let previo = lnp;
            for c in 1..=me.numberOfComponents {
                GaussianMixture_updateComponent(me, c, &thee.data, &responsibilities)?;
                GaussianMixture_addCovarianceFraction(me, c, &covg, lambda)?;
            }
            me.mixingProbabilities = columnSums_VEC(&responsibilities);
            for m in &mut me.mixingProbabilities { *m *= 1.0 / responsibilities.nrow as f64 }
            GaussianMixture_TableOfReal_getComponentProbabilities(me, thee, 0, &mut probabilities)?;
            lnp = GaussianMixture_getLikelihoodValue(me, &probabilities, criterion)?;
            avisa(iter as f64 / maxNumberOfIterations as f64,
                &format!("{criterionText}: {}, L0: {}", d(lnp / filas), d(lnp_start)))?;
            let x = fabs(delta_lnp * previo);
            Ok(fabs(lnp - previo) > if x < NUMeps { NUMeps } else { x } && iter < maxNumberOfIterations)
        };
        while let Ok(true) = vuelta(me) {}
        // Praat solo corrige la primera fila de cada covarianza.
        for c in covs_mut(me) { if c.numberOfObservations > 1.5 { let f = c.numberOfObservations / (c.numberOfObservations - 1.0); for x in c.data.row_mut(1) { *x *= f } } }
        Ok(())
    })().context(|| format!("{s} & {}: likelihood cannot be improved.", messageName(thee)))
}
pub fn GaussianMixture_TableOfReal_getLikelihoodValue(me: &mut GaussianMixture, thee: &TableOfReal, criterion: kGaussianMixtureCriterion) -> R<f64> {
    let mut p = MAT::zero(thee.data.nrow, me.numberOfComponents as usize);
    GaussianMixture_TableOfReal_getComponentProbabilities(me, thee, 0, &mut p)?;
    GaussianMixture_getLikelihoodValue(me, &p, criterion)
}
pub fn TableOfReal_to_GaussianMixture_CEMM(me: &TableOfReal, minimumNumberOfComponents: integer, maximumNumberOfComponents: integer, storage: kGaussianMixtureStorage, maximumNumberOfIterations: integer, tolerance: f64) -> R<GaussianMixture> {
    TableOfReal_to_GaussianMixture_CEMM_con_informe(me, minimumNumberOfComponents, maximumNumberOfComponents, storage, maximumNumberOfIterations, tolerance, None)
}
pub fn TableOfReal_to_GaussianMixture_CEMM_con_informe(me: &TableOfReal, minimumNumberOfComponents: integer, maximumNumberOfComponents: integer, storage: kGaussianMixtureStorage, maximumNumberOfIterations: integer, tolerance: f64, informe: Option<fn(&str)>) -> R<GaussianMixture> {
    (|| {
        let mut thee = GaussianMixture_create(maximumNumberOfComponents, me.numberOfColumns, storage);
        GaussianMixture_setColumnLabelsFromTableOfReal(&mut thee, me);
        GaussianMixture_initialGuess(&mut thee, me)?;
        if maximumNumberOfIterations <= 0 { return Ok(thee) }
        GaussianMixture_TableOfReal_to_GaussianMixture_CEMM_con_informe(&thee, me, minimumNumberOfComponents, maximumNumberOfIterations, tolerance, informe)
    })().context(|| format!("{}GaussianMixture not created from TableOfReal.", messageName(me)))
}
pub fn GaussianMixture_TableOfReal_to_GaussianMixture_CEMM(me: &GaussianMixture, thee: &TableOfReal, minimumNumberOfComponents: integer, maxNumberOfIterations: integer, tolerance: f64) -> R<GaussianMixture> {
    GaussianMixture_TableOfReal_to_GaussianMixture_CEMM_con_informe(me, thee, minimumNumberOfComponents, maxNumberOfIterations, tolerance, None)
}

pub fn GaussianMixture_TableOfReal_to_GaussianMixture_CEMM_con_informe(me: &GaussianMixture, thee: &TableOfReal, minimumNumberOfComponents: integer, maxNumberOfIterations: integer, tolerance: f64, informe: Option<fn(&str)>) -> R<GaussianMixture> {
    (|| {
        require(thee.numberOfColumns == me.dimension, || "The number of columns in the TableOfReal and the dimension of the model should agree.".into())?;
        require(me.numberOfComponents < thee.numberOfRows / 2, || "Not enough data points.".into())?;
        let criterion = kGaussianMixtureCriterion::MESSAGE_LENGTH;
        let deleteWeakComponents = minimumNumberOfComponents > 0;
        let mut him = me.clone();
        let n = him.numberOfComponents as usize;
        let mut probabilities = MAT::zero(thee.data.nrow, n);
        let mut responsibilities = probabilities.clone();
        TableOfReal_to_Covariance(thee)?;
        let nparsd2 = if deleteWeakComponents { GaussianMixture_getNumberOfParametersInComponent(&him) as f64 / 2.0 } else { 0.0 };
        GaussianMixture_TableOfReal_getComponentProbabilities(&mut him, thee, 0, &mut probabilities)?;
        GaussianMixture_getResponsibilities(me, &probabilities, 0, &mut responsibilities)?;
        let mut lnew = GaussianMixture_getLikelihoodValue(&him, &probabilities, criterion)?;
        let _progress = Progreso::nuevo("Gaussian mixture...")?;
        let mut best = me.clone();
        let (mut iter, mut vivas, mut lmax) = (0, him.numberOfComponents, -1e308);
        if let Some(escribe) = informe {
            escribe(&format!("iter = 0, ML = {} {}", d(lnew / thee.numberOfRows as f64), GaussianMixture_criterionText(criterion)));
        }
        let quita = |p: &mut MAT, r: &mut MAT, c: usize| { for i in 1..=p.nrow { p[(i, c)] = 0.0; r[(i, c)] = 0.0 } MATnormalizeRows_inplace(r, 1.0, 1.0) };
        let positivo = |x: f64| if 0.0 < x { x } else { 0.0 };
        while vivas >= minimumNumberOfComponents {
            loop {
                iter += 1;
                let lprev = lnew;
                for c in 1..=n {
                    GaussianMixture_getResponsibilities(&him, &probabilities, c as integer, &mut responsibilities)?;
                    let apoyo = |c: usize| NUMsum(&crate::comun::columna(&responsibilities, c as integer)) - nparsd2;
                    let componentSupport = apoyo(c);
                    let mut totalSupport = 0.0;
                    for k in 1..=n { totalSupport += positivo(apoyo(k)) }
                    him.mixingProbabilities[c - 1] = positivo(componentSupport / totalSupport);
                    VECnormalize_inplace(&mut him.mixingProbabilities, 1.0, 1.0);
                    if him.mixingProbabilities[c - 1] > 0.0 {
                        GaussianMixture_updateComponent(&mut him, c as integer, &thee.data, &responsibilities)?;
                        GaussianMixture_TableOfReal_getComponentProbabilities(&mut him, thee, c as integer, &mut probabilities)?;
                    } else if vivas > minimumNumberOfComponents {
                        vivas -= 1;
                        quita(&mut probabilities, &mut responsibilities, c);
                        if let Some(escribe) = informe { escribe(&format!("iter = {iter}, component {c} removed.")) }
                    }
                }
                lnew = GaussianMixture_getLikelihoodValue(&him, &probabilities, criterion)?;
                if let Some(escribe) = informe { escribe(&format!("iter = {iter}, ML = {}", d(lnew))) }
                let tol = tolerance * fabs(lnew);
                if !(lnew > lprev && fabs(lprev - lnew) > if tol < NUMeps { NUMeps } else { tol } && iter < maxNumberOfIterations) { break }
            }
            if lnew > lmax { best = him.clone(); lmax = lnew; if !deleteWeakComponents { break } }
            if vivas <= minimumNumberOfComponents { break }
            let (mut menor, mut mpmin) = (0, 1.1);
            for (i, m) in him.mixingProbabilities.iter().enumerate() { if *m > 0.0 && *m < mpmin { mpmin = *m; menor = i } }
            him.mixingProbabilities[menor] = 0.0;
            vivas -= 1;
            quita(&mut probabilities, &mut responsibilities, menor + 1);
            if let Some(escribe) = informe { escribe(&format!("iter = {iter}, component {} removed (after).", menor + 1)) }
        }
        GaussianMixture_removeUnsupportedComponents(&mut best);
        Ok(best)
    })().context(|| "GaussianMixture not improved.".into())
}
pub fn GaussianMixture_removeComponent(me: &mut GaussianMixture, component: integer) -> R<()> {
    if me.numberOfComponents == 1 { return Ok(()) }
    enRango(me, component)?;
    me.covariances.as_mut().unwrap().items.remove(component as usize - 1);
    me.numberOfComponents -= 1;
    me.mixingProbabilities.remove(component as usize - 1);
    VECnormalize_inplace(&mut me.mixingProbabilities, 1.0, 1.0);
    Ok(())
}
pub fn TableOfReal_to_GaussianMixture(me: &TableOfReal, numberOfComponents: integer, delta_lnp: f64, maxNumberOfIterations: integer, lambda: f64, storage: kGaussianMixtureStorage, criterion: kGaussianMixtureCriterion) -> R<GaussianMixture> {
    (|| {
        require(me.numberOfRows >= 2 * numberOfComponents, || "The number of rows should at least be twice the number of components.".into())?;
        let mut thee = GaussianMixture_create(numberOfComponents, me.numberOfColumns, storage);
        GaussianMixture_setColumnLabelsFromTableOfReal(&mut thee, me);
        GaussianMixture_initialGuess(&mut thee, me)?;
        if maxNumberOfIterations > 0 { GaussianMixture_TableOfReal_improveLikelihood(&mut thee, me, delta_lnp, maxNumberOfIterations, lambda, criterion)? }
        Ok(thee)
    })().context(|| format!("{}: no GaussianMixture created.", messageName(me)))
}
pub fn GaussianMixture_TableOfReal_to_Correlation(me: &mut GaussianMixture, thee: &TableOfReal) -> R<Correlation> {
    (|| {
        require(me.dimension == thee.numberOfColumns, || "Dimensions should be equal.".into())?;
        Ok(ClassificationTable_to_Correlation_columns(&GaussianMixture_TableOfReal_to_ClassificationTable(me, thee)?))
    })().context(|| "Correlation not created from GaussianMixture & TableOfReal.".into())
}
pub fn GaussianMixture_getProbabilityAtPosition_string(me: &mut GaussianMixture, vector_string: &str) -> R<f64> {
    let mut v: Vec<f64> = splitByWhitespace_STRVEC(vector_string).iter().map(|x| praat_melder::ftoa::atof(x)).collect();
    v.resize(me.dimension as usize, 0.0);
    GaussianMixture_getProbabilityAtPosition(me, &v)
}
pub fn GaussianMixture_getMarginalProbabilityAtPosition(me: &GaussianMixture, pos: &[f64], x: f64) -> f64 {
    let mut p = Largo::from(0.0);
    for (m, c) in me.mixingProbabilities.iter().zip(covs(me)) { p += Largo::from(m * Covariance_getMarginalProbabilityAtPosition(c, pos, x)) }
    p.f64()
}
pub fn GaussianMixture_getProbabilityAtPosition(me: &mut GaussianMixture, xpos: &[f64]) -> R<f64> {
    let mut p = Largo::from(0.0);
    for (k, m) in me.mixingProbabilities.clone().iter().enumerate() { p += Largo::from(m * Covariance_getProbabilityAtPosition(cov_mut(me, k as integer + 1), xpos)?) }
    Ok(p.f64())
}
pub fn GaussianMixture_PCA_to_Matrix_density(me: &mut GaussianMixture, thee: &PCA, d1: integer, d2: integer, mut xmin: f64, mut xmax: f64, nx: integer, mut ymin: f64, mut ymax: f64, ny: integer) -> R<Matrix> {
    let s = messageName(me);
    (|| {
        require(me.dimension == thee.dimension, || "Dimensions should be equal.".into())?;
        require(d1 <= thee.numberOfEigenvalues && d2 <= thee.numberOfEigenvalues, || "Direction index too high.".into())?;
        if xmax == xmin || ymax == ymin {
            let i = GaussianMixture_PCA_getIntervalsAlongDirections(me, thee, d1, d2, 2.0)?;
            if xmax == xmin { (xmin, xmax) = (i[0], i[1]) }
            if ymax == ymin { (ymin, ymax) = (i[2], i[3]) }
        }
        let (dx, dy) = (fabs(xmax - xmin) / nx as f64, fabs(ymax - ymin) / ny as f64);
        let (x1, y1) = (fma(0.5, dx, xmin), fma(0.5, dy, ymin));
        let mut him = Matrix_create(xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1);
        let (e1, e2) = (thee.eigenvectors.row(d1 as usize), thee.eigenvectors.row(d2 as usize));
        for i in 0..ny as usize {
            let y = fma(i as f64, dy, y1);
            for j in 0..nx as usize {
                let x = fma(j as f64, dx, x1);
                let v: Vec<f64> = e1.iter().zip(e2).map(|(a, b)| fma(x, *a, y * b)).collect();
                him.z[(i + 1, j + 1)] = GaussianMixture_getProbabilityAtPosition(me, &v)?;
            }
        }
        Ok(him)
    })().context(|| format!("{s} & {}: no Matrix density created.", messageName(thee)))
}
pub fn GaussianMixture_to_TableOfReal_randomSampling(me: &mut GaussianMixture, numberOfPoints: integer) -> R<TableOfReal> {
    let r = (|| {
        let mut thee = TableOfReal_create(numberOfPoints, me.dimension)?;
        let mut buf = vec![0.0; me.dimension as usize];
        thee.columnLabels = covs(me)[0].columnLabels.clone();
        for i in 1..=numberOfPoints as usize { thee.rowLabels[i - 1] = GaussianMixture_generateOneVector_inline(me, thee.data.row_mut(i), &mut buf)? }
        Ok(thee)
    })().context(|| "TableOfReal with random sampling not created.".into());
    GaussianMixture_unExpandPCA(me);
    r
}
pub fn GaussianMixture_TableOfReal_to_Table_BHEPNormalityTests(me: &mut GaussianMixture, thee: &TableOfReal, mut h: f64) -> R<Table> {
    (|| {
        require(thee.numberOfColumns == me.dimension, || "Dimensions should agree.".into())?;
        let mut responsibilities = MAT::zero(thee.data.nrow, me.numberOfComponents as usize);
        GaussianMixture_TableOfReal_getResponsilities(me, thee, &mut responsibilities)?;
        let numberOfData = columnSums_VEC(&responsibilities);
        let mut him = Table_createWithColumnNames(me.numberOfComponents, &["component", "probability", "smoothing", "statistic", "lnmu", "lnvar", "numberOfData", "dimension", "singular"]);
        let dimension = me.dimension as f64;
        for i in 1..=me.numberOfComponents {
            let c = cov_mut(me, i);
            Table_setStringValue(&mut him, i, 1, c.thing().name.as_deref().unwrap_or(""));
            // `h` pasa de una componente a la siguiente ya cambiado, como en el original.
            let b = Covariance_TableOfReal_normalityTest_BHEP(c, thee, &crate::comun::columna(&responsibilities, i), h)?;
            h = b.beta;
            for (k, x) in [b.prob, h, b.tnb, b.lnmu, b.lnvar, numberOfData[i as usize - 1], dimension].iter().enumerate() { Table_setNumericValue(&mut him, i, k as integer + 2, *x) }
        }
        Ok(him)
    })().context(|| "Table for BHEP not created.".into())
}

/// Nadie la llama en Praat; se conserva como está.
pub fn GaussianMixture_initialGuess2(me: &mut GaussianMixture, thee: &TableOfReal, nSigmas: f64, ru_range: f64) -> R<()> {
    let nombre = messageName(me);
    (|| {
        let mut cov_t = TableOfReal_to_Covariance(thee)?;
        let (n, dimension, filas) = (me.numberOfComponents, me.dimension, thee.numberOfRows);
        if dimension == 1 {
            let dm = 2.0 * sqrt(cov_t.data[(1, 1)]) / n as f64;
            let mut m1 = cov_t.centroid[0] - dm;
            for covi in covs_mut(me) {
                covi.centroid[0] = m1;
                covi.data[(1, 1)] = dm * dm;
                m1 += dm;
                covi.numberOfObservations = (filas / n) as f64;
            }
            return Ok(());
        }
        let pca = SSCP_to_PCA(&cov_t)?;
        let s2d = SSCP_toTwoDimensions(&cov_t, pca.eigenvectors.row(1), pca.eigenvectors.row(2));
        let mut means2d = MAT::zero(n as usize, 2);
        let (a, b, cs, sn) = NUMeigencmp22(s2d.data[(1, 1)], s2d.data[(1, 2)], s2d.data[(2, 2)]);
        let (a_scaled, b_scaled) = (nSigmas * sqrt(a), nSigmas * sqrt(b));
        let angle_inc = NUM2pi / n as f64;
        let mut angle = 0.0;
        for im in 1..=n as usize {
            let xc = a_scaled * (1.0 + NUMrandomUniform(-ru_range, ru_range)) * cos(angle);
            let yc = b_scaled * (1.0 + NUMrandomUniform(-ru_range, ru_range)) * sin(angle);
            means2d[(im, 1)] = fma(-yc, sn, fma(xc, cs, s2d.centroid[0]));
            means2d[(im, 2)] = fma(yc, cs, fma(xc, sn, s2d.centroid[1]));
            angle += angle_inc;
        }
        // Las medias en n dimensiones, a partir de las de dos componentes principales.
        let mut dos = MAT::zero(2, dimension as usize);
        for i in 1..=2 { dos.row_mut(i).copy_from_slice(pca.eigenvectors.row(i)) }
        let means = mul_MAT(&means2d, &dos);
        for (im, covi) in covs_mut(me).into_iter().enumerate() {
            covi.centroid.copy_from_slice(means.row(im + 1));
            covi.numberOfObservations = (filas / n) as f64;
        }
        let mut cov_b = GaussianMixture_to_Covariance_between(me)?;
        let var_t = SSCP_getTotalVariance(&cov_t);
        let var_b = SSCP_getTotalVariance(&cov_b);
        if var_b >= var_t {
            let scale = 0.9 * sqrt(var_t / var_b);
            for covi in covs_mut(me) {
                for (c, b) in covi.centroid.iter_mut().zip(&cov_b.centroid) { *c = fma(-(1.0 - scale), *c - *b, *c) }
            }
            cov_b = GaussianMixture_to_Covariance_between(me)?;
        }
        let _ = cov_b;
        // Como en Praat, var_b es la de antes de encoger las medias.
        if n > 1 {
            let f = var_b / var_t / n as f64;
            for x in &mut cov_t.data.cells { *x *= f }
        }
        for cov in covs_mut(me) {
            if cov.numberOfRows == 1 {
                for i in 1..=cov.data.ncol { cov.data[(1, i)] = cov_t.data[(i, i)] }
            } else {
                cov.data.cells.copy_from_slice(&cov_t.data.cells);
            }
        }
        Ok(())
    })().context(|| format!("{nombre} & {}: no initial guess possible.", messageName(thee)))
}
pub fn newMATremoveColumn(m: &MAT, columnToRemove: integer) -> R<MAT> {
    require(m.ncol > 1, || "We cannot remove the last column.".into())?;
    require(columnToRemove > 0 && columnToRemove <= m.ncol as integer, || format!("The column number should be in the range from 1 to {}.", m.ncol))?;
    let c = columnToRemove as usize - 1;
    let mut resized = MAT::zero(m.nrow, m.ncol - 1);
    for i in 1..=m.nrow {
        let fila = m.row(i);
        let destino = resized.row_mut(i);
        destino[..c].copy_from_slice(&fila[..c]);
        destino[c..].copy_from_slice(&fila[c + 1..]);
    }
    Ok(resized)
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    #[test]
    fn quita_columna_y_primera_conjetura_en_una_dimension() {
        let m = MAT { nrow: 2, ncol: 3, cells: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0] };
        assert_eq!(newMATremoveColumn(&m, 2).unwrap().cells, vec![1.0, 3.0, 4.0, 6.0]);
        assert_eq!(newMATremoveColumn(&m, 4).unwrap_err().0, "The column number should be in the range from 1 to 3.");
        // Datos 1, 3, 5: media 3, varianza 4; dm = 2 * 2 / 2 = 2.
        let mut t = TableOfReal::default();
        (t.numberOfRows, t.numberOfColumns) = (3, 1);
        t.data = MAT { nrow: 3, ncol: 1, cells: vec![1.0, 3.0, 5.0] };
        t.rowLabels = vec![None; 3];
        t.columnLabels = vec![None; 1];
        let mut g = GaussianMixture_create(2, 1, kGaussianMixtureStorage::COMPLETE);
        GaussianMixture_initialGuess2(&mut g, &t, 1.0, 0.0).unwrap();
        let c = covs(&g);
        assert_eq!((c[0].centroid[0], c[1].centroid[0], c[0].data[(1, 1)], c[1].numberOfObservations), (1.0, 3.0, 4.0, 1.0));
    }
    /// Puntos (±2, 0) y (0, ±1): covarianza diag(8/3, 2/3). Sin azar (ru_range 0) las dos medias caen en
    /// ±nSigmas·√(8/3) sobre el primer eje; var_b = 8/9, var_t = 10/3 y el factor de dentro es 2/15.
    #[test]
    fn primera_conjetura_en_dos_dimensiones() {
        let mut t = TableOfReal::default();
        (t.numberOfRows, t.numberOfColumns) = (4, 2);
        t.data = MAT { nrow: 4, ncol: 2, cells: vec![2.0, 0.0, -2.0, 0.0, 0.0, 1.0, 0.0, -1.0] };
        t.rowLabels = vec![None; 4];
        t.columnLabels = vec![None; 2];
        let mut g = GaussianMixture_create(2, 2, kGaussianMixtureStorage::COMPLETE);
        GaussianMixture_initialGuess2(&mut g, &t, 0.5, 0.0).unwrap();
        let c = covs(&g);
        let cerca = |x: f64, y: f64| assert!((x - y).abs() < 1e-14, "{x} {y}");
        let m = (2.0f64 / 3.0).sqrt();
        cerca(c[0].centroid[0].abs(), m);
        cerca(c[1].centroid[0], -c[0].centroid[0]);
        for k in 0..2 {
            cerca(c[k].centroid[1], 0.0);
            cerca(c[k].data[(1, 1)], 16.0 / 45.0);
            cerca(c[k].data[(2, 2)], 4.0 / 45.0);
            cerca(c[k].data[(1, 2)], 0.0);
            assert_eq!(c[k].numberOfObservations, 2.0);
        }
    }
}
