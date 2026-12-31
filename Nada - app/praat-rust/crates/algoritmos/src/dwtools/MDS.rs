// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/MDS.cpp (David Weenink 1993-2023): escalamiento multidimensional.
//! Las listas de objetos son `&[&T]` y `Vec<T>`.
use crate::comun::*;
use crate::dwtools::{Configuration::*, Distance::*, MDSVec::*, Minimizers::*, Proximity::*, Proximity_and_Distance::*, TableOfReal_extensions::*, ClassificationTable::TableOfReal_to_Confusion, SSCP::SSCP_to_PCA};
use crate::stat::*;
use praat_melder::progreso;
use praat_numeros::{largo::Largo, svd::*, *};
use praat_objetos::{clases::*, enums::*};

fn simetrico(m: &mut MAT, i: usize, j: usize, x: f64) { m[(i, j)] = x; m[(j, i)] = x }
fn copiaConf(me: &Configuration) -> Configuration { me.clone() }
fn MAT_divideRowByRowsum_inplace(m: &mut MAT) {
    for i in 1..=m.nrow {
        let suma = NUMsum(m.row(i));
        if suma != 0.0 { let f = (Largo::from(1.0) / Largo::from(suma)).f64(); for x in m.row_mut(i) { *x *= f } }
    }
}
fn refs<T>(v: &[T]) -> Vec<&T> { v.iter().collect() }
fn nombres<T: praat_objetos::thing::Data>(v: &[&T]) -> Vec<Option<String>> { v.iter().map(|x| nombre(*x).map(String::from)).collect() }

pub fn ConfigurationList_to_DistanceList(me: &[&Configuration]) -> R<Vec<Distance>> {
    me.iter().map(|c| { let mut d = Configuration_to_Distance(c)?; d.name = c.name.clone(); Ok(d) }).collect::<R<_>>().context(|| "DistanceList not created form Configurations.".into())
}
pub fn ConfigurationList_to_Similarity_cc(me: &[&Configuration], weight: Option<&Weight>) -> R<Similarity> {
    ConfigurationList_to_DistanceList(me).and_then(|d| DistanceList_to_Similarity_cc(&refs(&d), weight)).context(|| "Similarity not created form Configurations.".into())
}
pub fn DistanceList_to_Similarity_cc(me: &[&Distance], w: Option<&Weight>) -> R<Similarity> {
    (|| {
        require(!me.is_empty(), || "DistanceList should not be empty.".into())?;
        let t: Vec<&TableOfReal> = me.iter().map(|d| &d.base.base).collect();
        require(TableOfRealList_haveIdenticalDimensions(&t), || "All matrices should have the same dimensions.".into())?;
        let aw;
        let w = match w { Some(w) => w, None => { aw = Weight_create(me[0].numberOfRows)?; &aw } };
        let mut thee = Similarity_create(me.len() as integer)?;
        thee.rowLabels = nombres(me);
        thee.columnLabels = nombres(me);
        for i in 1..=me.len() {
            thee.data[(i, i)] = 1.0;
            for j in i + 1..=me.len() { simetrico(&mut thee.data, i, j, Distance_Weight_congruenceCoefficient(me[i - 1], me[j - 1], w)) }
        }
        Ok(thee)
    })().context(|| "Similarity not created from DistanceList.".into())
}

// ---- transformadores
#[derive(Clone, Debug)]
pub enum Clase { Absoluto, Ratio { ratio: f64 }, Monotone { tiesHandling: kMDS_TiesHandling }, ISpline { numberOfInteriorKnots: integer, order: integer, b: VEC, knot: VEC, m: MAT } }
#[derive(Clone, Debug)]
pub struct Transformator { pub numberOfPoints: integer, pub normalization: bool, pub clase: Clase }
pub fn Transformator_create(numberOfPoints: integer) -> Transformator { Transformator { numberOfPoints, normalization: false, clase: Clase::Absoluto } }
pub fn RatioTransformator_create(numberOfPoints: integer) -> Transformator { Transformator { numberOfPoints, normalization: true, clase: Clase::Ratio { ratio: 0.0 } } }
pub fn MonotoneTransformator_create(numberOfPoints: integer) -> Transformator { Transformator { numberOfPoints, normalization: true, clase: Clase::Monotone { tiesHandling: kMDS_TiesHandling::PRIMARY_APPROACH } } }
pub fn MonotoneTransformator_setTiesProcessing(me: &mut Transformator, ties: kMDS_TiesHandling) { if let Clase::Monotone { tiesHandling } = &mut me.clase { *tiesHandling = ties } }
/// Gasta números al azar en unos coeficientes que luego no se usan, como en Praat.
pub fn ISplineTransformator_create(numberOfPoints: integer, numberOfInteriorKnots: integer, order: integer) -> Transformator {
    let n = (numberOfInteriorKnots + order + 1) as usize;
    let b = (0..n).map(|_| NUMrandomUniform(0.0, 1.0)).collect();
    let m = MAT::zero(((numberOfPoints - 1) * numberOfPoints / 2) as usize, n);
    Transformator { numberOfPoints, normalization: true, clase: Clase::ISpline { numberOfInteriorKnots, order, b, knot: vec![0.0; n + order as usize + 1], m } }
}
/// Índices de las proximidades. Con disimilitudes nulas Praat lee fuera de la matriz.
fn indices(vec: &MDSVec) -> R<Vec<(usize, usize)>> {
    let n = vec.numberOfProximities as usize;
    require(vec.rowIndex[..n].iter().all(|i| *i > 0), || "There should be no zero dissimilarities between different points.".into())?;
    Ok((0..n).map(|i| (vec.rowIndex[i] as usize, vec.columnIndex[i] as usize)).collect())
}
pub fn Transformator_transform(me: &mut Transformator, vec: &MDSVec, d: &Distance, w: &Weight) -> R<Distance> {
    let clase = match me.clase { Clase::Absoluto => "Transformator", Clase::Ratio { .. } => "RatioTransformator", Clase::Monotone { .. } => "MonotoneTransformator", Clase::ISpline { .. } => "ISplineTransformator" };
    (|| {
        require(me.numberOfPoints == vec.numberOfPoints && me.numberOfPoints == d.numberOfRows && d.numberOfRows == w.numberOfRows, || "Dimensions should agree.".into())?;
        let ij = indices(vec)?;
        let mut thee = Distance_create(d.numberOfRows)?;
        TableOfReal_copyLabels(d, &mut thee, 1, 1)?;
        match &mut me.clase {
            Clase::Absoluto => for (k, (i, j)) in ij.iter().enumerate() { simetrico(&mut thee.data, *i, *j, vec.proximity[k]) },
            Clase::Ratio { ratio } => {
                let (mut etaSq, mut rho) = (Largo::from(0.0), Largo::from(0.0));
                for (k, ij) in ij.iter().enumerate() {
                    let delta = vec.proximity[k];
                    let d_ij = d.data[*ij];
                    let tmp = w.data[*ij] * delta * delta;
                    etaSq += Largo::from(tmp);
                    rho += Largo::from(tmp * d_ij * d_ij);
                }
                require(etaSq > 0.0, || "Eta squared should not be zero.".into())?;
                *ratio = (rho / etaSq).f64();
                for (k, (i, j)) in ij.iter().enumerate() { simetrico(&mut thee.data, *i, *j, *ratio * vec.proximity[k]) }
            }
            Clase::Monotone { tiesHandling } => thee = MDSVec_Distance_monotoneRegression(vec, d, *tiesHandling).context(|| "Distance not created.".into())?,
            Clase::ISpline { numberOfInteriorKnots, order, b, knot, m } => {
                let (n, o, nk) = (ij.len(), *order as usize, *numberOfInteriorKnots as usize);
                require(n == vec.proximity.len(), || "There should be no zero dissimilarities between different points.".into())?;
                let dist: VEC = ij.iter().map(|ij| d.data[*ij]).collect();
                let nKnots = knot.len();
                for i in 0..=o { knot[i] = vec.proximity[0]; knot[nKnots - 1 - i] = vec.proximity[n - 1] * 1.000001 }
                for i in 1..=nk { knot[o + i] = NUMquantile(&vec.proximity, i as f64 / (nk + 1) as f64) }
                for i in 1..=n {
                    let x = vec.proximity[i - 1];
                    m[(i, 1)] = 1.0;
                    for par in 2..=m.ncol { m[(i, par)] = NUMispline(knot, *order, par as integer - 1, x).context(|| format!("I-spline [{}], data [{i}d] = {}", par - 1, d_(x)))? }
                }
                *b = solveNonnegativeLeastSquaresRegression_VEC(m, &dist, 20, 1e-6, 0);
                for (k, (i, j)) in ij.iter().enumerate() { simetrico(&mut thee.data, *i, *j, NUMinner(m.row(k + 1), b)) }
            }
        }
        if me.normalization { Distance_Weight_smacofNormalize(&mut thee, w) }
        Ok(thee)
    })().context(|| format!("{clase}Distance not created."))
}
fn d_(x: f64) -> String { crate::comun::d(x) }

