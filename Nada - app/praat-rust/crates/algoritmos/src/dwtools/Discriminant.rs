// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Discriminant.cpp, TableOfReal_and_Discriminant.cpp y Discriminant_PatternList_Categories.cpp (David Weenink 1993-2023).
//! Los avisos (grupos que usan la covarianza conjunta) no se reproducen.
use crate::comun::*;
use crate::dwsys::Eigen::*;
use crate::dwtools::{ClassificationTable::*, Configuration::*, Covariance::*, TableOfReal_extensions::*, PCA::Eigen_SSCP_project, SSCP::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::{clases::{Categories, ClassificationTable, Configuration, Discriminant, Eigen, PatternList, Strings, TableOfReal, SSCP}, thing::Data};

pub fn eigen(me: &Discriminant) -> &Eigen { me.eigen.as_ref().expect("Discriminant sin eigen") }
pub fn grupos(me: &Discriminant) -> Vec<&SSCP> { sscps(me.groups.as_ref().expect("Discriminant sin groups")) }
fn total(me: &Discriminant) -> &SSCP { me.total.as_ref().expect("Discriminant sin total") }
fn etiqueta(s: &SSCP) -> Option<String> { s.thing().name.clone() }

pub fn Discriminant_create(numberOfGroups: integer, numberOfEigenvalues: integer, dimension: integer) -> Discriminant {
    let n = numberOfGroups as usize;
    Discriminant { eigen: Some(Box::new(Eigen_create(numberOfEigenvalues, dimension))), numberOfGroups, groups: Some(Box::default()), total: Some(Box::new(SSCP_create(dimension))), aprioriProbabilities: vec![0.0; n], costs: MAT::zero(n, n), ..Default::default() }
}
pub fn Discriminant_groupLabelToIndex(me: &Discriminant, label: &str) -> integer { grupos(me).iter().position(|s| nombre(*s) == Some(label)).map_or(0, |i| i as integer + 1) }
pub fn Discriminant_getNumberOfGroups(me: &Discriminant) -> integer { me.numberOfGroups }
pub fn Discriminant_getNumberOfObservations(me: &Discriminant, group: integer) -> R<integer> {
    if group == 0 { ifloor(total(me).numberOfObservations) } else if group >= 1 && group <= me.numberOfGroups { ifloor(grupos(me)[group as usize - 1].numberOfObservations) } else { Ok(-1) }
}
pub fn Discriminant_setAprioriProbability(me: &mut Discriminant, group: integer, p: f64) -> R<()> {
    require(group > 0 && group <= me.numberOfGroups, || format!("The group number ({group}) should be in the interval [1, {}]; the supplied value ({group}) falls outside it.", me.numberOfGroups))?;
    require(p >= 0.0 && p <= 1.0, || "The probability should be in the interval [0, 1]".into())?;
    me.aprioriProbabilities[group as usize - 1] = p;
    Ok(())
}
pub fn Discriminant_getNumberOfFunctions(me: &Discriminant) -> integer { (me.numberOfGroups - 1).min(eigen(me).dimension).min(eigen(me).numberOfEigenvalues) }
pub fn Discriminant_setGroupLabels(me: &mut Discriminant, thee: &Strings) -> R<()> {
    require(me.numberOfGroups == thee.numberOfStrings, || "The number of strings should equal the number of groups.".into())?;
    for (g, s) in me.groups.as_mut().unwrap().items.iter_mut().zip(&thee.strings) { g.thing_mut().name = Some(s.clone().unwrap_or_default()) }
    Ok(())
}
pub fn Discriminant_extractGroupLabels(me: &Discriminant) -> Strings { Strings { numberOfStrings: me.numberOfGroups, strings: grupos(me).iter().map(|s| etiqueta(s)).collect(), ..Default::default() } }
fn por_grupos(me: &Discriminant, fila: impl Fn(&SSCP) -> R<VEC>) -> R<TableOfReal> {
    let g = grupos(me);
    let mut thee = TableOfReal_create(g.len() as integer, eigen(me).dimension)?;
    for (i, s) in g.iter().enumerate() { thee.rowLabels[i] = etiqueta(s); thee.data.row_mut(i + 1).copy_from_slice(&fila(s)?) }
    thee.columnLabels = part(&g[g.len() - 1].columnLabels, 1, eigen(me).dimension).to_vec();
    Ok(thee)
}
pub fn Discriminant_extractGroupCentroids(me: &Discriminant) -> R<TableOfReal> { por_grupos(me, |s| Ok(s.centroid.clone())).context(|| format!("{}: group centroids not extracted.", messageName(me))) }
pub fn Discriminant_extractGroupStandardDeviations(me: &Discriminant) -> R<TableOfReal> {
    por_grupos(me, |s| { let n = ifloor(s.numberOfObservations)? - 1; Ok((1..=s.data.ncol).map(|j| if n > 0 { (s.data[(j, j)] / n as f64).sqrt() } else { undefined }).collect()) }).context(|| format!("{}: group standard deviations not extracted.", messageName(me)))
}
pub fn Discriminant_getWilksLambda(me: &Discriminant, mut from: integer) -> f64 {
    let n = Discriminant_getNumberOfFunctions(me);
    if from >= n { return 1.0 }
    if from < 1 { from = 1 }
    NUMwilksLambda(&eigen(me).eigenvalues, 1 + from, n)
}
/// `choice`: 0 = crudos, 1 = sin normalizar, 2 = normalizados.
pub fn Discriminant_extractCoefficients(me: &Discriminant, choice: integer) -> R<TableOfReal> {
    (|| {
        let e = eigen(me);
        let (nx, ny) = (e.dimension, e.numberOfEigenvalues);
        let mut thee = TableOfReal_create(ny, nx + 1)?;
        thee.columnLabels = part(&total(me).columnLabels, 1, nx).to_vec();
        thee.columnLabels.push(Some("constant".into()));
        let within = if choice == 2 { Some(Discriminant_extractPooledWithinGroupsSSCP(me)?) } else { None };
        TableOfReal_setSequentialRowLabels(&mut thee, 1, ny, "function_", 1, 1)?;
        let mut scale = (total(me).numberOfObservations - me.numberOfGroups as f64).sqrt();
        let nx = nx as usize;
        for i in 1..=ny as usize {
            let mut u0 = Largo::from(0.0);
            for j in 1..=nx {
                if let Some(w) = &within { scale = w.data[(j, j)].sqrt() }
                let ui = scale * e.eigenvectors[(i, j)];
                thee.data[(i, j)] = ui;
                u0 += Largo::from(ui * total(me).centroid[j - 1]);
            }
            let u0: f64 = u0.into();
            thee.data[(i, nx + 1)] = if choice == 0 { 0.0 } else { -u0 };
        }
        Ok(thee)
    })().context(|| format!("{}: coefficients not extracted.", messageName(me)))
}
fn Discriminant_getDegreesOfFreedom(me: &Discriminant) -> f64 { let mut n = 0.0; for s in grupos(me) { n += SSCP_getDegreesOfFreedom(s) } n }
/// (probabilidad, chi cuadrado, grados de libertad)
pub fn Discriminant_getPartialDiscriminationProbability(me: &Discriminant, n: integer) -> (f64, f64, f64) {
    let p = eigen(me).dimension;
    let g = me.numberOfGroups;
    let nf = Discriminant_getNumberOfFunctions(me);
    if n < nf {
        let lambda = NUMwilksLambda(&eigen(me).eigenvalues, n + 1, nf);
        if lambda != 1.0 {
            let chisq = -(Discriminant_getDegreesOfFreedom(me) + (g - p) as f64 / 2.0 - 1.0) * log(lambda);
            let dof = ((p - n) * (g - n - 1)) as f64;
            return (NUMchiSquareQ(chisq, dof), chisq, dof);
        }
    }
    (undefined, undefined, undefined)
}
pub fn Discriminant_getConcentrationEllipseArea(me: &Discriminant, group: integer, scale: f64, confidence: bool, discriminantDirections: bool, d1: integer, d2: integer) -> R<f64> {
    if group < 1 || group > me.numberOfGroups { return Ok(undefined) }
    let s = grupos(me)[group as usize - 1];
    if discriminantDirections { SSCP_getConcentrationEllipseArea(&Eigen_SSCP_project(eigen(me), s)?, scale, confidence, d1, d2) } else { SSCP_getConcentrationEllipseArea(s, scale, confidence, d1, d2) }
}
pub fn Discriminant_getLnDeterminant_group(me: &Discriminant, group: integer) -> f64 { if group < 1 || group > me.numberOfGroups { undefined } else { SSCP_getLnDeterminant(&SSCP_to_Covariance(grupos(me)[group as usize - 1], 1)) } }
pub fn Discriminant_getLnDeterminant_total(me: &Discriminant) -> f64 { SSCP_getLnDeterminant(&SSCP_to_Covariance(total(me), 1)) }
pub fn Discriminant_extractPooledWithinGroupsSSCP(me: &Discriminant) -> R<SSCP> { SSCPList_to_SSCP_pool(&grupos(me)) }
pub fn Discriminant_extractWithinGroupSSCP(me: &Discriminant, group: integer) -> R<SSCP> {
    require(group >= 1 && group <= me.numberOfGroups, || format!("The group number should be between 1 and {}.", me.numberOfGroups)).context(|| format!("{}: within-group SSCP not created.", messageName(me)))?;
    Ok(copia(grupos(me)[group as usize - 1]))
}
pub fn Discriminant_extractBetweenGroupsSSCP(me: &Discriminant) -> R<SSCP> {
    let mut b: SSCP = copia(total(me));
    let w = SSCPList_to_SSCP_pool(&grupos(me)).context(|| format!("{}: between-groups SSCP not created.", messageName(me)))?;
    for (a, b) in b.data.cells.iter_mut().zip(&w.data.cells) { *a -= b }
    Ok(b)
}
pub fn TableOfReal_to_Discriminant(me: &TableOfReal) -> R<Discriminant> {
    (|| {
        require(NUMdefined(&me.data.cells), || "There should be no undefined elements in the table.".into())?;
        require(TableOfReal_hasRowLabels(me), || "All rows should be labeled.".into())?;
        let mut mew = TableOfReal_sortOnlyByRowLabels(me)?;
        if !TableOfReal_hasColumnLabels(&mew) { TableOfReal_setSequentialColumnLabels(&mut mew, 0, 0, "c", 1, 1)? }
        let mut thee = Discriminant { groups: Some(Box::new(TableOfReal_to_SSCPList_byLabel(&mew)?)), total: Some(Box::new(TableOfReal_to_SSCP(&mew, 0, 0, 0, 0)?)), ..Default::default() };
        let g: Vec<SSCP> = grupos(&thee).into_iter().cloned().collect();
        thee.numberOfGroups = g.len() as integer;
        require(g.len() >= 2, || "Number of groups should be greater than one.".into())?;
        TableOfReal_centreColumns_byRowLabel(&mut mew);
        let mut centroid = vec![0.0; me.data.ncol];
        let mut sum = Largo::from(0.0);
        for m in &g {
            let scale = SSCP_getNumberOfObservations(m);
            for (c, x) in centroid.iter_mut().zip(&m.centroid) { *c = fma(scale, *x, *c) }
            sum += Largo::from(scale);
        }
        let sum: f64 = sum.into();
        for c in &mut centroid { *c /= sum }
        let mut between = MAT::zero(g.len(), me.data.ncol);
        for (k, m) in g.iter().enumerate() {
            let scale = SSCP_getNumberOfObservations(m);
            thee.aprioriProbabilities.push(scale / me.numberOfRows as f64);
            for (j, b) in between.row_mut(k + 1).iter_mut().enumerate() { *b = (m.centroid[j] - centroid[j]) * scale.sqrt() }
        }
        let mut e = Eigen::default();
        Eigen_initFromSquareRootPair(&mut e, &between, &mew.data)?;
        thee.eigen = Some(Box::new(e));
        thee.costs = MAT::zero(g.len(), g.len());
        for i in 1..=g.len() { for j in 1..=g.len() { thee.costs[(i, j)] = if i == j { 0.0 } else { 1.0 } } }
        Ok(thee)
    })().context(|| format!("{}: Discriminant not created.", messageName(me)))
}
fn mahalanobis(me: &Discriminant, thee: &TableOfReal, group: usize, conjunta: Option<&mut praat_objetos::clases::Covariance>) -> R<TableOfReal> {
    let cov = SSCP_to_Covariance(grupos(me)[group], 1);
    match conjunta { Some(c) => { c.centroid = cov.centroid.clone(); Covariance_TableOfReal_mahalanobis(c, thee, false) } None => Covariance_TableOfReal_mahalanobis(&cov, thee, false) }
}
pub fn Discriminant_TableOfReal_mahalanobis(me: &Discriminant, thee: &TableOfReal, group: integer, pool: bool) -> R<TableOfReal> {
    (|| {
        require(group > 0 && group <= me.numberOfGroups, || format!("Group should be in the range [1, {}].", me.numberOfGroups))?;
        let mut c = SSCP_to_Covariance(&SSCPList_to_SSCP_pool(&grupos(me))?, me.numberOfGroups);
        mahalanobis(me, thee, group as usize - 1, if pool { Some(&mut c) } else { None })
    })().context(|| "TableOfReal not created.".into())
}
/// Las filas cuyo rótulo no es un grupo quedan a cero.
pub fn Discriminant_TableOfReal_mahalanobis_all(me: &Discriminant, thee: &TableOfReal, pool: bool) -> R<TableOfReal> {
    let mut c = SSCP_to_Covariance(&SSCPList_to_SSCP_pool(&grupos(me))?, me.numberOfGroups);
    let mut him = TableOfReal_create(thee.numberOfRows, 1)?;
    him.rowLabels = thee.rowLabels.clone();
    for (g, s) in grupos(me).iter().enumerate() {
        let m = mahalanobis(me, thee, g, if pool { Some(&mut c) } else { None })?;
        for i in 0..thee.data.nrow { if thee.rowLabels[i].as_deref().unwrap_or("") == nombre(*s).unwrap_or("") { him.data.cells[i] = m.data.cells[i] } }
    }
    Ok(him)
}
struct Clasificador { inv: Vec<MAT>, lnd: VEC, log_apriori: VEC }
/// Matrices inversas y probabilidades previas; normaliza las de `me`, como Praat.
fn prepara(me: &mut Discriminant, thee: &TableOfReal, poolCovarianceMatrices: bool, useAprioriProbabilities: bool, error: &str) -> R<(Clasificador, ClassificationTable)> {
    let g = me.numberOfGroups as usize;
    require(eigen(me).dimension == thee.numberOfColumns, || error.into())?;
    let mut pool = SSCPList_to_SSCP_pool(&grupos(me))?;
    let mut him = ClassificationTable_create(thee.numberOfRows, g as integer)?;
    him.rowLabels = thee.rowLabels.clone();
    let f = 1.0 / (pool.numberOfObservations - g as f64);
    for x in &mut pool.data.cells { *x *= f }
    let mut c = Clasificador { inv: vec![], lnd: vec![], log_apriori: vec![] };
    if poolCovarianceMatrices {
        let (m, lnd) = newMATlowerCholeskyInverse_lnd(&pool.data)?;
        c.inv = vec![m; g];
        c.lnd = vec![lnd; g];
    } else {
        for t in grupos(me) {
            let f = 1.0 / (ifloor(t.numberOfObservations)? - 1) as f64;
            let mut m = t.data.clone();
            for x in &mut m.cells { *x *= f }
            let (m, lnd) = match newMATlowerCholeskyInverse_lnd(&m) { Ok(x) => x, Err(_) => newMATlowerCholeskyInverse_lnd(&pool.data)? };
            c.inv.push(m);
            c.lnd.push(lnd);
        }
    }
    him.columnLabels = grupos(me).iter().map(|s| Some(etiqueta(s).unwrap_or("?".into()))).collect();
    VECnormalize_inplace(&mut me.aprioriProbabilities, 1.0, 1.0);
    let logg = log(g as f64);
    c.log_apriori = me.aprioriProbabilities.iter().map(|p| if useAprioriProbabilities { log(*p) } else { -logg }).collect();
    Ok((c, him))
}
/// Rellena la fila con las probabilidades y devuelve el grupo ganador (desde 0).
fn clasifica(c: &Clasificador, g: &[&SSCP], x: &[f64], fila: &mut [f64]) -> usize {
    let (mut norm, mut pt_max, mut ganador) = (0.0, -1e308, 0);
    for j in 0..g.len() {
        let md = NUMmahalanobisDistanceSquared(&c.inv[j], x, &g[j].centroid);
        let pt = c.log_apriori[j] - 0.5 * (c.lnd[j] + md);
        if pt > pt_max { pt_max = pt; ganador = j }
        fila[j] = pt;
    }
    for p in fila.iter_mut() { *p = exp(*p - pt_max); norm += *p }
    for p in fila { *p /= norm }
    ganador
}
pub fn Discriminant_TableOfReal_to_ClassificationTable(me: &mut Discriminant, thee: &TableOfReal, poolCovarianceMatrices: bool, useAprioriProbabilities: bool) -> R<ClassificationTable> {
    let (c, mut him) = prepara(me, thee, poolCovarianceMatrices, useAprioriProbabilities, "The number of columns should agree with the dimension of the discriminant.").context(|| "ClassificationTable from Discriminant & TableOfReal not created.".into())?;
    let g = grupos(me);
    for i in 1..=thee.data.nrow { clasifica(&c, &g, thee.data.row(i), him.data.row_mut(i)); }
    Ok(him)
}
/// Procedimiento de Weenink; devuelve también los desplazamientos. Ninguna orden la llama.
pub fn Discriminant_TableOfReal_to_ClassificationTable_dw(me: &mut Discriminant, thee: &TableOfReal, poolCovarianceMatrices: bool, useAprioriProbabilities: bool, alpha: f64, minProb: f64) -> R<(ClassificationTable, TableOfReal)> {
    let (c, mut him) = prepara(me, thee, poolCovarianceMatrices, useAprioriProbabilities, "The number of columns does not agree with the dimension of the discriminant.").context(|| "ClassificationTable for Weenink procedure not created.".into())?;
    let g = grupos(me);
    let mut d: TableOfReal = copia(thee);
    let mut displacement = vec![0.0; thee.data.ncol];
    for i in 1..=thee.data.nrow {
        let x: VEC = thee.data.row(i).iter().zip(&displacement).map(|(a, b)| a + b).collect();
        let w = clasifica(&c, &g, &x, him.data.row_mut(i));
        d.data.row_mut(i).copy_from_slice(&displacement);
        if him.data[(i, w + 1)] > minProb { for k in 0..x.len() { displacement[k] = fma(alpha, g[w].centroid[k] - x[k], displacement[k]) } }
    }
    Ok((him, d))
}
pub fn Discriminant_TableOfReal_to_Configuration(me: &Discriminant, thee: &TableOfReal, mut n: integer) -> R<Configuration> {
    (|| {
        let e = eigen(me);
        require(thee.numberOfColumns == e.dimension, || format!("The number of columns in the TableOfReal ({}) should be equal to the dimension of the eigenvectors of the Discriminant ({}).", thee.numberOfColumns, e.dimension))?;
        if n == 0 { n = Discriminant_getNumberOfFunctions(me) }
        require(n <= e.numberOfEigenvalues, || format!("The number of dimensions should not exceed the number of eigenvectors in the Discriminant ({}).", e.numberOfEigenvalues))?;
        let mut him = Configuration_create(thee.numberOfRows, n)?;
        him.data = mul_MAT(&thee.data, &transpose_MAT(&banda(&e.eigenvectors, 1, n)));
        TableOfReal_copyLabels(thee, &mut him, 1, 0)?;
        TableOfReal_setSequentialColumnLabels(&mut him, 0, 0, "Eigenvector ", 1, 1)?;
        Ok(him)
    })().context(|| "Configuration not created.".into())
}
pub fn TableOfReal_to_Configuration_lda(me: &TableOfReal, n: integer) -> R<Configuration> { TableOfReal_to_Discriminant(me).and_then(|d| Discriminant_TableOfReal_to_Configuration(&d, me, n)).context(|| format!("{}: Configuration with lda data not created.", messageName(me))) }
/// Matrix_Categories_to_TableOfReal (dwtools/Matrix_Categories.cpp)
pub fn Matrix_Categories_to_TableOfReal(z: &MAT, thee: &Categories) -> R<TableOfReal> {
    require(z.nrow == thee.items.len(), || "Number of rows and number of categories should be equal.".into()).context(|| "TableOfReal not created from Matrix & Categories.".into())?;
    let mut him = TableOfReal_deMAT(z.clone())?;
    TableOfReal_setSequentialColumnLabels(&mut him, 0, 0, "", 1, 1)?;
    TableOfReal_Categories_setRowLabels(&mut him, thee)?;
    Ok(him)
}
pub fn PatternList_Categories_to_Discriminant(me: &PatternList, thee: &Categories) -> R<Discriminant> { Matrix_Categories_to_TableOfReal(&me.z, thee).and_then(|t| TableOfReal_to_Discriminant(&t)).context(|| "Discriminant not created from PatternList & Categories.".into()) }
pub fn Discriminant_PatternList_to_Categories(me: &mut Discriminant, thee: &PatternList, pool: bool, apriori: bool) -> R<Categories> {
    let t = TableOfReal_deMAT(thee.z.clone())?;
    Ok(ClassificationTable_to_Categories_maximumProbability(&Discriminant_TableOfReal_to_ClassificationTable(me, &t, pool, apriori).context(|| "Categories not created from PatternList & Discriminant.".into())?))
}
