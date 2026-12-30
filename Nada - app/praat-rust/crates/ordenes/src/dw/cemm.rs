// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/GaussianMixture.cpp: el algoritmo CEMM (David Weenink 2011-2024). Copia de praat-algoritmos que además da el informe de cada vuelta (`info`).
use praat_algoritmos::comun::*;
use crate::comun::{d, MelderInfo_writeLine};
use super::alg::*;
use praat_numeros::*;
use praat_objetos::clases::{Covariance, GaussianMixture, TableOfReal};
use praat_objetos::enums::{kGaussianMixtureCriterion, kGaussianMixtureStorage};
fn covs(me: &GaussianMixture) -> Vec<&Covariance> { me.covariances.iter().flat_map(|l| &l.items).map(|x| x.as_any().downcast_ref().expect("Covariance")).collect() }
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
    let r = praat_algoritmos::comun::columna(responsibilities, component);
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
pub fn TableOfReal_to_GaussianMixture_CEMM(me: &TableOfReal, minimumNumberOfComponents: integer, maximumNumberOfComponents: integer, storage: kGaussianMixtureStorage, maximumNumberOfIterations: integer, tolerance: f64, info: bool) -> R<GaussianMixture> {
    (|| {
        let mut thee = GaussianMixture_create(maximumNumberOfComponents, me.numberOfColumns, storage);
        GaussianMixture_setColumnLabelsFromTableOfReal(&mut thee, me);
        GaussianMixture_initialGuess(&mut thee, me)?;
        if maximumNumberOfIterations <= 0 { return Ok(thee) }
        GaussianMixture_TableOfReal_to_GaussianMixture_CEMM(&thee, me, minimumNumberOfComponents, maximumNumberOfIterations, tolerance, info)
    })().context(|| format!("{}GaussianMixture not created from TableOfReal.", messageName(me)))
}
pub fn GaussianMixture_TableOfReal_to_GaussianMixture_CEMM(me: &GaussianMixture, thee: &TableOfReal, minimumNumberOfComponents: integer, maxNumberOfIterations: integer, tolerance: f64, info: bool) -> R<GaussianMixture> {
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
        let mut best = me.clone();
        let (mut iter, mut vivas, mut lmax) = (0, him.numberOfComponents, -1e308);
        if info { MelderInfo_writeLine(&format!("iter = 0, ML = {} (1/n)*Messagelength", d(lnew / thee.numberOfRows as f64))) }
        let quita = |p: &mut MAT, r: &mut MAT, c: usize| { for i in 1..=p.nrow { p[(i, c)] = 0.0; r[(i, c)] = 0.0 } MATnormalizeRows_inplace(r, 1.0, 1.0) };
        let positivo = |x: f64| if 0.0 < x { x } else { 0.0 };
        while vivas >= minimumNumberOfComponents {
            loop {
                iter += 1;
                let lprev = lnew;
                for c in 1..=n {
                    GaussianMixture_getResponsibilities(&him, &probabilities, c as integer, &mut responsibilities)?;
                    let apoyo = |c: usize| NUMsum(&praat_algoritmos::comun::columna(&responsibilities, c as integer)) - nparsd2;
                    let componentSupport = apoyo(c);
                    let mut totalSupport = 0.0;
                    for k in 1..=n { totalSupport += positivo(apoyo(k)) }
                    him.mixingProbabilities[c - 1] = positivo(componentSupport / totalSupport);
                    VECnormalize_inplace(&mut him.mixingProbabilities, 1.0, 1.0);
                    if him.mixingProbabilities[c - 1] > 0.0 {
                        GaussianMixture_updateComponent(&mut him, c as integer, &thee.data, &responsibilities)?;
                        GaussianMixture_TableOfReal_getComponentProbabilities(&mut him, thee, c as integer, &mut probabilities)?;
                    } else if vivas > minimumNumberOfComponents { vivas -= 1; quita(&mut probabilities, &mut responsibilities, c); if info { MelderInfo_writeLine(&format!("iter = {iter}, component {c} removed.")) } }
                }
                lnew = GaussianMixture_getLikelihoodValue(&him, &probabilities, criterion)?;
                if info { MelderInfo_writeLine(&format!("iter = {iter}, ML = {}", d(lnew))) }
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
            if info { MelderInfo_writeLine(&format!("iter = {iter}, component {} removed (after).", menor + 1)) }
        }
        GaussianMixture_removeUnsupportedComponents(&mut best);
        Ok(best)
    })().context(|| "GaussianMixture not improved.".into())
}
fn GaussianMixture_setColumnLabelsFromTableOfReal(me: &mut GaussianMixture, thee: &TableOfReal) { for c in covs_mut(me) { c.columnLabels = thee.columnLabels.clone() } }