// ---- conversiones
pub fn ContingencyTable_to_Configuration_ca(me: &ContingencyTable, mut numberOfDimensions: integer, scaling: integer) -> R<Configuration> {
    (|| {
        let (nrow, ncol) = (me.data.nrow, me.data.ncol);
        let dimmin = nrow.min(ncol) as integer;
        let mut h = me.data.clone();
        let (rowsum, colsum) = (rowSums_VEC(&me.data), columnSums_VEC(&me.data));
        let mut thee = Configuration_create((nrow + ncol) as integer, numberOfDimensions)?;
        if numberOfDimensions == 0 { numberOfDimensions = dimmin - 1 }
        require(numberOfDimensions < dimmin, || format!("Dimension should be lower than {dimmin}."))?;
        let mut sum = Largo::from(0.0);
        for (i, r) in rowsum.iter().enumerate() { require(*r > 0.0, || format!("Row number {} should not be empty.", i + 1))?; sum += Largo::from(*r) }
        for (i, r) in colsum.iter().enumerate() { require(*r > 0.0, || format!("Column number {} should not be empty.", i + 1))? }
        let sum = sum.f64();
        for i in 1..=nrow { for j in 1..=ncol { let rc = (rowsum[i - 1] * colsum[j - 1]).sqrt(); h[(i, j)] = h[(i, j)] / rc - rc / sum } }
        let mut svd = SVD_createFromGeneralMatrix(&h)?;
        SVD_zeroSmallSingularValues(&mut svd, 0.0);
        // Con menos filas que columnas la SVD sale traspuesta; Praat no lo tiene en cuenta y lee fuera de V.
        let (u, v) = if nrow < ncol { (&svd.v, &svd.u) } else { (&svd.u, &svd.v) };
        for j in 1..=numberOfDimensions as usize {
            let (rootsum, lambda) = (sum.sqrt(), svd.d[j - 1]);
            let (x, y) = match scaling { 1 => (rootsum * lambda, rootsum), 2 => (rootsum, rootsum * lambda), 3 => (rootsum * lambda.sqrt(), rootsum * lambda.sqrt()), _ => break };
            for i in 1..=nrow { thee.data[(i, j)] = u[(i, j)] * x / rowsum[i - 1].sqrt() }
            for i in 1..=ncol { thee.data[(nrow + i, j)] = v[(i, j)] * y / colsum[i - 1].sqrt() }
        }
        TableOfReal_setSequentialColumnLabels(&mut thee, 0, 0, "", 1, 1)?;
        thee.rowLabels = me.rowLabels.iter().chain(&me.columnLabels).cloned().collect();
        Ok(thee)
    })().context(|| format!("{}: no Configuration created.", messageName(me)))
}
fn convierte(me: &TableOfReal, cuadrada: Option<&str>, positiva: bool, clase: &str) -> R<TableOfReal> {
    (|| {
        if let Some(t) = cuadrada { require(me.numberOfRows == me.numberOfColumns, || t.into())? }
        if positiva { require(TableOfReal_isNonNegative(me), || "No cell in the table should be negative.".into())? }
        Ok(copia(me))
    })().context(|| format!("{}: not converted to {clase}.", messageName(me)))
}
const CUADRADA: Option<&str> = Some("The TableOfReal should be square.");
pub fn TableOfReal_to_Dissimilarity(me: &TableOfReal) -> R<Dissimilarity> { Ok(Dissimilarity { base: Proximity { base: convierte(me, CUADRADA, true, "Dissimilarity")? } }) }
pub fn TableOfReal_to_Similarity(me: &TableOfReal) -> R<Similarity> { Ok(Similarity { base: Proximity { base: convierte(me, CUADRADA, true, "Similarity")? } }) }
pub fn TableOfReal_to_Distance(me: &TableOfReal) -> R<Distance> { Ok(Distance { base: Proximity { base: convierte(me, CUADRADA, true, "Distance")? } }) }
pub fn TableOfReal_to_Salience(me: &TableOfReal) -> R<Salience> { Ok(Salience { base: convierte(me, None, true, "Salience")? }) }
pub fn TableOfReal_to_Weight(me: &TableOfReal) -> R<Weight> { Ok(Weight { base: convierte(me, None, true, "Weight")? }) }
pub fn TableOfReal_to_ScalarProduct(me: &TableOfReal) -> R<ScalarProduct> { Ok(ScalarProduct { base: convierte(me, Some("TableOfReal should be a square table."), false, "ScalarProduct")? }) }
/// Praat toma las columnas de la matriz de vectores propios, que están en las filas; aquí igual.
pub fn SSCP_to_Configuration(me: &SSCP, numberOfDimensions: integer) -> R<Configuration> {
    (|| {
        let mut thee = Configuration_create(me.numberOfRows, numberOfDimensions)?;
        let a = SSCP_to_PCA(me)?;
        require(numberOfDimensions <= a.dimension, || "The number of dimensions should not exceed the number of rows.".into())?;
        TableOfReal_setSequentialColumnLabels(&mut thee, 0, 0, "", 1, 1)?;
        for i in 1..=me.data.nrow { for j in 1..=numberOfDimensions as usize { thee.data[(i, j)] = NUMinner(&crate::comun::columna(&me.data, i as integer), &crate::comun::columna(&a.eigenvectors, j as integer)) } }
        Ok(thee)
    })().context(|| format!("{}: no Configuration created.", messageName(me)))
}
pub fn Covariance_to_Configuration(me: &Covariance, numberOfDimensions: integer) -> R<Configuration> { SSCP_to_Configuration(me, numberOfDimensions) }
pub fn Correlation_to_Configuration(me: &Correlation, numberOfDimensions: integer) -> R<Configuration> { SSCP_to_Configuration(me, numberOfDimensions) }
pub fn Weight_create(numberOfPoints: integer) -> R<Weight> {
    let mut me = Weight::default();
    TableOfReal_init(&mut me, numberOfPoints, numberOfPoints).context(|| "Weight not created.".into())?;
    me.data.cells.fill(1.0);
    Ok(me)
}
pub fn Salience_create(numberOfSources: integer, numberOfDimensions: integer) -> R<Salience> {
    let mut me = Salience::default();
    TableOfReal_init(&mut me, numberOfSources, numberOfDimensions).context(|| "Salience not created.".into())?;
    Salience_setDefaults(&mut me);
    Ok(me)
}
pub fn Salience_correctNegatives(me: &mut Salience) -> integer {
    let mut n = 0;
    for x in &mut me.data.cells { if *x < 0.0 { n += 1; *x = -*x } }
    n
}
pub fn Salience_setDefaults(me: &mut Salience) {
    let x = 1.0 / (me.numberOfColumns as f64).sqrt();
    me.data.cells.fill(x);
    for (j, l) in me.columnLabels.iter_mut().enumerate() { *l = Some(format!("dimension {}", j + 1)) }
}
pub fn ConfusionList_sum(me: &[&Confusion]) -> R<Confusion> {
    TableOfRealList_sum(&me.iter().map(|c| &c.base).collect::<Vec<_>>()).and_then(|s| TableOfReal_to_Confusion(&s)).context(|| "ConfusionList: sum not created.".into())
}
pub fn ScalarProduct_create(numberOfPoints: integer) -> R<ScalarProduct> {
    let mut me = ScalarProduct::default();
    TableOfReal_init(&mut me, numberOfPoints, numberOfPoints).context(|| "ScalarProduct not created.".into())?;
    Ok(me)
}
/// symmetrizeMethod: 1 ninguno, 2 media, 3 Houtgast.
pub fn Confusion_to_Similarity(me: &Confusion, normalize: bool, symmetrizeMethod: integer) -> R<Similarity> {
    (|| {
        require(me.numberOfColumns == me.numberOfRows, || "Confusion should be a square table.".into())?;
        let mut thee = Similarity_create(me.numberOfColumns)?;
        TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
        thee.data = me.data.clone();
        if normalize { MAT_divideRowByRowsum_inplace(&mut thee.data) }
        let n = thee.data.nrow;
        if symmetrizeMethod == 2 {
            for i in 1..n { for j in i + 1..=n { let x = (thee.data[(i, j)] + thee.data[(j, i)]) / 2.0; simetrico(&mut thee.data, i, j, x) } }
        } else if symmetrizeMethod == 3 {
            let p = thee.data.clone();
            for i in 1..=n {
                for j in i..=n {
                    let mut tmp = Largo::from(0.0);
                    for k in 1..=n { tmp += Largo::from(min(p[(i, k)], p[(j, k)])) }
                    simetrico(&mut thee.data, i, j, tmp.f64());
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: no Similarity created.", messageName(me)))
}
pub fn Similarity_to_Dissimilarity(me: &Similarity, mut maximumDissimilarity: f64) -> R<Dissimilarity> {
    (|| {
        let mut thee = Dissimilarity_create(me.numberOfColumns)?;
        TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
        let maximo = me.data.cells.iter().fold(0.0, |m, x| if *x > m { *x } else { m });
        if maximumDissimilarity <= 0.0 { maximumDissimilarity = maximo }
        for (d, s) in thee.data.cells.iter_mut().zip(&me.data.cells) { *d = max(maximumDissimilarity - s, 0.0) }
        Ok(thee)
    })().context(|| format!("{}: no Dissimilarity created.", messageName(me)))
}
/// Solo rellena por encima de la diagonal; por debajo quedan unos, como en Praat.
pub fn Dissimilarity_to_Weight(me: &Dissimilarity) -> R<Weight> {
    let mut thee = Weight_create(me.numberOfRows).context(|| format!("{}: no Weight created.", messageName(me)))?;
    TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
    for i in 1..=me.data.nrow {
        for j in i..=me.data.nrow { if me.data[(i, j)] > 0.0 { thee.data[(i, j)] = 1.0 } }
        thee.data[(i, i)] = 0.0;
    }
    Ok(thee)
}
pub fn Confusion_to_Dissimilarity_pdf(me: &Confusion, minimumConfusionLevel: f64) -> R<Dissimilarity> {
    (|| {
        require(me.numberOfColumns == me.numberOfRows, || "Confusion should be a square table.".into())?;
        require(minimumConfusionLevel > 0.0 && minimumConfusionLevel < 1.0, || "The minimum confusion level should be positive and smaller than 1.0.".into())?;
        let mut thee = Dissimilarity_create(me.numberOfColumns)?;
        TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
        thee.data = me.data.clone();
        for x in &mut thee.data.cells { if *x == 0.0 { *x = minimumConfusionLevel } }
        MAT_divideRowByRowsum_inplace(&mut thee.data);
        for i in 1..=thee.data.nrow {
            for j in i + 1..=thee.data.nrow {
                let (a, b) = (thee.data[(i, j)], thee.data[(j, i)]);
                let (x, y) = (NUMinvGaussQ(min(a, b)), NUMinvGaussQ(max(a, b)));
                let d = y.mul_add(exp(y.mul_add(y, -(x * x)) / 2.0), x);
                simetrico(&mut thee.data, i, j, d);
            }
        }
        Ok(thee)
    })().context(|| format!("{}: no Dissimilarity created from pdf.", messageName(me)))
}
pub fn Distance_to_Configuration_torsca(me: &Distance, numberOfDimensions: integer) -> R<Configuration> {
    (|| {
        require(numberOfDimensions <= me.numberOfRows, || format!("Number of dimensions should not exceed {}.", me.numberOfRows))?;
        let sp = Distance_to_ScalarProduct(me, false)?;
        let mut thee = Configuration_create(me.numberOfRows, numberOfDimensions)?;
        TableOfReal_copyLabels(me, &mut thee, 1, 0)?;
        thee.data = MAT_asPrincipalComponents(&sp.data, numberOfDimensions as usize)?;
        Ok(thee)
    })().context(|| format!("{}: no Configuration created (torsca method).", messageName(me)))
}
pub fn Distance_to_ScalarProduct(me: &Distance, normalize: bool) -> R<ScalarProduct> {
    (|| {
        let mut thee = ScalarProduct_create(me.numberOfRows)?;
        TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
        for i in 1..me.data.nrow { for j in i + 1..=me.data.ncol { let d = 0.5 * (me.data[(i, j)] + me.data[(j, i)]); simetrico(&mut thee.data, i, j, -0.5 * d * d) } }
        TableOfReal_doubleCentre(&mut thee);
        if me.name.is_some() { thee.name = me.name.clone() }
        if normalize { TableOfReal_normalizeTable(&mut thee, 1.0) }
        Ok(thee)
    })().context(|| format!("{}: no ScalarProduct created.", messageName(me)))
}
pub fn MDSVecList_Distance_monotoneRegression(me: &[&MDSVec], thee: &Distance, tiesHandling: kMDS_TiesHandling) -> R<Vec<Distance>> {
    me.iter().map(|vec| {
        require(vec.numberOfPoints == thee.numberOfRows, || "Dimension of MDSVec and Distance should be equal.".into())?;
        MDSVec_Distance_monotoneRegression(vec, thee, tiesHandling)
    }).collect::<R<_>>().context(|| "No DistanceList created from MDSVecList and Distance.".into())
}
pub fn MDSVec_Distance_monotoneRegression(me: &MDSVec, thee: &Distance, tiesHandling: kMDS_TiesHandling) -> R<Distance> {
    (|| {
        require(me.numberOfPoints == thee.numberOfColumns, || "The dimensions of the Distance and the MDSVec should agree.".into())?;
        require(thee.numberOfRows == me.numberOfPoints, || "Distance and MDSVVec dimensions should agreee.".into())?;
        let ij = indices(me)?;
        let n = ij.len();
        let mut him = Distance_create(thee.numberOfRows)?;
        TableOfReal_copyLabels(thee, &mut him, 1, 1)?;
        let mut distances: VEC = ij.iter().map(|ij| thee.data[*ij]).collect();
        if tiesHandling == kMDS_TiesHandling::SECONDARY_APPROACH {
            // El último grupo de empates no se promedia, como en Praat.
            let mut ib = 1;
            for i in 2..=n {
                if me.proximity[i - 1] == me.proximity[i - 2] { continue }
                if i - ib > 1 { let mean = NUMmean(&distances[ib - 1..i - 1]); distances[ib - 1..i - 1].fill(mean) }
                ib = i;
            }
        }
        let fit = newVECmonotoneRegression(&distances);
        for (k, (i, j)) in ij.iter().enumerate() { simetrico(&mut him.data, *i, *j, fit[k]) }
        // Lo que no tenga dato, a la mayor distancia.
        for i in 1..him.data.nrow { for j in i + 1..=him.data.ncol { if him.data[(i, j)] == 0.0 { simetrico(&mut him.data, i, j, fit[n - 1]) } } }
        Ok(him)
    })().context(|| "Distance not created.".into())
}
pub fn Dissimilarity_Distance_monotoneRegression(me: &Dissimilarity, thee: &Distance, tiesHandling: kMDS_TiesHandling) -> R<Distance> {
    require(thee.numberOfRows == me.numberOfRows, || "Dimensions should agree.".into()).and_then(|_| MDSVec_Distance_monotoneRegression(&Dissimilarity_to_MDSVec(me), thee, tiesHandling)).context(|| "Distance not created.".into())
}
pub fn DistanceList_to_ScalarProductList(me: &[&Distance], normalize: bool) -> R<Vec<ScalarProduct>> {
    me.iter().map(|d| Distance_to_ScalarProduct(d, normalize)).collect::<R<_>>().context(|| "DistanceList: no ScalarProducts created.".into())
}
pub fn DistanceList_to_Configuration_ytl(me: &[&Distance], numberOfDimensions: integer, normalizeScalarProducts: bool) -> R<(Configuration, Salience)> {
    DistanceList_to_ScalarProductList(me, normalizeScalarProducts).and_then(|sp| ScalarProductList_to_Configuration_ytl(&refs(&sp), numberOfDimensions)).context(|| "DistanceList: no Configuration created (ytl method).".into())
}
pub fn ScalarProductList_to_Configuration_ytl(me: &[&ScalarProduct], numberOfDimensions: integer) -> R<(Configuration, Salience)> {
    (|| {
        let ns = me.len();
        require(ns > 1, || "The number of sources should exceed one.".into())?;
        let (nPoints, nd) = (me[0].data.nrow, numberOfDimensions as usize);
        let mut thee = Configuration_create(nPoints as integer, numberOfDimensions)?;
        let mut mdsw = Salience_create(ns as integer, numberOfDimensions)?;
        TableOfReal_copyLabels(me[0], &mut thee, 1, 0)?;
        thee.name = Some("ytl".into());
        mdsw.name = Some("ytl".into());
        TableOfReal_setLabelsFromCollectionItemNames(&mut mdsw, &nombres(me), true, false);
        let mut pmean = MAT::zero(nPoints, nPoints);
        for (i, sp) in me.iter().enumerate() {
            require(sp.data.nrow == nPoints, || format!("The dimension of ScalarProduct {} does not conform.", i + 1))?;
            for (a, b) in pmean.cells.iter_mut().zip(&sp.data.cells) { *a += b }
        }
        for x in &mut pmean.cells { *x *= 1.0 / ns as f64 }
        require(nd <= nPoints, || "The number of dimensions should not exceed the number of points.".into())?;
        let y = MAT_asPrincipalComponents(&pmean, nd)?;
        let yinv = newMATpseudoInverse(&y, 1e-14)?;
        let ci: Vec<MAT> = me.iter().map(|sp| MATmul3_XYXt(&yinv, &sp.data)).collect();
        let mut a = MAT::zero(ns, ns);
        for i in 1..=ns { for j in i..=ns { simetrico(&mut a, i, j, NUMtrace2(&ci[i - 1], &ci[j - 1]) - NUMtrace(&ci[i - 1]) * NUMtrace(&ci[j - 1]) / nd as f64) } }
        let evec = MAT_getEigenSystemFromSymmetricMatrix(&a, false)?.0;
        let mut cl = MAT::zero(nd, nd);
        for i in 1..=ns { for (c, x) in cl.cells.iter_mut().zip(&ci[i - 1].cells) { *c = x.mul_add(evec[(i, 1)], *c) } }
        let K = MAT_getEigenSystemFromSymmetricMatrix(&cl, false)?.0;
        thee.data = mul_MAT(&y, &K);
        Configuration_normalize(&mut thee, 0.0, true);
        for i in 1..=ns {
            for j in 1..=nd {
                let mut wt = Largo::from(0.0);
                for k in 1..=nd { if K[(k, j)] != 0.0 { for l in 1..=nd { wt += Largo::from(K[(k, j)] * ci[i - 1][(k, l)] * K[(l, j)]) } } }
                mdsw.data[(i, j)] = wt.f64();
            }
        }
        Ok((thee, mdsw))
    })().context(|| "ScalarProductList: no Configuration (ytl) created.".into())
}
pub fn DistanceList_to_DissimilarityList(me: &[&Distance]) -> R<Vec<Dissimilarity>> {
    me.iter().map(|d| { let mut x = Distance_to_Dissimilarity(d)?; x.name = Some(nombre(*d).unwrap_or("untitled").into()); Ok(x) }).collect::<R<_>>().context(|| "DistanceList: no DissimilaryList created.".into())
}

// ---- smacof
/// Donde dos puntos coinciden Praat deja `b` sin iniciar; aquí, 0.
fn smacof_guttmanTransform(cx: &mut Configuration, cz: &Configuration, disp: &Distance, weight: &Weight, vplus: &MAT) -> R<()> {
    let n = cx.data.nrow;
    let mut b = MAT::zero(n, n);
    let distZ = Configuration_to_Distance(cz)?;
    for i in 1..=n {
        let mut sum = Largo::from(0.0);
        for j in 1..=n {
            let dz = distZ.data[(i, j)];
            if i == j || dz == 0.0 { continue }
            b[(i, j)] = -weight.data[(i, j)] * disp.data[(i, j)] / dz;
            sum += Largo::from(b[(i, j)]);
        }
        b[(i, i)] = -sum.f64();
    }
    for i in 1..=n {
        for j in 1..=cx.data.ncol {
            let mut x = Largo::from(0.0);
            for k in 1..=n { for l in 1..=n { x += Largo::from(vplus[(i, k)] * b[(k, l)] * cz.data[(l, j)]) } }
            cx.data[(i, j)] = x.f64();
        }
    }
    Ok(())
}
pub fn Distance_Weight_stress(fit: &Distance, conf: &Distance, weight: &Weight, stressMeasure: kMDS_stressMeasure) -> f64 {
    let (eta_fit, eta_conf, rho) = Distance_Weight_rawStressComponents(fit, conf, weight);
    let denum = eta_fit * eta_conf;
    match stressMeasure {
        kMDS_stressMeasure::NORMALIZED if denum > 0.0 => 1.0 - rho * rho / denum,
        kMDS_stressMeasure::KRUSKAL_1 if denum > 0.0 => { let tmp = 1.0 - rho * rho / denum; if tmp > 0.0 { tmp.sqrt() } else { f64::NAN } }
        kMDS_stressMeasure::KRUSKAL_2 => {
            let n = conf.data.nrow;
            let (mut m, mut wsum) = (Largo::from(0.0), Largo::from(0.0));
            for i in 1..n { let w = &weight.data.row(i)[i..]; m += Largo::from(NUMinner(w, &conf.data.row(i)[i..])); wsum += Largo::from(NUMsum(w)) }
            m /= wsum;
            if m > 0.0 {
                let mut var = Largo::from(0.0);
                for i in 1..n { for j in i + 1..=n { let tmp = Largo::from(conf.data[(i, j)]) - m; var += Largo::from(weight.data[(i, j)]) * tmp * tmp } }
                let denum = var.f64() * eta_fit;
                if denum > 0.0 { return (eta_fit.mul_add(eta_conf, -(rho * rho)) / denum).sqrt() }
            }
            f64::NAN
        }
        kMDS_stressMeasure::RAW => (-2.0f64).mul_add(rho, eta_fit + eta_conf),
        _ => f64::NAN,
    }
}
/// (eta del ajuste, eta de la configuración, rho)
pub fn Distance_Weight_rawStressComponents(fit: &Distance, conf: &Distance, weight: &Weight) -> (f64, f64, f64) {
    let (mut a, mut b, mut r) = (Largo::from(0.0), Largo::from(0.0), Largo::from(0.0));
    for i in 1..conf.data.nrow {
        for j in i + 1..=conf.data.nrow {
            let (w, f, c) = (weight.data[(i, j)], fit.data[(i, j)], conf.data[(i, j)]);
            a += Largo::from(w * f * f);
            b += Largo::from(w * c * c);
            r += Largo::from(w * f * c);
        }
    }
    (a.f64(), b.f64(), r.f64())
}
fn conPeso<'a>(w: Option<&'a Weight>, n: integer, aw: &'a mut Option<Weight>) -> R<&'a Weight> { Ok(match w { Some(w) => w, None => aw.insert(Weight_create(n)?) }) }
pub fn Dissimilarity_Configuration_Transformator_Weight_stress(d: &Dissimilarity, c: &Configuration, t: &mut Transformator, w: Option<&Weight>, stressMeasure: kMDS_stressMeasure) -> R<f64> {
    let n = d.numberOfRows;
    require(n > 0 && n == c.numberOfRows && n == t.numberOfPoints || w.is_some_and(|w| n == w.numberOfRows), || "Dimensions should agree.".into())?;
    let mut aw = None;
    let w = conPeso(w, n, &mut aw)?;
    let cdist = Configuration_to_Distance(c)?;
    let fit = Transformator_transform(t, &Dissimilarity_to_MDSVec(d), &cdist, w)?;
    Ok(Distance_Weight_stress(&fit, &cdist, w, stressMeasure))
}
pub fn Dissimilarity_Configuration_Weight_absolute_stress(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, m: kMDS_stressMeasure) -> R<f64> { Dissimilarity_Configuration_Transformator_Weight_stress(d, c, &mut Transformator_create(d.numberOfRows), w, m) }
pub fn Dissimilarity_Configuration_Weight_ratio_stress(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, m: kMDS_stressMeasure) -> R<f64> { Dissimilarity_Configuration_Transformator_Weight_stress(d, c, &mut RatioTransformator_create(d.numberOfRows), w, m) }
pub fn Dissimilarity_Configuration_Weight_interval_stress(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, m: kMDS_stressMeasure) -> R<f64> { Dissimilarity_Configuration_Transformator_Weight_stress(d, c, &mut ISplineTransformator_create(d.numberOfRows, 0, 1), w, m) }
fn monotono(n: integer, ties: kMDS_TiesHandling) -> Transformator { let mut t = MonotoneTransformator_create(n); MonotoneTransformator_setTiesProcessing(&mut t, ties); t }
pub fn Dissimilarity_Configuration_Weight_monotone_stress(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, tiesHandling: kMDS_TiesHandling, m: kMDS_stressMeasure) -> R<f64> { Dissimilarity_Configuration_Transformator_Weight_stress(d, c, &mut monotono(d.numberOfRows, tiesHandling), w, m) }
pub fn Dissimilarity_Configuration_Weight_ispline_stress(d: &Dissimilarity, c: &Configuration, w: Option<&Weight>, numberOfInteriorKnots: integer, order: integer, m: kMDS_stressMeasure) -> R<f64> { Dissimilarity_Configuration_Transformator_Weight_stress(d, c, &mut ISplineTransformator_create(d.numberOfRows, numberOfInteriorKnots, order), w, m) }
pub fn Distance_Weight_smacofNormalize(me: &mut Distance, w: &Weight) {
    let n = me.data.nrow;
    let mut sumsq = Largo::from(0.0);
    for i in 1..n { for j in i + 1..=n { let x = me.data[(i, j)]; sumsq += Largo::from(w.data[(i, j)] * x * x) } }
    let scale = ((n * (n - 1)) as f64 / (Largo::from(2.0) * sumsq).f64()).sqrt();
    for x in &mut me.data.cells { *x *= scale }
}
/// Praat no llega a la última columna; aquí tampoco.
pub fn Distance_Weight_congruenceCoefficient(x: &Distance, y: &Distance, w: &Weight) -> f64 {
    let n = x.data.nrow;
    if y.data.nrow != n || w.data.nrow != n { return 0.0 }
    let (mut xy, mut x2, mut y2) = (0.0f64, 0.0f64, 0.0f64);
    for i in 1..n {
        for j in i + 1..n {
            let (a, b, w) = (x.data[(i, j)], y.data[(i, j)], w.data[(i, j)]);
            xy = (w * a).mul_add(b, xy);
            x2 = (w * a).mul_add(a, x2);
            y2 = (w * b).mul_add(b, y2);
        }
    }
    xy / (x2.sqrt() * y2.sqrt())
}
/// Cambia `conf` y devuelve la penúltima configuración con el último estrés, como en Praat.
// MDS.cpp cierra el progreso también cuando falla el cálculo o se interrumpe su inicio.
fn termina_progreso<T>(mostrar: bool, resultado: R<T>) -> R<T> {
    if mostrar {
        let cierre = progreso::avisa(1.0, "");
        resultado.and_then(|valor| cierre.map(|()| valor))
    } else {
        resultado
    }
}

pub fn Dissimilarity_Configuration_Weight_Transformator_smacof(me: &Dissimilarity, conf: &mut Configuration, weight: Option<&Weight>, t: &mut Transformator, tolerance: f64, numberOfIterations: integer, showProgress: bool) -> R<(Configuration, f64)> {
    let resultado = (|| {
        let n = conf.data.nrow;
        require(me.data.nrow == n && t.numberOfPoints == n as integer || weight.is_some_and(|w| w.data.nrow == n), || "Dimensions should agree.".into())?;
        let mut aw = None;
        let weight = conPeso(weight, n as integer, &mut aw)?;
        let mut z = copiaConf(conf);
        let vec = Dissimilarity_to_MDSVec(me);
        let mut v = MAT::zero(n, n);
        if showProgress { progreso::avisa(0.0, "MDS analysis")?; }
        for i in 1..=n {
            let mut wsum = Largo::from(0.0);
            for j in 1..=n { if i != j { v[(i, j)] = -weight.data[(i, j)]; wsum += Largo::from(weight.data[(i, j)]) } }
            v[(i, i)] = wsum.f64();
        }
        let vplus = newMATpseudoInverse(&v, 1e-6)?;
        let (mut stressp, mut stress) = (1e308, 0.0);
        for iter in 1..=numberOfIterations {
            let fit = Transformator_transform(t, &vec, &Configuration_to_Distance(conf)?, weight)?;
            smacof_guttmanTransform(conf, &z, &fit, weight, &vplus)?;
            stress = Distance_Weight_stress(&fit, &Configuration_to_Distance(conf)?, weight, kMDS_stressMeasure::NORMALIZED);
            if f64::abs(stress - stressp) / stressp < tolerance { break }
            z.data = conf.data.clone();
            stressp = stress;
            if showProgress {
                progreso::avisa(iter as f64 / (numberOfIterations as f64 + 1.0), &format!("kruskal: stress {}", d(stress)))?;
            }
        }
        Ok((z, stress))
    })();
    termina_progreso(showProgress, resultado).context(|| format!("{}: no improved Configuration created (smacof method).", messageName(me)))
}
pub fn Dissimilarity_Configuration_Weight_Transformator_multiSmacof(me: &Dissimilarity, conf: &Configuration, w: Option<&Weight>, t: &mut Transformator, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    let showMulti = showProgress && numberOfRepetitions > 1;
    let showSingle = showProgress && numberOfRepetitions == 1;
    let resultado = (|| {
        let (mut cstart, mut cbest, mut stressmax) = (copiaConf(conf), copiaConf(conf), 1e308);
        if showMulti { progreso::avisa(0.0, "MDS many times")?; }
        for iter in 1..=numberOfRepetitions {
            let (c, stress) = Dissimilarity_Configuration_Weight_Transformator_smacof(me, &mut cstart, w, t, tolerance, numberOfIterations, showSingle)?;
            if stress < stressmax { stressmax = stress; cbest = c }
            Configuration_randomize(&mut cstart);
            TableOfReal_centreColumns(&mut cstart);
            if showMulti {
                progreso::avisa(iter as f64 / (numberOfRepetitions as f64 + 1.0), &format!("{iter} from {numberOfRepetitions}"))?;
            }
        }
        Ok(cbest)
    })();
    termina_progreso(showMulti, resultado).context(|| format!("{}: no improved Configuration created (smacodf method).", messageName(me)))
}
pub fn Dissimilarity_Configuration_Weight_absolute_mds(me: &Dissimilarity, cstart: &Configuration, w: Option<&Weight>, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    let n = me.numberOfRows;
    let mut t = Transformator_create(n);
    Dissimilarity_Configuration_Weight_Transformator_multiSmacof(me, cstart, w, &mut t, tolerance, numberOfIterations, numberOfRepetitions, showProgress)
        .context(|| format!("{}: no improved Configuration created (absolute mds method).", messageName(me)))
}
pub fn Dissimilarity_Weight_absolute_mds(me: &Dissimilarity, w: Option<&Weight>, numberOfDimensions: integer, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    Dissimilarity_to_Distance(me, kMDS_AnalysisScale::ABSOLUTE_)
        .and_then(|d| Distance_to_Configuration_torsca(&d, numberOfDimensions))
        .and_then(|c| Dissimilarity_Configuration_Weight_absolute_mds(me, &c, w, tolerance, numberOfIterations, numberOfRepetitions, showProgress))
        .context(|| format!("{}: no Configuration created (absolute mds method).", messageName(me)))
}

pub fn Dissimilarity_Configuration_Weight_ratio_mds(me: &Dissimilarity, cstart: &Configuration, w: Option<&Weight>, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    let n = me.numberOfRows;
    let mut t = RatioTransformator_create(n);
    Dissimilarity_Configuration_Weight_Transformator_multiSmacof(me, cstart, w, &mut t, tolerance, numberOfIterations, numberOfRepetitions, showProgress)
        .context(|| format!("{}: no improved Configuration created (ratio mds method).", messageName(me)))
}
pub fn Dissimilarity_Weight_ratio_mds(me: &Dissimilarity, w: Option<&Weight>, numberOfDimensions: integer, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    Dissimilarity_to_Distance(me, kMDS_AnalysisScale::RATIO)
        .and_then(|d| Distance_to_Configuration_torsca(&d, numberOfDimensions))
        .and_then(|c| Dissimilarity_Configuration_Weight_ratio_mds(me, &c, w, tolerance, numberOfIterations, numberOfRepetitions, showProgress))
        .context(|| format!("{}: no Configuration created (ratio mds method).", messageName(me)))
}

pub fn Dissimilarity_Configuration_Weight_interval_mds(me: &Dissimilarity, cstart: &Configuration, w: Option<&Weight>, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    let n = me.numberOfRows;
    let mut t = ISplineTransformator_create(n, 0, 1);
    Dissimilarity_Configuration_Weight_Transformator_multiSmacof(me, cstart, w, &mut t, tolerance, numberOfIterations, numberOfRepetitions, showProgress)
        .context(|| format!("{}: no improved Configuration created (interval mds method).", messageName(me)))
}
pub fn Dissimilarity_Weight_interval_mds(me: &Dissimilarity, w: Option<&Weight>, numberOfDimensions: integer, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    Dissimilarity_to_Distance(me, kMDS_AnalysisScale::RATIO)
        .and_then(|d| Distance_to_Configuration_torsca(&d, numberOfDimensions))
        .and_then(|c| Dissimilarity_Configuration_Weight_interval_mds(me, &c, w, tolerance, numberOfIterations, numberOfRepetitions, showProgress))
        .context(|| format!("{}: no Configuration created (interval mds method).", messageName(me)))
}

pub fn Dissimilarity_Configuration_Weight_monotone_mds(me: &Dissimilarity, cstart: &Configuration, w: Option<&Weight>, tiesHandling: kMDS_TiesHandling, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    let n = me.numberOfRows;
    let mut t = monotono(n, tiesHandling);
    Dissimilarity_Configuration_Weight_Transformator_multiSmacof(me, cstart, w, &mut t, tolerance, numberOfIterations, numberOfRepetitions, showProgress)
        .context(|| format!("{}: no improved Configuration created (monotone mds method).", messageName(me)))
}
pub fn Dissimilarity_Weight_monotone_mds(me: &Dissimilarity, w: Option<&Weight>, numberOfDimensions: integer, tiesHandling: kMDS_TiesHandling, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    Dissimilarity_to_Distance(me, kMDS_AnalysisScale::ORDINAL)
        .and_then(|d| Distance_to_Configuration_torsca(&d, numberOfDimensions))
        .and_then(|c| Dissimilarity_Configuration_Weight_monotone_mds(me, &c, w, tiesHandling, tolerance, numberOfIterations, numberOfRepetitions, showProgress))
        .context(|| format!("{}: no Configuration created (monotone mds method).", messageName(me)))
}

pub fn Dissimilarity_Configuration_Weight_ispline_mds(me: &Dissimilarity, cstart: &Configuration, w: Option<&Weight>, numberOfInteriorKnots: integer, order: integer, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    let n = me.numberOfRows;
    let mut t = ISplineTransformator_create(n, numberOfInteriorKnots, order);
    Dissimilarity_Configuration_Weight_Transformator_multiSmacof(me, cstart, w, &mut t, tolerance, numberOfIterations, numberOfRepetitions, showProgress)
        .context(|| format!("{}: no improved Configuration created (ispline mds method).", messageName(me)))
}
pub fn Dissimilarity_Weight_ispline_mds(me: &Dissimilarity, w: Option<&Weight>, numberOfDimensions: integer, numberOfInteriorKnots: integer, order: integer, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, showProgress: bool) -> R<Configuration> {
    Dissimilarity_to_Distance(me, kMDS_AnalysisScale::ORDINAL)
        .and_then(|d| Distance_to_Configuration_torsca(&d, numberOfDimensions))
        .and_then(|c| Dissimilarity_Configuration_Weight_ispline_mds(me, &c, w, numberOfInteriorKnots, order, tolerance, numberOfIterations, numberOfRepetitions, showProgress))
        .context(|| format!("{}: no Configuration created (ispline mds method).", messageName(me)))
}

// ---- Kruskal
/// (estrés, s, t, dbar)
fn MDSVec_Distances_getStressValues(me: &MDSVec, ddist: &Distance, dfit: &Distance, stress_formula: kMDS_KruskalStress) -> (f64, f64, f64, f64) {
    let ij: Vec<_> = (0..me.numberOfProximities as usize).map(|i| (me.rowIndex[i] as usize, me.columnIndex[i] as usize)).collect();
    let (mut s, mut t, mut dbar) = (Largo::from(0.0), Largo::from(0.0), Largo::from(0.0));
    if stress_formula == kMDS_KruskalStress::KRUSKAL_1 {
        for ij in &ij { dbar += Largo::from(ddist.data[*ij]) }
        dbar /= Largo::from(ij.len() as f64);
    }
    for ij in &ij {
        let st = ddist.data[*ij] - dfit.data[*ij];
        let tt = (Largo::from(ddist.data[*ij]) - dbar).f64();
        s += Largo::from(st * st);
        t += Largo::from(tt * tt);
    }
    (if t > 0.0 { (s / t).sqrt().f64() } else { 0.0 }, s.f64(), t.f64(), dbar.f64())
}
pub struct Kruskal { pub configuration: Configuration, pub vec: MDSVec, pub tiesHandling: kMDS_TiesHandling, pub stress_formula: kMDS_KruskalStress, pub dx: MAT }
impl Funcion for Kruskal {
    fn func(&mut self, p: &[f64]) -> R<f64> {
        let c = &mut self.configuration;
        c.data.cells.copy_from_slice(p);
        centreEachColumn_MAT_inout(&mut c.data);
        let norma = (c.data.nrow as f64).sqrt();
        MATnormalize_inplace(&mut c.data, 2.0, norma);
        let dist = Configuration_to_Distance(c)?;
        let fit = MDSVec_Distance_monotoneRegression(&self.vec, &dist, self.tiesHandling)?;
        let (stress, s, t, dbar) = MDSVec_Distances_getStressValues(&self.vec, &dist, &fit, self.stress_formula);
        if stress >= 1e-6 {
            self.dx.cells.fill(0.0);
            for k in 0..self.vec.numberOfProximities as usize {
                let (ii, jj) = (self.vec.rowIndex[k] as usize, self.vec.columnIndex[k] as usize);
                let d = dist.data[(ii, jj)];
                let g1 = stress * ((d - fit.data[(ii, jj)]) / s - (d - dbar) / t);
                for j in 1..=c.data.ncol {
                    let dj = c.data[(ii, j)] - c.data[(jj, j)];
                    let mut g2 = g1 * pow(dj.abs() / d, c.metric as f64 - 1.0);
                    if dj < 0.0 { g2 = -g2 }
                    self.dx[(ii, j)] += g2;
                    self.dx[(jj, j)] -= g2;
                }
            }
        }
        Ok(stress)
    }
    fn dfunc(&mut self, _p: &[f64], dp: &mut [f64]) { dp.copy_from_slice(&self.dx.cells) }
}
pub fn Kruskal_create(numberOfPoints: integer, numberOfDimensions: integer) -> R<Kruskal> {
    let configuration = Configuration_create(numberOfPoints, numberOfDimensions).context(|| "Kruskal not created.".into())?;
    Ok(Kruskal { configuration, vec: Default::default(), tiesHandling: kMDS_TiesHandling::PRIMARY_APPROACH, stress_formula: kMDS_KruskalStress::KRUSKAL_1, dx: MAT::zero(numberOfPoints as usize, numberOfDimensions as usize) })
}
pub fn Dissimilarity_to_Configuration_kruskal(me: &Dissimilarity, numberOfDimensions: integer, tiesHandling: kMDS_TiesHandling, stress_formula: kMDS_KruskalStress, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer) -> R<Configuration> {
    (|| {
        let mut c = Distance_to_Configuration_torsca(&Dissimilarity_to_Distance(me, kMDS_AnalysisScale::ORDINAL)?, numberOfDimensions)?;
        Configuration_normalize(&mut c, 1.0, false);
        Dissimilarity_Configuration_kruskal(me, &c, tiesHandling, stress_formula, tolerance, numberOfIterations, numberOfRepetitions)
    })().context(|| format!("{}: no Configuration created (kruskal method).", messageName(me)))
}
/// Por el error de `Minimizer_minimizeManyTimes`, el resultado es la configuración de partida centrada y normalizada.
pub fn Dissimilarity_Configuration_kruskal(me: &Dissimilarity, him: &Configuration, tiesHandling: kMDS_TiesHandling, stress_formula: kMDS_KruskalStress, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer) -> R<Configuration> {
    (|| {
        let n = me.numberOfRows * him.numberOfColumns;
        require(n - him.numberOfColumns - 1 <= me.numberOfRows * (me.numberOfRows - 1) / 2, || "The number of parameters should not exceed the number of data.".into())?;
        let mut thee = Kruskal_create(me.numberOfRows, him.numberOfColumns)?;
        TableOfReal_copyLabels(me, &mut thee.configuration, 1, 0)?;
        thee.vec = Dissimilarity_to_MDSVec(me);
        indices(&thee.vec)?;
        let mut minimizer = VDSmagtMinimizer_create(n as usize);
        minimizer.p.copy_from_slice(&him.data.cells);
        thee.stress_formula = stress_formula;
        thee.tiesHandling = tiesHandling;
        Configuration_setMetric(&mut thee.configuration, him.metric);
        Minimizer_minimizeManyTimes(&mut minimizer, &mut thee, numberOfIterations, numberOfRepetitions, tolerance)?;
        thee.func(&minimizer.p)?;
        Ok(thee.configuration)
    })().context(|| format!("{}: no Configuration created.", messageName(me)))
}
pub fn Dissimilarity_Configuration_monotoneRegression(me: &Dissimilarity, c: &Configuration, ties: kMDS_TiesHandling) -> R<Distance> {
    Configuration_to_Distance(c).and_then(|d| Dissimilarity_Distance_monotoneRegression(me, &d, ties)).context(|| "No Distance created (monotone regression).".into())
}
pub fn DissimilarityList_Configuration_monotoneRegression(me: &[&Dissimilarity], c: &Configuration, ties: kMDS_TiesHandling) -> R<Vec<Distance>> {
    Configuration_to_Distance(c).and_then(|d| me.iter().map(|x| Dissimilarity_Distance_monotoneRegression(x, &d, ties)).collect()).context(|| "No DistanceList created (monotone regression).".into())
}
pub fn Dissimilarity_Configuration_Transformator_Weight_transform(d: &Dissimilarity, c: &Configuration, t: &mut Transformator, w: Option<&Weight>) -> R<Distance> {
    let mut aw = None;
    let w = conPeso(w, d.numberOfRows, &mut aw)?;
    Configuration_to_Distance(c).and_then(|cd| Transformator_transform(t, &Dissimilarity_to_MDSVec(d), &cd, w)).context(|| "Distance not created.".into())
}
pub fn Dissimilarity_Configuration_Weight_Transformator_normalizedStress(me: &Dissimilarity, conf: &Configuration, weight: &Weight, t: &mut Transformator) -> R<f64> {
    let cdist = Configuration_to_Distance(conf)?;
    let fdist = Transformator_transform(t, &Dissimilarity_to_MDSVec(me), &cdist, weight)?;
    Ok(Distance_Weight_stress(&fdist, &cdist, weight, kMDS_stressMeasure::NORMALIZED))
}
pub fn Dissimilarity_Configuration_getStress(me: &Dissimilarity, him: &Configuration, ties: kMDS_TiesHandling, stress_formula: kMDS_KruskalStress) -> R<f64> {
    let dist = Configuration_to_Distance(him)?;
    let vec = Dissimilarity_to_MDSVec(me);
    let fit = MDSVec_Distance_monotoneRegression(&vec, &dist, ties)?;
    Ok(MDSVec_Distances_getStressValues(&vec, &dist, &fit, stress_formula).0)
}

// ---- INDSCAL (algoritmo de ten Berge, Kiers y Krijnen)
fn indscal_iteration_tenBerge(zc: &[ScalarProduct], xc: &mut Configuration, weights: &mut Salience) -> R<()> {
    let (n, nd) = (xc.data.nrow, xc.data.ncol);
    for h in 1..=nd {
        let mut sprc: Vec<MAT> = zc.iter().map(|z| z.data.clone()).collect();
        let mut wsih = MAT::zero(n, n);
        for (i, sih) in sprc.iter_mut().enumerate() {
            for j in (1..=nd).filter(|j| *j != h) {
                let w = weights.data[(i + 1, j)];
                for k in 1..=n { for l in 1..=n { sih[(k, l)] = (-(xc.data[(k, j)] * xc.data[(l, j)])).mul_add(w, sih[(k, l)]) } }
            }
            let w = weights.data[(i + 1, h)];
            for (a, b) in wsih.cells.iter_mut().zip(&sih.cells) { *a = b.mul_add(w, *a) }
        }
        let mut solution = crate::comun::columna(&xc.data, h as integer);
        VECdominantEigenvector_inplace(&mut solution, &wsih, 1e-4)?;
        if centre_VEC_inout(&mut solution) == 0.0 { continue }
        VECnormalize_inplace(&mut solution, 2.0, 1.0);
        for k in 1..=n { xc.data[(k, h)] = solution[k - 1] }
        for (i, spr) in sprc.iter().enumerate() {
            let mut wih = Largo::from(0.0);
            for k in 1..=n { for l in 1..=n { wih += Largo::from(solution[k - 1] * spr[(k, l)] * solution[l - 1]) } }
            weights.data[(i + 1, h)] = if wih < 0.0 { 0.0 } else { wih.f64() };
        }
    }
    Ok(())
}
/// (configuración, pesos, varianza explicada)
pub type Indscal = (Configuration, Salience, f64);
pub fn ScalarProductList_Configuration_Salience_indscal(sp: &[ScalarProduct], configuration: &Configuration, weights: &Salience, tolerance: f64, numberOfIterations: integer, informa: Option<fn(&str)>) -> R<Indscal> {
    let resultado = (|| {
        let (mut conf, mut sal) = (copiaConf(configuration), weights.clone());
        if informa.is_some() { progreso::avisa(0.0, "INDSCAL analysis")?; }
        let mut iteraciones = 0;
        let (mut vafp, mut vaf) = (0.0, f64::NAN);
        for iter in 1..=numberOfIterations {
            iteraciones = iter;
            indscal_iteration_tenBerge(sp, &mut conf, &mut sal)?;
            vaf = ScalarProductList_Configuration_Salience_vaf(sp, &conf, &sal)?;
            if vaf > 1.0 - 1e-6 || f64::abs(vaf - vafp) / vafp < tolerance { break }
            vafp = vaf;
            if informa.is_some() {
                progreso::avisa(iter as f64 / (numberOfIterations as f64 + 1.0), &format!("indscal: varianceAccountedFor {}", d(vaf)))?;
            }
        }
        conf.name = Some("indscal".into());
        sal.name = Some("indscal".into());
        TableOfReal_setLabelsFromCollectionItemNames(&mut sal, &nombres(&refs(sp)), true, false);
        if let Some(escribe) = informa {
            escribe(&format!("**************** INDSCAL results on Distances *******************\n\nScalarProductListnumber of objects: {}", sp.len()));
            for objeto in sp { escribe(&format!("  {}", nombre(objeto).unwrap_or(""))); }
            let ceros = sal.data.cells.iter().filter(|&&x| x == 0.0).count();
            if ceros > 0 { escribe(&format!("WARNING: {ceros} zero weight{}!", if ceros > 1 { "s" } else { "" })); }
            escribe(&format!("\n\nVariance Accounted For = {}\nThe optimal configuration was reached in {iteraciones} iterations.", d(vaf)));
        }
        Ok((conf, sal, vaf))
    })();
    termina_progreso(informa.is_some(), resultado).context(|| "No indscal configuration calculated.".into())
}
pub fn DistanceList_Configuration_Salience_indscal(distances: &[&Distance], c: &Configuration, w: &Salience, normalizeScalarProducts: bool, tolerance: f64, numberOfIterations: integer, informa: Option<fn(&str)>) -> R<Indscal> {
    DistanceList_to_ScalarProductList(distances, normalizeScalarProducts).and_then(|sp| ScalarProductList_Configuration_Salience_indscal(&sp, c, w, tolerance, numberOfIterations, informa)).context(|| "No indscal configuration calculated.".into())
}
pub fn DissimilarityList_Configuration_Salience_indscal(dissims: &[&Dissimilarity], conf: &Configuration, weights: &Salience, ties: kMDS_TiesHandling, normalizeScalarProducts: bool, tolerance: f64, numberOfIterations: integer, informa: Option<fn(&str)>) -> R<Indscal> {
    let resultado = (|| {
        let (mut c, mut s) = (copiaConf(conf), weights.clone());
        let vecs = DissimilarityList_to_MDSVecList(dissims);
        if informa.is_some() { progreso::avisa(0.0, "INDSCAL analysis")?; }
        let mut iteraciones = 0;
        let (mut vafp, mut vaf) = (0.0, f64::NAN);
        for iter in 1..=numberOfIterations {
            iteraciones = iter;
            let distances = MDSVecList_Configuration_Salience_monotoneRegression(&vecs, &mut c, &s, ties)?;
            let distances = refs(&distances);
            let sp = DistanceList_to_ScalarProductList(&distances, normalizeScalarProducts)?;
            indscal_iteration_tenBerge(&sp, &mut c, &mut s)?;
            vaf = DistanceList_Configuration_Salience_vaf(&distances, &c, &s, normalizeScalarProducts)?;
            if vaf > 1.0 - 1e-6 || f64::abs(vaf - vafp) < vafp * tolerance { break }
            vafp = vaf;
            if informa.is_some() {
                progreso::avisa(iter as f64 / (numberOfIterations as f64 + 1.0), &format!("indscal: vaf {}", d(vaf)))?;
            }
        }
        c.name = Some("indscal_mr".into());
        s.name = Some("indscal_mr".into());
        TableOfReal_setLabelsFromCollectionItemNames(&mut s, &nombres(dissims), true, false);
        if let Some(escribe) = informa {
            escribe("**************** INDSCAL with monotone regression *******************");
            escribe("DissimilarityList");
            escribe(&format!("Number of objects: {}", dissims.len()));
            for &objeto in dissims { escribe(&format!("  {}", nombre(objeto).unwrap_or(""))); }
            let ceros = s.data.cells.iter().filter(|&&x| x == 0.0).count();
            if ceros > 0 { escribe(&format!("WARNING: {ceros} zero weight{}", if ceros > 1 { "s!" } else { "" })); }
            escribe(&format!("Variance Accounted For: {}", d(vaf)));
            escribe("Based on MONOTONE REGRESSION");
            escribe(&format!("number of iterations: {iteraciones}"));
        }
        Ok((c, s, vaf))
    })();
    termina_progreso(informa.is_some(), resultado).context(|| "No inscal configuration calculated.".into())
}
pub fn DistanceList_Configuration_indscal(dists: &[&Distance], conf: &Configuration, normalizeScalarProducts: bool, tolerance: f64, numberOfIterations: integer, informa: Option<fn(&str)>) -> R<Indscal> {
    Salience_create(dists.len() as integer, conf.numberOfColumns).and_then(|w| DistanceList_Configuration_Salience_indscal(dists, conf, &w, normalizeScalarProducts, tolerance, numberOfIterations, informa)).context(|| "No indscal performed.".into())
}
pub fn MDSVecList_Configuration_Salience_monotoneRegression(vecs: &[MDSVec], conf: &mut Configuration, weights: &Salience, ties: kMDS_TiesHandling) -> R<Vec<Distance>> {
    let r = vecs.iter().enumerate().map(|(i, v)| {
        conf.w.copy_from_slice(weights.data.row(i + 1));
        MDSVec_Distance_monotoneRegression(v, &Configuration_to_Distance(conf)?, ties)
    }).collect::<R<_>>().context(|| "No DistanceList created.".into())?;
    Configuration_setDefaultWeights(conf);
    Ok(r)
}
pub fn DistanceList_Configuration_to_Salience(d: &[&Distance], c: &Configuration, normalize: bool) -> R<Salience> {
    DistanceList_to_ScalarProductList(d, normalize).and_then(|sp| ScalarProductList_Configuration_to_Salience(&sp, c)).context(|| "No Salience created.".into())
}
pub fn ScalarProductList_Configuration_to_Salience(me: &[ScalarProduct], him: &Configuration) -> R<Salience> {
    (|| { let mut s = Salience_create(me.len() as integer, him.numberOfColumns)?; indscal_iteration_tenBerge(me, &mut copiaConf(him), &mut s)?; Ok(s) })().context(|| "No Salience created.".into())
}
pub fn DissimilarityList_Configuration_to_Salience(me: &[&Dissimilarity], him: &Configuration, ties: kMDS_TiesHandling, normalizeScalarProducts: bool) -> R<Salience> {
    DissimilarityList_Configuration_monotoneRegression(me, him, ties).and_then(|d| DistanceList_Configuration_to_Salience(&refs(&d), him, normalizeScalarProducts)).context(|| "No Salience created.".into())
}
pub fn DissimilarityList_Configuration_indscal(dissims: &[&Dissimilarity], conf: &Configuration, ties: kMDS_TiesHandling, normalizeScalarProducts: bool, tolerance: f64, numberOfIterations: integer, informa: Option<fn(&str)>) -> R<Indscal> {
    DissimilarityList_Configuration_to_Salience(dissims, conf, ties, normalizeScalarProducts).and_then(|w| DissimilarityList_Configuration_Salience_indscal(dissims, conf, &w, ties, normalizeScalarProducts, tolerance, numberOfIterations, informa)).context(|| "No indscal performed.".into())
}
fn muchas((mut cstart, mut wstart): (Configuration, Salience), numberOfRepetitions: integer, informa: Option<fn(&str)>, mut una: impl FnMut(&Configuration, &Salience, Option<fn(&str)>) -> R<Indscal>) -> R<(Configuration, Salience)> {
    let mut mejor = (copiaConf(&cstart), wstart.clone());
    let mut vafmin = 0.0;
    let showMulti = informa.is_some() && numberOfRepetitions > 1;
    let informeIndividual = informa.filter(|_| numberOfRepetitions == 1);
    if showMulti { progreso::avisa(0.0, "Indscal many times")?; }
    for iter in 1..=numberOfRepetitions {
        let (c, w, vaf) = una(&cstart, &wstart, informeIndividual)?;
        if vaf > vafmin { vafmin = vaf; mejor = (c, w) }
        Configuration_randomize(&mut cstart);
        Configuration_normalize(&mut cstart, 1.0, true);
        Salience_setDefaults(&mut wstart);
        if showMulti {
            progreso::avisa(iter as f64 / (numberOfRepetitions as f64 + 1.0), &format!("{iter} from {numberOfRepetitions}"))?;
        }
    }
    Ok(mejor)
}
pub fn DissimilarityList_indscal(me: &[&Dissimilarity], numberOfDimensions: integer, ties: kMDS_TiesHandling, normalizeScalarProducts: bool, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, informa: Option<fn(&str)>) -> R<(Configuration, Salience)> {
    let resultado = (|| {
        let distances = DissimilarityList_to_DistanceList(me, kMDS_AnalysisScale::ORDINAL)?;
        let inicio = DistanceList_to_Configuration_ytl(&refs(&distances), numberOfDimensions, normalizeScalarProducts)?;
        muchas(inicio, numberOfRepetitions, informa, |c, w, informa| DissimilarityList_Configuration_Salience_indscal(me, c, w, ties, normalizeScalarProducts, tolerance, numberOfIterations, informa))
    })();
    termina_progreso(informa.is_some() && numberOfRepetitions > 1, resultado).context(|| "DissimilarityList: no indscal performed.".into())
}
pub fn DistanceList_to_Configuration_indscal(me: &[&Distance], numberOfDimensions: integer, normalizeScalarProducts: bool, tolerance: f64, numberOfIterations: integer, numberOfRepetitions: integer, informa: Option<fn(&str)>) -> R<(Configuration, Salience)> {
    let resultado = DistanceList_to_Configuration_ytl(me, numberOfDimensions, normalizeScalarProducts).and_then(|i| muchas(i, numberOfRepetitions, informa, |c, w, informa| DistanceList_Configuration_Salience_indscal(me, c, w, normalizeScalarProducts, tolerance, numberOfIterations, informa)));
    termina_progreso(informa.is_some() && numberOfRepetitions > 1, resultado).context(|| "DistanceList: no indscal performed.".into())
}
pub fn DissimilarityList_Configuration_Salience_vaf(me: &[&Dissimilarity], thee: &Configuration, him: &Salience, ties: kMDS_TiesHandling, normalizeScalarProducts: bool) -> R<f64> {
    DistanceList_Configuration_Salience_vaf(&refs(&DissimilarityList_Configuration_monotoneRegression(me, thee, ties)?), thee, him, normalizeScalarProducts)
}
pub fn DistanceList_Configuration_vaf(me: &[&Distance], thee: &Configuration, normalizeScalarProducts: bool) -> R<f64> {
    DistanceList_Configuration_Salience_vaf(me, thee, &DistanceList_Configuration_to_Salience(me, thee, normalizeScalarProducts)?, normalizeScalarProducts)
}
pub fn DissimilarityList_Configuration_vaf(me: &[&Dissimilarity], thee: &Configuration, ties: kMDS_TiesHandling, normalizeScalarProducts: bool) -> R<f64> {
    DissimilarityList_Configuration_Salience_vaf(me, thee, &DissimilarityList_Configuration_to_Salience(me, thee, ties, normalizeScalarProducts)?, ties, normalizeScalarProducts)
}
pub fn DistanceList_Configuration_Salience_vaf(me: &[&Distance], thee: &Configuration, him: &Salience, normalizeScalarProducts: bool) -> R<f64> {
    require(me.len() == him.data.nrow && thee.numberOfColumns == him.numberOfColumns, || "Dimensions should agree.".into())?;
    ScalarProductList_Configuration_Salience_vaf(&DistanceList_to_ScalarProductList(me, normalizeScalarProducts)?, thee, him)
}
/// (varianza de la diferencia, varianza total)
pub fn ScalarProduct_Configuration_getVariances(me: &ScalarProduct, thee: &Configuration) -> R<(f64, f64)> {
    let fit = Distance_to_ScalarProduct(&Configuration_to_Distance(thee)?, false)?;
    let (mut e, mut t) = (0.0f64, 0.0f64);
    for (a, b) in me.data.cells.iter().zip(&fit.data.cells) { let d2 = a - b; e = d2.mul_add(d2, e); t = a.mul_add(*a, t) }
    Ok((e, t))
}
pub fn ScalarProductList_Configuration_Salience_vaf(me: &[ScalarProduct], thee: &Configuration, him: &Salience) -> R<f64> {
    (|| {
        require(me.len() == him.data.nrow && thee.numberOfColumns == him.numberOfColumns, || "Dimensions should agree.".into())?;
        let (mut c, mut t, mut n) = (copiaConf(thee), 0.0, 0.0);
        for (i, sp) in me.iter().enumerate() {
            require(sp.numberOfRows == c.numberOfRows, || format!("Dimension of ScalarProduct {} should match Configuration.", i + 1))?;
            for (w, x) in c.w.iter_mut().zip(him.data.row(i + 1)) { *w = x.sqrt() }
            let (e, v) = ScalarProduct_Configuration_getVariances(sp, &c)?;
            t += e;
            n += v;
        }
        Ok(if n > 0.0 { 1.0 - t / n } else { 0.0 })
    })().context(|| "No out_varianceAccountedFor calculated.".into())
}
pub fn Salience_createCarrollWishExample() -> R<Salience> {
    let mut me = Salience_create(8, 2).context(|| "Salience for Carroll Wish example not created.".into())?;
    let w = [(1.0, 0.1), (0.866, 0.5), (0.707, 0.707), (0.5, 0.866), (0.1, 1.0), (0.5, 0.1), (0.354, 0.354), (0.1, 0.5)];
    for (i, (x, y)) in w.iter().enumerate() { me.data[(i + 1, 1)] = *x; me.data[(i + 1, 2)] = *y; me.rowLabels[i] = Some((i + 1).to_string()) }
    Ok(me)
}
pub fn INDSCAL_createCarrollWishExample(noiseRange: f64) -> R<Vec<Dissimilarity>> {
    (|| {
        let mut c = Configuration_createCarrollWishExample()?;
        let s = Salience_createCarrollWishExample()?;
        (1..=8).map(|l| {
            c.w.copy_from_slice(s.data.row(l));
            let mut d = Distance_to_Dissimilarity(&Configuration_to_Distance(&c)?)?;
            for i in 1..d.data.nrow { for j in i + 1..=d.data.nrow { let x = d.data[(j, i)] + NUMrandomUniform(0.0, noiseRange); simetrico(&mut d.data, i, j, x) } }
            d.name = s.rowLabels[l - 1].clone();
            Ok(d)
        }).collect::<R<Vec<Dissimilarity>>>()
    })().context(|| "Collection not created.".into())
}
